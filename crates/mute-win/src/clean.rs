use std::fs;
use std::path::{Path, PathBuf};

use mute_core::BackendError;

use crate::paths;

fn resolve(pattern: &str) -> Result<PathBuf, BackendError> {
    let expanded = paths::expand(pattern)
        .ok_or_else(|| BackendError(format!("variable d'environnement introuvable : {pattern}")))?;
    check_root(PathBuf::from(expanded))
}

// [WIN-04]
pub fn check_root(root: PathBuf) -> Result<PathBuf, BackendError> {
    if root.components().count() < 3 {
        return Err(BackendError(format!(
            "dossier trop proche de la racine, nettoyage refusé : {}",
            root.display()
        )));
    }
    Ok(root)
}

// [WIN-05]
pub fn tree_size(path: &Path) -> u64 {
    let mut total = 0u64;
    let mut stack = vec![path.to_path_buf()];
    while let Some(current) = stack.pop() {
        let Ok(meta) = fs::symlink_metadata(&current) else {
            continue;
        };
        if meta.is_dir() && !meta.file_type().is_symlink() {
            if let Ok(entries) = fs::read_dir(&current) {
                stack.extend(entries.flatten().map(|entry| entry.path()));
            }
        } else if meta.is_file() {
            total += meta.len();
        }
    }
    total
}

// [WIN-06]
pub fn clear(root: &Path) -> Result<u64, BackendError> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => {
            return Err(BackendError(format!(
                "lecture de {} impossible : {e}",
                root.display()
            )));
        }
    };
    let mut freed = 0u64;
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        let before = tree_size(&path);
        let removed = if meta.is_dir() && !meta.file_type().is_symlink() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path).or_else(|first| {
                if meta.file_type().is_symlink() {
                    fs::remove_dir(&path)
                } else {
                    Err(first)
                }
            })
        };
        drop(removed);
        freed += before.saturating_sub(tree_size(&path));
    }
    Ok(freed)
}

// [WIN-07]
pub fn measure_pattern(pattern: &str) -> Result<u64, BackendError> {
    Ok(tree_size(&resolve(pattern)?))
}

// [WIN-08]
pub fn clear_pattern(pattern: &str) -> Result<u64, BackendError> {
    clear(&resolve(pattern)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mute-win-{name}-{}", std::process::id()));
        drop(fs::remove_dir_all(&dir));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn measures_and_clears_contents_but_keeps_root() {
        let root = scratch("clear");
        fs::write(root.join("a.bin"), vec![0u8; 100]).unwrap();
        fs::create_dir_all(root.join("sub").join("deep")).unwrap();
        fs::write(root.join("sub").join("deep").join("b.bin"), vec![0u8; 50]).unwrap();
        assert_eq!(tree_size(&root), 150);
        assert_eq!(clear(&root).unwrap(), 150);
        assert!(root.exists());
        assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
        drop(fs::remove_dir_all(&root));
    }

    #[test]
    fn missing_folder_is_zero() {
        let root = scratch("missing").join("absent");
        assert_eq!(clear(&root).unwrap(), 0);
        assert_eq!(tree_size(&root), 0);
    }

    #[test]
    fn refuses_roots() {
        assert!(check_root(PathBuf::from("/")).is_err());
        assert!(check_root(PathBuf::from("/tmp")).is_err());
        assert!(check_root(PathBuf::from("/tmp/a/b")).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn does_not_follow_symlinks() {
        let root = scratch("link");
        let outside = scratch("outside");
        fs::write(outside.join("keep.bin"), vec![0u8; 10]).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("lien")).unwrap();
        clear(&root).unwrap();
        assert!(outside.join("keep.bin").exists());
        drop(fs::remove_dir_all(&root));
        drop(fs::remove_dir_all(&outside));
    }
}
