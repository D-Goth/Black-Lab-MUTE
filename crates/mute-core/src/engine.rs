use serde::{Deserialize, Serialize};

use crate::backend::{Backend, ServiceStart};
use crate::catalog::{Action, Catalog, Hive, Profile, RegValue, Reversibility, Risk, Tweak};
use crate::error::EngineError;

// [ENG-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Preview,
    Apply,
}

// [ENG-02]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Ok,
    Skip,
    Info,
    Error,
}

// [ENG-03]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    pub level: Level,
    pub text: String,
}

// [ENG-04]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Done,
    Nothing,
    Partial,
    Failed,
}

// [ENG-05]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemReport {
    pub id: String,
    pub title: String,
    pub outcome: Outcome,
    pub lines: Vec<Line>,
}

// [ENG-06]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub mode: Mode,
    pub items: Vec<ItemReport>,
    pub freed_bytes: u64,
    pub restart_needed: bool,
}

// [ENG-07]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum JournalEntry {
    Registry {
        hive: Hive,
        path: String,
        name: String,
        previous: Option<RegValue>,
    },
    Service {
        name: String,
        previous: ServiceStart,
    },
    Feature {
        name: String,
        was_enabled: bool,
    },
}

// [ENG-08]
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Journal {
    pub entries: Vec<JournalEntry>,
}

impl Journal {
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

// [ENG-09]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TweakState {
    Applied,
    Partial,
    NotApplied,
    OneShot,
}

// [ENG-10]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakStatus {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub risk: Risk,
    pub restart: bool,
    pub profiles: Vec<Profile>,
    pub reversibility: Reversibility,
    pub state: TweakState,
}

// [ENG-11]
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["o", "Ko", "Mo", "Go"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} o")
    } else {
        format!("{value:.1} {}", UNITS[unit]).replace('.', ",")
    }
}

fn key_label(hive: Hive, path: &str, name: &str) -> String {
    format!("{}\\{path}\\{name}", hive.label())
}

// [ENG-12]
pub fn inspect(catalog: &Catalog, backend: &dyn Backend) -> Vec<TweakStatus> {
    catalog
        .tweaks
        .iter()
        .map(|tweak| TweakStatus {
            id: tweak.id.clone(),
            title: tweak.title.clone(),
            description: tweak.description.clone(),
            category: tweak.category.clone(),
            risk: tweak.risk,
            restart: tweak.restart,
            profiles: tweak.profiles.clone(),
            reversibility: tweak.reversibility(),
            state: tweak_state(tweak, backend),
        })
        .collect()
}

fn tweak_state(tweak: &Tweak, backend: &dyn Backend) -> TweakState {
    let mut applied = 0;
    let mut pending = 0;
    for action in &tweak.actions {
        match action_applied(action, backend) {
            Some(true) => applied += 1,
            Some(false) => pending += 1,
            None => {}
        }
    }
    match (applied, pending) {
        (0, 0) => TweakState::OneShot,
        (_, 0) => TweakState::Applied,
        (0, _) => TweakState::NotApplied,
        _ => TweakState::Partial,
    }
}

fn action_applied(action: &Action, backend: &dyn Backend) -> Option<bool> {
    match action {
        Action::Registry { hive, path, values } => {
            let mut all = true;
            for (name, wanted) in values {
                let current = backend.registry_get(*hive, path, name).ok()?;
                all &= current.as_ref() == Some(wanted);
            }
            Some(all)
        }
        Action::RegistryDelete { hive, path, names } => {
            let mut all = true;
            for name in names {
                all &= backend.registry_get(*hive, path, name).ok()?.is_none();
            }
            Some(all)
        }
        Action::Appx { names } => {
            let mut all = true;
            for name in names {
                all &= backend.appx_find(name).ok()?.is_empty();
            }
            Some(all)
        }
        Action::Service { names } => {
            let mut all = true;
            for name in names {
                all &= matches!(
                    backend.service_get(name).ok()?,
                    None | Some(ServiceStart::Disabled)
                );
            }
            Some(all)
        }
        Action::Feature { name } => Some(!backend.feature_get(name).ok()?.unwrap_or(false)),
        Action::Uninstall { candidates, .. } => {
            Some(backend.uninstall_find(candidates).ok()?.is_none())
        }
        Action::Clean { .. } | Action::RestorePoint { .. } => None,
    }
}

struct Tally {
    lines: Vec<Line>,
    ok: usize,
    info: usize,
    errors: usize,
    freed: u64,
}

impl Tally {
    fn new() -> Self {
        Self {
            lines: Vec::new(),
            ok: 0,
            info: 0,
            errors: 0,
            freed: 0,
        }
    }

    fn push(&mut self, level: Level, text: String) {
        match level {
            Level::Ok => self.ok += 1,
            Level::Info => self.info += 1,
            Level::Error => self.errors += 1,
            Level::Skip => {}
        }
        self.lines.push(Line { level, text });
    }

    fn fail(&mut self, subject: &str, error: impl std::fmt::Display) {
        self.push(Level::Error, format!("{subject} : {error}"));
    }

    fn outcome(&self) -> Outcome {
        match (self.errors, self.ok + self.info) {
            (0, 0) => Outcome::Nothing,
            (0, _) => Outcome::Done,
            (_, 0) => Outcome::Failed,
            _ => Outcome::Partial,
        }
    }
}

struct Run<'a> {
    mode: Mode,
    backend: &'a mut dyn Backend,
    journal: &'a mut Journal,
    tally: Tally,
}

// [ENG-13]
pub fn run_selected(
    catalog: &Catalog,
    ids: &[String],
    mode: Mode,
    backend: &mut dyn Backend,
    journal: &mut Journal,
) -> Result<Report, EngineError> {
    if ids.is_empty() {
        return Err(EngineError::EmptySelection);
    }
    for id in ids {
        if catalog.get(id).is_none() {
            return Err(EngineError::UnknownTweak(id.clone()));
        }
    }
    let mut items = Vec::new();
    let mut freed_bytes = 0;
    let mut restart_needed = false;
    let mut run = Run {
        mode,
        backend,
        journal,
        tally: Tally::new(),
    };
    for tweak in catalog.tweaks.iter().filter(|t| ids.contains(&t.id)) {
        run.tally = Tally::new();
        for action in &tweak.actions {
            run.action(action);
        }
        if mode == Mode::Apply && run.tally.ok > 0 && tweak.restart {
            restart_needed = true;
        }
        freed_bytes += run.tally.freed;
        items.push(ItemReport {
            id: tweak.id.clone(),
            title: tweak.title.clone(),
            outcome: run.tally.outcome(),
            lines: std::mem::take(&mut run.tally.lines),
        });
    }
    Ok(Report {
        mode,
        items,
        freed_bytes,
        restart_needed,
    })
}

impl Run<'_> {
    fn preview(&self) -> bool {
        self.mode == Mode::Preview
    }

    fn action(&mut self, action: &Action) {
        match action {
            Action::Registry { hive, path, values } => {
                for (name, wanted) in values {
                    self.registry_set(*hive, path, name, wanted);
                }
            }
            Action::RegistryDelete { hive, path, names } => {
                for name in names {
                    self.registry_delete(*hive, path, name);
                }
            }
            Action::Appx { names } => {
                for name in names {
                    self.appx(name);
                }
            }
            Action::Service { names } => {
                for name in names {
                    self.service(name);
                }
            }
            Action::Feature { name } => self.feature(name),
            Action::Uninstall { candidates, args } => self.uninstall(candidates, args),
            Action::Clean { paths } => {
                for path in paths {
                    self.clean(path);
                }
            }
            Action::RestorePoint { description } => self.restore_point(description),
        }
    }

    fn restore_point(&mut self, description: &str) {
        if self.preview() {
            return self
                .tally
                .push(Level::Info, "Point de restauration à créer".to_string());
        }
        match self.backend.restore_point(description) {
            Ok(()) => self
                .tally
                .push(Level::Ok, "Point de restauration créé".to_string()),
            Err(e) => self.tally.fail("Point de restauration", e),
        }
    }

    fn registry_set(&mut self, hive: Hive, path: &str, name: &str, wanted: &RegValue) {
        let label = key_label(hive, path, name);
        let current = match self.backend.registry_get(hive, path, name) {
            Ok(v) => v,
            Err(e) => return self.tally.fail(&label, e),
        };
        if current.as_ref() == Some(wanted) {
            return self.tally.push(
                Level::Skip,
                format!("{label} : déjà à {}", wanted.display()),
            );
        }
        let before = current
            .as_ref()
            .map_or_else(|| "absent".to_string(), RegValue::display);
        if self.preview() {
            return self.tally.push(
                Level::Info,
                format!("{label} : {before} → {}", wanted.display()),
            );
        }
        match self.backend.registry_set(hive, path, name, wanted) {
            Ok(()) => {
                self.journal.entries.push(JournalEntry::Registry {
                    hive,
                    path: path.to_string(),
                    name: name.to_string(),
                    previous: current,
                });
                self.tally.push(
                    Level::Ok,
                    format!("{label} : {before} → {}", wanted.display()),
                );
            }
            Err(e) => self.tally.fail(&label, e),
        }
    }

    fn registry_delete(&mut self, hive: Hive, path: &str, name: &str) {
        let label = key_label(hive, path, name);
        let current = match self.backend.registry_get(hive, path, name) {
            Ok(v) => v,
            Err(e) => return self.tally.fail(&label, e),
        };
        if current.is_none() {
            return self
                .tally
                .push(Level::Skip, format!("{label} : déjà absent"));
        }
        if self.preview() {
            return self
                .tally
                .push(Level::Info, format!("{label} : sera supprimé"));
        }
        match self.backend.registry_delete(hive, path, name) {
            Ok(()) => {
                self.journal.entries.push(JournalEntry::Registry {
                    hive,
                    path: path.to_string(),
                    name: name.to_string(),
                    previous: current,
                });
                self.tally.push(Level::Ok, format!("{label} : supprimé"));
            }
            Err(e) => self.tally.fail(&label, e),
        }
    }

    fn appx(&mut self, name: &str) {
        let found = match self.backend.appx_find(name) {
            Ok(v) => v,
            Err(e) => return self.tally.fail(name, e),
        };
        if found.is_empty() {
            return self.tally.push(Level::Skip, format!("{name} : absent"));
        }
        if self.preview() {
            return self.tally.push(
                Level::Info,
                format!("{name} : {} paquet(s) à supprimer", found.len()),
            );
        }
        let mut errors = 0;
        for full in &found {
            if let Err(e) = self.backend.appx_remove(full) {
                errors += 1;
                self.tally.fail(full, e);
            }
        }
        if errors < found.len() {
            self.tally.push(Level::Ok, format!("{name} : supprimé"));
        }
    }

    fn service(&mut self, name: &str) {
        let current = match self.backend.service_get(name) {
            Ok(v) => v,
            Err(e) => return self.tally.fail(name, e),
        };
        let previous = match current {
            None => {
                return self
                    .tally
                    .push(Level::Skip, format!("Service {name} : absent"));
            }
            Some(ServiceStart::Disabled) => {
                return self
                    .tally
                    .push(Level::Skip, format!("Service {name} : déjà désactivé"));
            }
            Some(start) => start,
        };
        if self.preview() {
            return self
                .tally
                .push(Level::Info, format!("Service {name} : sera désactivé"));
        }
        match self.backend.service_set(name, ServiceStart::Disabled) {
            Ok(()) => {
                self.journal.entries.push(JournalEntry::Service {
                    name: name.to_string(),
                    previous,
                });
                self.tally
                    .push(Level::Ok, format!("Service {name} : désactivé"));
            }
            Err(e) => self.tally.fail(&format!("Service {name}"), e),
        }
    }

    fn feature(&mut self, name: &str) {
        match self.backend.feature_get(name) {
            Err(e) => self.tally.fail(name, e),
            Ok(Some(true)) => {
                if self.preview() {
                    return self.tally.push(
                        Level::Info,
                        format!("Fonctionnalité {name} : sera désactivée"),
                    );
                }
                match self.backend.feature_set(name, false) {
                    Ok(()) => {
                        self.journal.entries.push(JournalEntry::Feature {
                            name: name.to_string(),
                            was_enabled: true,
                        });
                        self.tally
                            .push(Level::Ok, format!("Fonctionnalité {name} : désactivée"));
                    }
                    Err(e) => self.tally.fail(&format!("Fonctionnalité {name}"), e),
                }
            }
            Ok(_) => self.tally.push(
                Level::Skip,
                format!("Fonctionnalité {name} : absente ou déjà désactivée"),
            ),
        }
    }

    fn uninstall(&mut self, candidates: &[String], args: &str) {
        let program = match self.backend.uninstall_find(candidates) {
            Ok(Some(p)) => p,
            Ok(None) => {
                return self.tally.push(
                    Level::Skip,
                    "Désinstallateur introuvable (déjà absent)".to_string(),
                );
            }
            Err(e) => return self.tally.fail("Désinstallation", e),
        };
        if self.preview() {
            return self
                .tally
                .push(Level::Info, format!("{program} {args} : sera exécuté"));
        }
        match self.backend.uninstall_run(&program, args) {
            Ok(()) => self
                .tally
                .push(Level::Ok, format!("{program} {args} : exécuté")),
            Err(e) => self.tally.fail(&program, e),
        }
    }

    fn clean(&mut self, path: &str) {
        let result = if self.preview() {
            self.backend.clean_measure(path)
        } else {
            self.backend.clean_run(path)
        };
        match result {
            Err(e) => self.tally.fail(path, e),
            Ok(0) => self
                .tally
                .push(Level::Skip, format!("{path} : rien à nettoyer")),
            Ok(bytes) if self.preview() => self.tally.push(
                Level::Info,
                format!("{path} : environ {} à libérer", human_size(bytes)),
            ),
            Ok(bytes) => {
                self.tally.freed += bytes;
                self.tally
                    .push(Level::Ok, format!("{path} : {} libérés", human_size(bytes)));
            }
        }
    }
}

// [ENG-14]
pub fn revert(backend: &mut dyn Backend, journal: &mut Journal) -> Report {
    let mut tally = Tally::new();
    let entries = std::mem::take(&mut journal.entries);
    let mut remaining = Vec::new();
    for entry in entries.into_iter().rev() {
        match revert_entry(&entry, backend) {
            Ok(text) => tally.push(Level::Ok, text),
            Err(text) => {
                tally.push(Level::Error, text);
                remaining.push(entry);
            }
        }
    }
    remaining.reverse();
    journal.entries = remaining;
    if tally.lines.is_empty() {
        tally.push(Level::Skip, "Aucun changement à annuler".to_string());
    }
    Report {
        mode: Mode::Apply,
        items: vec![ItemReport {
            id: "revert".to_string(),
            title: "Annulation des changements".to_string(),
            outcome: tally.outcome(),
            lines: tally.lines,
        }],
        freed_bytes: 0,
        restart_needed: false,
    }
}

fn revert_entry(entry: &JournalEntry, backend: &mut dyn Backend) -> Result<String, String> {
    match entry {
        JournalEntry::Registry {
            hive,
            path,
            name,
            previous,
        } => {
            let label = key_label(*hive, path, name);
            let result = match previous {
                Some(value) => backend.registry_set(*hive, path, name, value),
                None => backend.registry_delete(*hive, path, name),
            };
            match result {
                Ok(()) => Ok(format!("{label} : restauré")),
                Err(e) => Err(format!("{label} : {e}")),
            }
        }
        JournalEntry::Service { name, previous } => match backend.service_set(name, *previous) {
            Ok(()) => Ok(format!("Service {name} : restauré")),
            Err(e) => Err(format!("Service {name} : {e}")),
        },
        JournalEntry::Feature { name, was_enabled } => {
            match backend.feature_set(name, *was_enabled) {
                Ok(()) => Ok(format!("Fonctionnalité {name} : restaurée")),
                Err(e) => Err(format!("Fonctionnalité {name} : {e}")),
            }
        }
    }
}
