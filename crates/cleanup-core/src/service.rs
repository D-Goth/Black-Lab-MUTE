use serde::Serialize;

use crate::backend::{Backend, Context};
use crate::catalog::{Catalog, Profile};
use crate::engine::{self, Journal, Mode, Report, TweakStatus};
use crate::error::EngineError;

// [SVC-01]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub backend: String,
    pub context: Context,
    pub journal_len: usize,
}

// [SVC-02]
pub struct AppService<B: Backend> {
    catalog: Catalog,
    backend: B,
    journal: Journal,
}

impl<B: Backend> AppService<B> {
    pub fn new(catalog: Catalog, backend: B) -> Self {
        Self {
            catalog,
            backend,
            journal: Journal::default(),
        }
    }

    pub fn info(&self) -> AppInfo {
        AppInfo {
            name: "Black-Lab Windows CleanUp".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            backend: self.backend.name().to_string(),
            context: self.backend.context(),
            journal_len: self.journal.len(),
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
        engine::run_selected(
            &self.catalog,
            ids,
            mode,
            &mut self.backend,
            &mut self.journal,
        )
    }

    pub fn revert(&mut self) -> Report {
        engine::revert(&mut self.backend, &mut self.journal)
    }
}
