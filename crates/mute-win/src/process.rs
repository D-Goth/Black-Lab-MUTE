use std::process::{Command, Stdio};

use mute_core::BackendError;

// [WIN-13]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finished {
    pub code: i32,
    pub output: String,
}

// [WIN-14]
pub fn run_hidden(program: &str, args: &[String]) -> Result<Finished, BackendError> {
    let mut command = Command::new(program);
    command.args(args).stdin(Stdio::null());
    hide_window(&mut command);
    let output = command
        .output()
        .map_err(|e| BackendError(format!("lancement de {program} impossible : {e}")))?;
    let mut text = String::from_utf8_lossy(&output.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stderr));
    Ok(Finished {
        code: output.status.code().unwrap_or(-1),
        output: text,
    })
}

#[cfg(windows)]
fn hide_window(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hide_window(_command: &mut Command) {}
