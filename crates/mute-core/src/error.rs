use thiserror::Error;

// [ERR-01]
#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("catalogue illisible : {0}")]
    Json(#[from] serde_json::Error),
    #[error("réglage « {id} » : {reason}")]
    Invalid { id: String, reason: String },
    #[error("identifiant en double : {0}")]
    DuplicateId(String),
    #[error("catalogue vide")]
    Empty,
}

// [ERR-02]
#[derive(Debug, Error)]
#[error("{0}")]
pub struct BackendError(pub String);

// [ERR-03]
#[derive(Debug, Error)]
pub enum EngineError {
    #[error("réglage inconnu : {0}")]
    UnknownTweak(String),
    #[error("aucun réglage sélectionné")]
    EmptySelection,
    #[error("{0}")]
    Journal(#[from] StoreError),
}

// [ERR-04]
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("journal « {path} » inaccessible : {reason}")]
    Io { path: String, reason: String },
    #[error("journal « {path} » illisible : {reason}")]
    Format { path: String, reason: String },
}

// [ERR-05]
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CliError {
    #[error("option inconnue : {0}")]
    UnknownOption(String),
    #[error("valeur manquante pour {0}")]
    MissingValue(String),
    #[error("profil inconnu : {0} (personnel ou poste)")]
    UnknownProfile(String),
    #[error("indiquer une opération : --liste, --apercu, --appliquer ou --annuler")]
    NoOperation,
    #[error("une seule opération à la fois")]
    TooManyOperations,
    #[error("--profil et --reglages s'excluent")]
    SelectionConflict,
}
