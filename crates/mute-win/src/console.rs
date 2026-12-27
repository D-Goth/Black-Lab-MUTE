use std::fs::{File, OpenOptions};

use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};

// [WIN-25]
pub fn attach_parent() -> Option<File> {
    unsafe { AttachConsole(ATTACH_PARENT_PROCESS) }.ok()?;
    OpenOptions::new().write(true).open("CONOUT$").ok()
}
