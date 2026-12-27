use std::io::Write;

use mute_core::cli::{USAGE, execute, parse_args};
use mute_core::{AppService, Catalog, JournalStore};

// [APP-10]
fn output() -> Box<dyn Write> {
    #[cfg(windows)]
    if let Some(console) = mute_win::console::attach_parent() {
        return Box::new(console);
    }
    Box::new(std::io::stdout())
}

// [APP-11]
pub fn run(args: &[String]) -> i32 {
    let mut out = output();
    let invocation = match parse_args(args) {
        Ok(invocation) => invocation,
        Err(error) => {
            drop(write!(out, "{error}\n\n{USAGE}"));
            return 2;
        }
    };
    let catalog = match Catalog::builtin() {
        Ok(catalog) => catalog,
        Err(error) => {
            drop(writeln!(out, "Erreur : {error}"));
            return 2;
        }
    };
    let mut service = AppService::new(catalog, mute_win::default_backend(invocation.simulation));
    if !invocation.simulation {
        if let Some(dir) = mute_win::paths::data_dir() {
            service = service.with_store(JournalStore::new(dir.join("journal.json")));
        }
    }
    execute(&invocation, &mut service, &mut *out)
}
