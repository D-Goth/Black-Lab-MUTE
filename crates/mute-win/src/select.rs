use mute_core::{Backend, SimulationBackend};

// [WIN-24]
#[cfg(windows)]
pub fn default_backend(simulation: bool) -> Box<dyn Backend + Send> {
    if simulation {
        Box::new(SimulationBackend::fresh_windows11())
    } else {
        Box::new(crate::windows_backend::WindowsBackend::new())
    }
}

// [WIN-34]
#[cfg(not(windows))]
pub fn default_backend(_simulation: bool) -> Box<dyn Backend + Send> {
    Box::new(SimulationBackend::fresh_windows11())
}
