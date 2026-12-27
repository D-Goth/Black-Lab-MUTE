#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod clean;
pub mod convert;
pub mod dism;
pub mod paths;
pub mod process;
pub mod select;
pub mod uninstall;

#[cfg(windows)]
pub mod console;
#[cfg(windows)]
pub mod windows_backend;

pub use select::default_backend;
