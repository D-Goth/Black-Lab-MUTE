#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod commands;

use commands::AppState;

// [APP-01]
fn main() -> anyhow::Result<()> {
    let state = AppState::new()?;
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::run_tweaks,
            commands::revert_changes,
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}
