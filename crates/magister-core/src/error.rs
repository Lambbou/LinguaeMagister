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

    #[error("Erreur réseau HTTP : {0}")]
    Http(#[from] reqwest::Error),

    #[error("Clavis API non inventa est in ambitu vel .env.local.")]
    MissingApiKey,

    #[error("Erreur API Gemini (HTTP {status}) : {message}")]
    GeminiApi { status: u16, message: String },

    #[error("Nulla responsio a Gemini accepta est ({0})")]
    EmptyAiResponse(String),

    #[error("Textus non inventus est ({0})")]
    NotFound(String),

    #[error("Validation échouée : {0}")]
    Validation(String),
}

pub type Result<T> = std::result::Result<T, MagisterError>;
