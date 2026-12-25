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
}
