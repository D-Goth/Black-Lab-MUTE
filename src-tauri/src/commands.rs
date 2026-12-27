use std::sync::{Arc, Mutex};

use mute_core::{
    AppInfo, AppService, Backend, Catalog, CatalogError, EngineError, JournalStore, Mode, Profile,
    Report, TweakStatus,
};
use serde::{Serialize, Serializer};
use tauri::State;
use thiserror::Error;

type Service = AppService<Box<dyn Backend + Send>>;

// [APP-02]
pub struct AppState {
    service: Arc<Mutex<Service>>,
}

impl AppState {
    pub fn new(simulation: bool) -> Result<Self, CatalogError> {
        let mut service =
            AppService::new(Catalog::builtin()?, mute_win::default_backend(simulation));
        if !simulation {
            if let Some(dir) = mute_win::paths::data_dir() {
                service = service.with_store(JournalStore::new(dir.join("journal.json")));
            }
        }
        Ok(Self {
            service: Arc::new(Mutex::new(service)),
        })
    }

    fn handle(&self) -> Arc<Mutex<Service>> {
        Arc::clone(&self.service)
    }
}

// [APP-03]
#[derive(Debug, Error)]
pub enum CmdError {
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error("état interne indisponible")]
    Lock,
    #[error("tâche interrompue")]
    Task,
}

impl Serialize for CmdError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

// [APP-04]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Defaults {
    personal: Vec<String>,
    workstation: Vec<String>,
}

// [APP-05]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StateDto {
    info: AppInfo,
    tweaks: Vec<TweakStatus>,
    defaults: Defaults,
}

// [APP-06]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunDto {
    report: Report,
    state: StateDto,
}

fn state_of(service: &Service) -> StateDto {
    StateDto {
        info: service.info(),
        tweaks: service.statuses(),
        defaults: Defaults {
            personal: service.default_ids(Profile::Personal),
            workstation: service.default_ids(Profile::Workstation),
        },
    }
}

// [APP-07]
#[tauri::command]
pub async fn get_state(state: State<'_, AppState>) -> Result<StateDto, CmdError> {
    let service = state.handle();
    tauri::async_runtime::spawn_blocking(move || {
        let guard = service.lock().map_err(|_| CmdError::Lock)?;
        Ok(state_of(&guard))
    })
    .await
    .map_err(|_| CmdError::Task)?
}

// [APP-08]
#[tauri::command]
pub async fn run_tweaks(
    state: State<'_, AppState>,
    ids: Vec<String>,
    mode: Mode,
) -> Result<RunDto, CmdError> {
    let service = state.handle();
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = service.lock().map_err(|_| CmdError::Lock)?;
        let report = guard.run(&ids, mode)?;
        Ok(RunDto {
            report,
            state: state_of(&guard),
        })
    })
    .await
    .map_err(|_| CmdError::Task)?
}

// [APP-09]
#[tauri::command]
pub async fn revert_changes(state: State<'_, AppState>) -> Result<RunDto, CmdError> {
    let service = state.handle();
    tauri::async_runtime::spawn_blocking(move || {
        let mut guard = service.lock().map_err(|_| CmdError::Lock)?;
        let report = guard.revert()?;
        Ok(RunDto {
            report,
            state: state_of(&guard),
        })
    })
    .await
    .map_err(|_| CmdError::Task)?
}
