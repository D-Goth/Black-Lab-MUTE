use std::path::PathBuf;

// [WIN-01]
pub fn expand_with(input: &str, lookup: impl Fn(&str) -> Option<String>) -> Option<String> {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let end = after.find('%')?;
        let name = &after[..end];
        let valid = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '(' | ')'));
        if !valid {
            return None;
        }
        out.push_str(&lookup(name)?);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Some(out)
}

// [WIN-02]
pub fn expand(input: &str) -> Option<String> {
    expand_with(input, |name| std::env::var(name).ok())
}

// [WIN-03]
#[cfg(windows)]
pub fn data_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|base| PathBuf::from(base).join("Black-Lab").join("MUTE"))
}

// [WIN-33]
#[cfg(not(windows))]
pub fn data_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("share"))
        })?;
    Some(base.join("black-lab").join("mute"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup(name: &str) -> Option<String> {
        match name {
            "TEMP" => Some("C:\\Users\\x\\AppData\\Local\\Temp".to_string()),
            "SystemRoot" => Some("C:\\Windows".to_string()),
            _ => None,
        }
    }

    #[test]
    fn expands_known_variables() {
        assert_eq!(
            expand_with("%SystemRoot%\\Temp", lookup).as_deref(),
            Some("C:\\Windows\\Temp")
        );
        assert_eq!(
            expand_with("%TEMP%", lookup).as_deref(),
            Some("C:\\Users\\x\\AppData\\Local\\Temp")
        );
    }

    #[test]
    fn rejects_unknown_or_malformed() {
        assert_eq!(expand_with("%NOPE%\\x", lookup), None);
        assert_eq!(expand_with("%TEMP\\x", lookup), None);
        assert_eq!(expand_with("%%", lookup), None);
        assert_eq!(expand_with("%A B%", lookup), None);
    }

    #[test]
    fn keeps_plain_text() {
        assert_eq!(expand_with("C:\\x", lookup).as_deref(), Some("C:\\x"));
    }
}
