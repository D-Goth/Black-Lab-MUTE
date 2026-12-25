#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod backend;
pub mod catalog;
pub mod engine;
pub mod error;
pub mod service;
pub mod simulation;

pub use backend::{Backend, Context, ServiceStart};
pub use catalog::{Action, Catalog, Hive, Profile, RegValue, Reversibility, Risk, Tweak};
pub use engine::{
    ItemReport, Journal, JournalEntry, Level, Line, Mode, Outcome, Report, TweakState, TweakStatus,
};
pub use error::{BackendError, CatalogError, EngineError};
pub use service::{AppInfo, AppService};
pub use simulation::SimulationBackend;
