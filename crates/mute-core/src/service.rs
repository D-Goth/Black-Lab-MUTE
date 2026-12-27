use serde::Serialize;

use crate::backend::{Backend, Context};
use crate::catalog::{Catalog, Profile};
use crate::engine::{self, Journal, Mode, Report, TweakStatus};
use crate::error::EngineError;
use crate::store::JournalStore;

// [SVC-01]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub backend: String,
    pub context: Context,
    pub journal_len: usize,
    pub notice: Option<String>,
}

// [SVC-02]
pub struct AppService<B: Backend> {
    catalog: Catalog,
    backend: B,
    journal: Journal,
    store: Option<JournalStore>,
    notice: Option<String>,
}

impl<B: Backend> AppService<B> {
    pub fn new(catalog: Catalog, backend: B) -> Self {
        Self {
            catalog,
            backend,
            journal: Journal::default(),
            store: None,
            notice: None,
        }
    }

    pub fn with_store(mut self, store: JournalStore) -> Self {
        let (journal, notice) = store.load_or_quarantine();
        self.journal = journal;
        self.notice = notice;
        self.store = Some(store);
        self
    }

    pub fn is_elevated(&self) -> bool {
        self.backend.context().admin
    }

    fn persist(&self) -> Result<(), EngineError> {
        match &self.store {
            Some(store) => store.save(&self.journal).map_err(EngineError::from),
            None => Ok(()),
        }
    }

    pub fn info(&self) -> AppInfo {
        AppInfo {
            name: "Black-Lab M.U.T.E.".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            backend: self.backend.name().to_string(),
            context: self.backend.context(),
            journal_len: self.journal.len(),
            notice: self.notice.clone(),
        }
    }

    pub fn statuses(&self) -> Vec<TweakStatus> {
        engine::inspect(&self.catalog, &self.backend)
    }

    pub fn default_ids(&self, profile: Profile) -> Vec<String> {
        self.catalog
            .tweaks
            .iter()
            .filter(|t| t.profiles.contains(&profile))
            .map(|t| t.id.clone())
            .collect()
    }

    pub fn run(&mut self, ids: &[String], mode: Mode) -> Result<Report, EngineError> {
        let report = engine::run_selected(
            &self.catalog,
            ids,
            mode,
            &mut self.backend,
            &mut self.journal,
        )?;
        if mode == Mode::Apply {
            self.persist()?;
        }
        Ok(report)
    }

    pub fn revert(&mut self) -> Result<Report, EngineError> {
        let report = engine::revert(&mut self.backend, &mut self.journal);
        self.persist()?;
        Ok(report)
    }
}
