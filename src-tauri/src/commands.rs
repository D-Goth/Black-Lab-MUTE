use std::sync::{Mutex, MutexGuard};

use cleanup_core::{
    AppInfo, AppService, Catalog, CatalogError, EngineError, Mode, Profile, Report,
    SimulationBackend, TweakStatus,
};
use serde::{Serialize, Serializer};
use tauri::State;
use thiserror::Error;

type Service = AppService<SimulationBackend>;

// [APP-02]
pub struct AppState {
    service: Mutex<Service>,
}

impl AppState {
    pub fn new() -> Result<Self, CatalogError> {
        Ok(Self {
            service: Mutex::new(AppService::new(
                Catalog::builtin()?,
                SimulationBackend::fresh_windows11(),
            )),
        })
    }

    fn service(&self) -> Result<MutexGuard<'_, Service>, CmdError> {
        self.service.lock().map_err(|_| CmdError::Lock)
    }
}

// [APP-03]
#[derive(Debug, Error)]
pub enum CmdError {
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error("état interne indisponible")]
    Lock,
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
pub fn get_state(state: State<'_, AppState>) -> Result<StateDto, CmdError> {
    let service = state.service()?;
    Ok(state_of(&service))
}

// [APP-08]
#[tauri::command]
pub fn run_tweaks(
    state: State<'_, AppState>,
    ids: Vec<String>,
    mode: Mode,
) -> Result<RunDto, CmdError> {
    let mut service = state.service()?;
    let report = service.run(&ids, mode)?;
    Ok(RunDto {
        report,
        state: state_of(&service),
    })
}

// [APP-09]
#[tauri::command]
pub fn revert_changes(state: State<'_, AppState>) -> Result<RunDto, CmdError> {
    let mut service = state.service()?;
    let report = service.revert();
    Ok(RunDto {
        report,
        state: state_of(&service),
    })
}
