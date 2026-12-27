use mute_core::BackendError;

use crate::paths;
use crate::process::run_hidden;

// [WIN-21]
pub fn find_installer(candidates: &[String]) -> Option<String> {
    candidates
        .iter()
        .filter_map(|candidate| paths::expand(candidate))
        .find(|path| std::path::Path::new(path).is_file())
}

// [WIN-22]
pub fn split_args(args: &str) -> Vec<String> {
    args.split_whitespace().map(str::to_string).collect()
}

// [WIN-23]
pub fn run_installer(program: &str, args: &str) -> Result<(), BackendError> {
    let finished = run_hidden(program, &split_args(args))?;
    if finished.code == 0 {
        Ok(())
    } else {
        Err(BackendError(format!(
            "le programme de désinstallation a renvoyé le code {}",
            finished.code
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_arguments() {
        assert_eq!(
            split_args("/uninstall /silent"),
            vec!["/uninstall", "/silent"]
        );
        assert!(split_args("   ").is_empty());
    }

    #[test]
    fn finds_nothing_for_unknown_candidates() {
        assert_eq!(
            find_installer(&["%MUTE_VARIABLE_INEXISTANTE%\\x.exe".to_string()]),
            None
        );
        assert_eq!(find_installer(&[]), None);
    }
}
