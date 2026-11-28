use thiserror::Error;

/// Erreurs unifiées du noyau `magister-core` (messages d'interface en latin).
#[derive(Debug, Error)]
pub enum MagisterError {
    #[error("Errore legendi vel scribendi : {0}")]
    Io(#[from] std::io::Error),

    #[error("Tabula JSON invalida : {0}")]
    Json(#[from] serde_json::Error),

    #[error("Errore tabulae SQLite : {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("Errore communicationis HTTP : {0}")]
    Http(#[from] reqwest::Error),

    #[error("Clavis API non inventa est in ambitu vel .env.local.")]
    MissingApiKey,

    #[error("Errore ab API Gemini (HTTP {status}) : {message}")]
    GeminiApi { status: u16, message: String },

    #[error("Nulla responsio a Gemini accepta est ({0})")]
    EmptyAiResponse(String),

    #[error("Textus non inventus est ({0})")]
    NotFound(String),

    #[error("Actio irrita : {0}")]
    Validation(String),
}

pub type Result<T> = std::result::Result<T, MagisterError>;
