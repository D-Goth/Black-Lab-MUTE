use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::engine::Journal;
use crate::error::StoreError;

// [STO-01]
#[derive(Debug, Clone)]
pub struct JournalStore {
    path: PathBuf,
}

impl JournalStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn load(&self) -> Result<Journal, StoreError> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Journal::default()),
            Err(e) => return Err(self.io_error(e)),
        };
        serde_json::from_str(&text).map_err(|e| StoreError::Format {
            path: self.path.display().to_string(),
            reason: e.to_string(),
        })
    }

    pub fn load_or_quarantine(&self) -> (Journal, Option<String>) {
        match self.load() {
            Ok(journal) => (journal, None),
            Err(error) => {
                let mut quarantine = self.path.clone().into_os_string();
                quarantine.push(".corrompu");
                let moved = fs::rename(&self.path, PathBuf::from(&quarantine)).is_ok();
                let notice = if moved {
                    format!(
                        "{error}. Le fichier a été conservé sous le nom « journal.json.corrompu »."
                    )
                } else {
                    error.to_string()
                };
                (Journal::default(), Some(notice))
            }
        }
    }

    pub fn save(&self, journal: &Journal) -> Result<(), StoreError> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|e| self.io_error(e))?;
        }
        let json = serde_json::to_string_pretty(journal).map_err(|e| StoreError::Format {
            path: self.path.display().to_string(),
            reason: e.to_string(),
        })?;
        let mut temp = self.path.clone().into_os_string();
        temp.push(".tmp");
        let temp = PathBuf::from(temp);
        let mut file = fs::File::create(&temp).map_err(|e| self.io_error(e))?;
        file.write_all(json.as_bytes())
            .and_then(|()| file.sync_all())
            .map_err(|e| self.io_error(e))?;
        drop(file);
        fs::rename(&temp, &self.path).map_err(|e| self.io_error(e))
    }

    fn io_error(&self, error: std::io::Error) -> StoreError {
        StoreError::Io {
            path: self.path.display().to_string(),
            reason: error.to_string(),
        }
    }
}
