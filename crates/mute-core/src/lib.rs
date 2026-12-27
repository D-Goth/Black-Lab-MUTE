#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod backend;
pub mod catalog;
pub mod cli;
pub mod engine;
pub mod error;
pub mod service;
pub mod simulation;
pub mod store;

pub use backend::{Backend, Context, ServiceStart};
pub use catalog::{Action, Catalog, Hive, Profile, RegValue, Reversibility, Risk, Tweak};
pub use engine::{
    ItemReport, Journal, JournalEntry, Level, Line, Mode, Outcome, Report, TweakState, TweakStatus,
};
pub use error::{BackendError, CatalogError, CliError, EngineError, StoreError};
pub use service::{AppInfo, AppService};
pub use simulation::SimulationBackend;
pub use store::JournalStore;
