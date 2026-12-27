#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

mod cli;
mod commands;

use commands::AppState;

// [APP-01]
fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--cli") {
        let rest: Vec<String> = args.into_iter().filter(|arg| arg != "--cli").collect();
        std::process::exit(cli::run(&rest));
    }
    let simulation = args.iter().any(|arg| arg == "--simulation")
        || std::env::var_os("MUTE_SIMULATION").is_some();
    let state = AppState::new(simulation)?;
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
