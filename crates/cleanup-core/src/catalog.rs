use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::error::CatalogError;

// [CAT-01]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hive {
    Hkcu,
    Hklm,
}

impl Hive {
    pub fn label(self) -> &'static str {
        match self {
            Hive::Hkcu => "HKCU",
            Hive::Hklm => "HKLM",
        }
    }
}

// [CAT-02]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RegValue {
    Dword(u32),
    Text(String),
}

impl RegValue {
    pub fn display(&self) -> String {
        match self {
            RegValue::Dword(v) => v.to_string(),
            RegValue::Text(v) => format!("\"{v}\""),
        }
    }
}

// [CAT-03]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    Personal,
    Workstation,
}

// [CAT-04]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Risk {
    Low,
    Medium,
    High,
}

// [CAT-05]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Registry {
        hive: Hive,
        path: String,
        values: BTreeMap<String, RegValue>,
    },
    RegistryDelete {
        hive: Hive,
        path: String,
        names: Vec<String>,
    },
    Appx {
        names: Vec<String>,
    },
    Service {
        names: Vec<String>,
    },
    Feature {
        name: String,
    },
    Uninstall {
        candidates: Vec<String>,
        args: String,
    },
    Clean {
        paths: Vec<String>,
    },
    RestorePoint {
        description: String,
    },
}

// [CAT-06]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Reversibility {
    Full,
    Partial,
    None,
    Neutral,
}

// [CAT-07]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tweak {
    pub id: String,
    pub title: String,
    pub description: String,
    pub category: String,
    pub risk: Risk,
    #[serde(default)]
    pub restart: bool,
    pub profiles: Vec<Profile>,
    pub actions: Vec<Action>,
}

impl Action {
    pub fn is_neutral(&self) -> bool {
        matches!(self, Action::Clean { .. } | Action::RestorePoint { .. })
    }

    pub fn is_reversible(&self) -> bool {
        matches!(
            self,
            Action::Registry { .. }
                | Action::RegistryDelete { .. }
                | Action::Service { .. }
                | Action::Feature { .. }
        )
    }
}

impl Tweak {
    pub fn reversibility(&self) -> Reversibility {
        let counted: Vec<&Action> = self.actions.iter().filter(|a| !a.is_neutral()).collect();
        if counted.is_empty() {
            return Reversibility::Neutral;
        }
        let reversible = counted.iter().filter(|a| a.is_reversible()).count();
        if reversible == counted.len() {
            Reversibility::Full
        } else if reversible == 0 {
            Reversibility::None
        } else {
            Reversibility::Partial
        }
    }
}

// [CAT-08]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    pub tweaks: Vec<Tweak>,
}

impl Catalog {
    pub fn from_json(json: &str) -> Result<Self, CatalogError> {
        let catalog: Catalog = serde_json::from_str(json)?;
        catalog.validate()?;
        Ok(catalog)
    }

    pub fn builtin() -> Result<Self, CatalogError> {
        Self::from_json(include_str!("../catalog/fr.json"))
    }

    pub fn get(&self, id: &str) -> Option<&Tweak> {
        self.tweaks.iter().find(|t| t.id == id)
    }

    // [CAT-09]
    pub fn validate(&self) -> Result<(), CatalogError> {
        if self.tweaks.is_empty() {
            return Err(CatalogError::Empty);
        }
        let mut seen = HashSet::new();
        for tweak in &self.tweaks {
            if !seen.insert(tweak.id.as_str()) {
                return Err(CatalogError::DuplicateId(tweak.id.clone()));
            }
            validate_tweak(tweak)?;
        }
        Ok(())
    }
}

fn invalid(tweak: &Tweak, reason: &str) -> CatalogError {
    CatalogError::Invalid {
        id: tweak.id.clone(),
        reason: reason.to_string(),
    }
}

// [CAT-10]
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 48
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn validate_tweak(tweak: &Tweak) -> Result<(), CatalogError> {
    if !is_valid_id(&tweak.id) {
        return Err(invalid(tweak, "identifiant invalide"));
    }
    if tweak.title.trim().is_empty()
        || tweak.description.trim().is_empty()
        || tweak.category.trim().is_empty()
    {
        return Err(invalid(tweak, "titre, description ou catégorie vide"));
    }
    if tweak.actions.is_empty() {
        return Err(invalid(tweak, "aucune action"));
    }
    for action in &tweak.actions {
        validate_action(tweak, action)?;
    }
    Ok(())
}

fn validate_key_path(tweak: &Tweak, path: &str) -> Result<(), CatalogError> {
    if path.is_empty() || path.starts_with('\\') || path.ends_with('\\') || path.contains('/') {
        return Err(invalid(tweak, "chemin de registre invalide"));
    }
    Ok(())
}

fn validate_names(tweak: &Tweak, names: &[String], label: &str) -> Result<(), CatalogError> {
    if names.is_empty() {
        return Err(invalid(tweak, &format!("{label} : liste vide")));
    }
    let clean = names.iter().all(|n| {
        !n.is_empty()
            && n.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')
    });
    if !clean {
        return Err(invalid(tweak, &format!("{label} : nom invalide")));
    }
    Ok(())
}

// [CAT-11]
pub fn is_safe_clean_path(path: &str) -> bool {
    let Some(rest) = path.strip_prefix('%') else {
        return false;
    };
    let Some((var, tail)) = rest.split_once('%') else {
        return false;
    };
    let var_ok = !var.is_empty() && var.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    if !var_ok {
        return false;
    }
    if tail.is_empty() {
        return var.eq_ignore_ascii_case("TEMP") || var.eq_ignore_ascii_case("TMP");
    }
    let tail = tail.strip_prefix('\\').unwrap_or(tail);
    !tail.is_empty() && !tail.split('\\').any(|s| s == ".." || s.is_empty())
}

fn validate_action(tweak: &Tweak, action: &Action) -> Result<(), CatalogError> {
    match action {
        Action::Registry { path, values, .. } => {
            validate_key_path(tweak, path)?;
            if values.is_empty() || values.keys().any(|k| k.is_empty()) {
                return Err(invalid(tweak, "registre : valeurs vides ou sans nom"));
            }
        }
        Action::RegistryDelete { path, names, .. } => {
            validate_key_path(tweak, path)?;
            if names.is_empty() || names.iter().any(|n| n.is_empty()) {
                return Err(invalid(tweak, "registre : noms vides"));
            }
        }
        Action::Appx { names } => validate_names(tweak, names, "applications")?,
        Action::Service { names } => validate_names(tweak, names, "services")?,
        Action::Feature { name } => {
            validate_names(tweak, std::slice::from_ref(name), "fonctionnalité")?
        }
        Action::Uninstall { candidates, .. } => {
            if candidates.is_empty() || candidates.iter().any(|c| !is_safe_clean_path(c)) {
                return Err(invalid(tweak, "désinstallation : programme invalide"));
            }
        }
        Action::Clean { paths } => {
            if paths.is_empty() || paths.iter().any(|p| !is_safe_clean_path(p)) {
                return Err(invalid(tweak, "nettoyage : chemin non autorisé"));
            }
        }
        Action::RestorePoint { description } => {
            if description.trim().is_empty() || description.len() > 128 {
                return Err(invalid(
                    tweak,
                    "point de restauration : description invalide",
                ));
            }
        }
    }
    Ok(())
}
