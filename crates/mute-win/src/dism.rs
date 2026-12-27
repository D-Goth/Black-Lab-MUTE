use mute_core::BackendError;

use crate::paths;
use crate::process::run_hidden;

// [WIN-15]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DismStatus {
    Done { restart: bool },
    UnknownFeature,
    Failed(u32),
}

// [WIN-16]
pub fn classify_exit(code: i32) -> DismStatus {
    match code as u32 {
        0 => DismStatus::Done { restart: false },
        3010 => DismStatus::Done { restart: true },
        0x800f_080c => DismStatus::UnknownFeature,
        other => DismStatus::Failed(other),
    }
}

// [WIN-17]
pub fn parse_feature_state(output: &str) -> Option<bool> {
    output.lines().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        if !key.trim().eq_ignore_ascii_case("state") {
            return None;
        }
        match value.trim().to_ascii_lowercase().as_str() {
            "enabled" | "enable pending" => Some(true),
            "disabled" | "disable pending" | "disabled with payload removed" => Some(false),
            _ => None,
        }
    })
}

// [WIN-18]
pub fn valid_feature_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn dism_path() -> String {
    paths::expand("%SystemRoot%\\System32\\dism.exe").unwrap_or_else(|| "dism.exe".to_string())
}

fn check_name(name: &str) -> Result<(), BackendError> {
    if valid_feature_name(name) {
        Ok(())
    } else {
        Err(BackendError(format!(
            "nom de fonctionnalité invalide : {name}"
        )))
    }
}

// [WIN-19]
pub fn feature_get(name: &str) -> Result<Option<bool>, BackendError> {
    check_name(name)?;
    let args = vec![
        "/Online".to_string(),
        "/English".to_string(),
        "/Get-FeatureInfo".to_string(),
        format!("/FeatureName:{name}"),
    ];
    let finished = run_hidden(&dism_path(), &args)?;
    match classify_exit(finished.code) {
        DismStatus::UnknownFeature => Ok(None),
        DismStatus::Failed(code) => Err(BackendError(format!(
            "dism a échoué pour {name} (code 0x{code:08x})"
        ))),
        DismStatus::Done { .. } => parse_feature_state(&finished.output)
            .map(Some)
            .ok_or_else(|| BackendError(format!("état illisible pour la fonctionnalité {name}"))),
    }
}

// [WIN-20]
pub fn feature_set(name: &str, enabled: bool) -> Result<(), BackendError> {
    check_name(name)?;
    let verb = if enabled {
        "/Enable-Feature"
    } else {
        "/Disable-Feature"
    };
    let args = vec![
        "/Online".to_string(),
        "/English".to_string(),
        verb.to_string(),
        format!("/FeatureName:{name}"),
        "/NoRestart".to_string(),
    ];
    let finished = run_hidden(&dism_path(), &args)?;
    match classify_exit(finished.code) {
        DismStatus::Done { .. } => Ok(()),
        DismStatus::UnknownFeature => Err(BackendError(format!(
            "fonctionnalité inconnue sur ce système : {name}"
        ))),
        DismStatus::Failed(code) => Err(BackendError(format!(
            "dism a échoué pour {name} (code 0x{code:08x})"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\nDeployment Image Servicing and Management tool\n\nFeature Information:\n\nFeature Name : Recall\nDisplay Name : Recall\nRestart Required : Possible\nState : Disabled\n";

    #[test]
    fn parses_states() {
        assert_eq!(parse_feature_state(SAMPLE), Some(false));
        assert_eq!(parse_feature_state("State : Enabled\n"), Some(true));
        assert_eq!(parse_feature_state("State : Enable Pending\n"), Some(true));
        assert_eq!(
            parse_feature_state("State : Disabled with Payload Removed\n"),
            Some(false)
        );
        assert_eq!(parse_feature_state("Pas d'état ici\n"), None);
        assert_eq!(parse_feature_state("State : Inconnu\n"), None);
    }

    #[test]
    fn classifies_exit_codes() {
        assert_eq!(classify_exit(0), DismStatus::Done { restart: false });
        assert_eq!(classify_exit(3010), DismStatus::Done { restart: true });
        assert_eq!(
            classify_exit(0x800f_080c_u32 as i32),
            DismStatus::UnknownFeature
        );
        assert_eq!(classify_exit(87), DismStatus::Failed(87));
    }

    #[test]
    fn validates_feature_names() {
        assert!(valid_feature_name("Recall"));
        assert!(valid_feature_name("Microsoft-Windows-Subsystem-Linux"));
        assert!(!valid_feature_name(""));
        assert!(!valid_feature_name("a b"));
        assert!(!valid_feature_name("x /y"));
        assert!(!valid_feature_name("x&y"));
    }
}
