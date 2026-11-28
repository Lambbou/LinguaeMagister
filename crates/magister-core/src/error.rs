use thiserror::Error;

/// Erreurs unifiées du noyau `magister-core`.
#[derive(Debug, Error)]
pub enum MagisterError {
    #[error("Erreur d'entrée/sortie : {0}")]
    Io(#[from] std::io::Error),

    #[error("Erreur de sérialisation JSON : {0}")]
    Json(#[from] serde_json::Error),

    #[error("Erreur SQLite : {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("Textus non inventus est ({0})")]
    NotFound(String),

    #[error("Validation échouée : {0}")]
    Validation(String),
}

pub type Result<T> = std::result::Result<T, MagisterError>;
