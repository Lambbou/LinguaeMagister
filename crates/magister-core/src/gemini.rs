use std::fmt;
use std::fs;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use base64::Engine as _;
use reqwest::header::HeaderValue;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::error::{MagisterError, Result};
use crate::languages::get_language;
use crate::models::{Paragraph, TextDocument, Token};
use crate::text_ops::{create_document_from_raw, is_pure_punctuation, reconstruct_raw_text};

pub const DEFAULT_GEMINI_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
pub const DEFAULT_GEMINI_MODEL: &str = "gemini-2.5-flash";
pub const DEFAULT_MAX_TOKENS_PER_GLOSS_BATCH: usize = 180;

/// Requête de création d'un nouveau texte via Gemini (*Generare Novum Textum*).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateTextRequest {
    pub prompt: String,
    pub source_language: String,
    pub target_language: String,
    pub with_interlinear: bool,
}

/// Image chargée en mémoire pour l'extraction multimodale de texte (photographies de pages / ouvrages anciens).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImagePayload {
    pub mime_type: String,
    pub data: Vec<u8>,
    pub label: Option<String>,
}

impl ImagePayload {
    /// Charge un fichier image (`.png`, `.jpg`, `.jpeg`, `.webp`) et détecte automatiquement son type MIME.
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self> {
        let path_ref = path.as_ref();
        let bytes = fs::read(path_ref)?;
        if bytes.is_empty() {
            return Err(MagisterError::Validation(format!(
                "Fasciculus imaginis vacuus est : {}",
                path_ref.display()
            )));
        }
        let mime_type = detect_image_mime(&bytes, path_ref);
        let label = path_ref
            .file_name()
            .and_then(|n| n.to_str())
            .map(ToOwned::to_owned);
        Ok(Self {
            mime_type,
            data: bytes,
            label,
        })
    }
}

fn detect_image_mime(bytes: &[u8], path: &Path) -> String {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return "image/png".to_string();
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return "image/jpeg".to_string();
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return "image/webp".to_string();
    }
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png".to_string(),
        Some("webp") => "image/webp".to_string(),
        Some("gif") => "image/gif".to_string(),
        _ => "image/jpeg".to_string(),
    }
}

/// Requête d'importation d'un texte unique à partir d'une ou plusieurs photographies d'ouvrage.
#[derive(Debug, Clone)]
pub struct OcrImportRequest {
    pub images: Vec<ImagePayload>,
    pub source_language: String,
    pub target_language: String,
    pub custom_instructions: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RawOcrTranscription {
    title: Option<String>,
    author: Option<String>,
    #[serde(default)]
    paragraphs: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawGeneratedText {
    title: Option<String>,
    author: Option<String>,
    has_interlinear: Option<bool>,
    #[serde(default)]
    content: Vec<Paragraph>,
}

/// Paire `(mot original, glose)` produite par Gemini lors de l'enrichissement interlinéaire.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct GlossPair {
    pub w: String,
    #[serde(default)]
    pub t: Option<String>,
}

/// Requête bas-niveau transmise au transport HTTP Gemini.
#[derive(Debug, Clone)]
pub struct TransportRequest {
    pub endpoint: String,
    pub api_key: String,
    pub payload: Value,
}

/// Futur asynchrone retourné par un [`GeminiTransport`].
pub type TransportFuture<'a> = Pin<Box<dyn Future<Output = Result<(u16, String)>> + Send + 'a>>;

/// Abstraction de transport asynchrone permettant l'exécution réelle via `reqwest`
/// ainsi que des tests déterministes en mémoire sans ouverture de socket réseau.
pub trait GeminiTransport: Send + Sync {
    fn send_generate<'a>(&'a self, req: TransportRequest) -> TransportFuture<'a>;
}

/// Transport HTTP de production basé sur `reqwest::Client`.
#[derive(Clone)]
pub struct ReqwestTransport {
    http: reqwest::Client,
}

impl ReqwestTransport {
    pub fn new() -> Result<Self> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(90))
            .build()?;
        Ok(Self { http })
    }

    /// Construit la requête `reqwest::Request` avec l'en-tête sensible `x-goog-api-key`
    /// (exposé pour vérification unitaire sans appel réseau).
    pub fn build_request(&self, req: &TransportRequest) -> Result<reqwest::Request> {
        let mut key_header = HeaderValue::from_str(&req.api_key).map_err(|_| {
            MagisterError::Validation("Clé API contenant des caractères HTTP invalides.".to_string())
        })?;
        key_header.set_sensitive(true);

        let built = self
            .http
            .post(&req.endpoint)
            .header("x-goog-api-key", key_header)
            .json(&req.payload)
            .build()?;
        Ok(built)
    }
}

impl GeminiTransport for ReqwestTransport {
    fn send_generate<'a>(&'a self, req: TransportRequest) -> TransportFuture<'a> {
        Box::pin(async move {
            let http_req = self.build_request(&req)?;
            let response = self.http.execute(http_req).await?;
            let status = response.status().as_u16();
            let body = response.text().await.unwrap_or_default();
            Ok((status, body))
        })
    }
}

#[derive(Debug, Deserialize)]
struct GeminiGenerateResponse {
    #[serde(default)]
    candidates: Vec<GeminiCandidate>,
}

#[derive(Debug, Deserialize)]
struct GeminiCandidate {
    content: Option<GeminiContent>,
}

#[derive(Debug, Deserialize)]
struct GeminiContent {
    #[serde(default)]
    parts: Vec<GeminiPart>,
}

#[derive(Debug, Deserialize)]
struct GeminiPart {
    text: Option<String>,
}

/// Extrait une clé API Gemini depuis le contenu brut d'un fichier `.env.local` ou `.env`.
/// Supporte à la fois le format `GEMINI_API_KEY = ...` (avec ou sans guillemets) et la clé brute `AIzaSy...`.
pub fn parse_api_key_from_env_contents(contents: &str) -> Option<String> {
    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let stripped = line.strip_prefix("export ").map(str::trim).unwrap_or(line);
        if let Some((key_part, val_part)) = stripped.split_once('=') {
            if key_part.trim() == "GEMINI_API_KEY" {
                let val = val_part
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .trim();
                if !val.is_empty() {
                    return Some(val.to_string());
                }
            }
        }
    }

    let trimmed_whole = contents.trim();
    if trimmed_whole.starts_with("AIzaSy") && !trimmed_whole.contains(char::is_whitespace) {
        return Some(trimmed_whole.to_string());
    }

    None
}

/// Résout la clé API Gemini par ordre de priorité :
/// 1. Variable d'environnement `GEMINI_API_KEY`
/// 2. Fichier `.env.local` puis `.env` dans `search_dir` (ou répertoire courant)
pub fn resolve_gemini_api_key(search_dir: Option<&Path>) -> Option<String> {
    if let Ok(env_val) = std::env::var("GEMINI_API_KEY") {
        let trimmed = env_val.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }

    let base_dir = search_dir
        .map(Path::to_path_buf)
        .or_else(|| std::env::current_dir().ok())?;

    for filename in [".env.local", ".env"] {
        let candidate = base_dir.join(filename);
        if candidate.exists() {
            if let Ok(raw) = fs::read_to_string(&candidate) {
                if let Some(key) = parse_api_key_from_env_contents(&raw) {
                    return Some(key);
                }
            }
        }
    }

    None
}

/// Schéma JSON attendu par Gemini (`Structured Outputs`) pour la génération complète d'un texte.
pub fn text_generation_schema() -> Value {
    json!({
        "type": "OBJECT",
        "properties": {
            "title": { "type": "STRING", "description": "Title of the generated text in Latin or original language" },
            "author": { "type": "STRING", "description": "Author name, e.g., 'Gemini Rhetor' or classical author" },
            "sourceLanguage": { "type": "STRING", "description": "Language of the original text" },
            "targetLanguage": { "type": "STRING", "description": "Language of the interlinear translations" },
            "hasInterlinear": { "type": "BOOLEAN", "description": "True if interlinear notes are populated, false otherwise" },
            "content": {
                "type": "ARRAY",
                "items": {
                    "type": "OBJECT",
                    "properties": {
                        "type": { "type": "STRING", "enum": ["paragraph"] },
                        "tokens": {
                            "type": "ARRAY",
                            "items": {
                                "type": "OBJECT",
                                "properties": {
                                    "w": { "type": "STRING", "description": "Word or punctuation token in the original language" },
                                    "t": { "type": "STRING", "nullable": true, "description": "Translation of this specific word in the target language." }
                                },
                                "required": ["w"]
                            }
                        }
                    },
                    "required": ["type", "tokens"]
                }
            }
        },
        "required": ["title", "author", "sourceLanguage", "targetLanguage", "hasInterlinear", "content"]
    })
}

/// Schéma JSON attendu par Gemini pour l'extraction philologique d'un texte depuis des photographies.
pub fn ocr_transcription_schema() -> Value {
    json!({
        "type": "OBJECT",
        "properties": {
            "title": {
                "type": "STRING",
                "description": "Title of the work or passage visible in the photographed pages, or a concise fitting Latin title if no heading is visible"
            },
            "author": {
                "type": "STRING",
                "description": "Author of the work if identifiable from the heading or text, otherwise 'Incertus Auctor'"
            },
            "paragraphs": {
                "type": "ARRAY",
                "items": { "type": "STRING" },
                "description": "Ordered paragraphs of the transcribed text in the original source language, seamlessly joined across all provided photographs"
            }
        },
        "required": ["title", "author", "paragraphs"]
    })
}

/// Schéma JSON attendu par Gemini pour la génération de gloses interlinéaires sur une séquence de tokens.
pub fn gloss_generation_schema() -> Value {
    json!({
        "type": "ARRAY",
        "items": {
            "type": "OBJECT",
            "properties": {
                "w": { "type": "STRING", "description": "The original word token exactly as provided" },
                "t": { "type": "STRING", "description": "The interlinear translation/note for this word" }
            },
            "required": ["w", "t"]
        }
    })
}

fn human_language_name(code_or_name: &str) -> String {
    if let Some(info) = get_language(code_or_name) {
        match info.code {
            "lat" => "Latin".to_string(),
            "grc" => "Ancient Greek".to_string(),
            "deu" => "German".to_string(),
            "ita" => "Italian".to_string(),
            "ell" => "Modern Greek".to_string(),
            "fra" => "French".to_string(),
            "eng" => "English".to_string(),
            _ => info.name_french.to_string(),
        }
    } else {
        code_or_name.trim().to_string()
    }
}

/// Aligne de façon résiliente la liste de gloses retournée par le modèle sur les tokens originaux,
/// afin qu'une éventuelle omission ou fusion d'un signe de ponctuation par le LLM ne décale pas toute la suite.
pub fn align_glosses_to_tokens(original: &[Token], generated: &[GlossPair]) -> Vec<Token> {
    if original.is_empty() {
        return Vec::new();
    }

    // Cas nominal rapide : correspondance exacte de taille 1:1
    if original.len() == generated.len() {
        return original
            .iter()
            .zip(generated.iter())
            .map(|(orig, gen_pair)| {
                let gloss = if is_pure_punctuation(&orig.w) {
                    None
                } else {
                    gen_pair
                        .t
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(ToOwned::to_owned)
                };
                Token {
                    w: orig.w.clone(),
                    t: gloss,
                }
            })
            .collect();
    }

    // Resynchronisation par fenêtre glissante (lookahead de 4 tokens) sur la forme `w`
    let mut aligned = Vec::with_capacity(original.len());
    let mut gen_cursor = 0_usize;

    for orig in original {
        if is_pure_punctuation(&orig.w) {
            if gen_cursor < generated.len() && generated[gen_cursor].w.trim() == orig.w.trim() {
                gen_cursor += 1;
            }
            aligned.push(Token {
                w: orig.w.clone(),
                t: None,
            });
            continue;
        }

        let orig_norm = orig.w.trim_matches(|c: char| c.is_ascii_punctuation());
        let search_end = (gen_cursor + 4).min(generated.len());
        let mut matched_idx = None;

        for (offset_idx, candidate) in generated[gen_cursor..search_end].iter().enumerate() {
            let cand_norm = candidate.w.trim_matches(|c: char| c.is_ascii_punctuation());
            if candidate.w.trim() == orig.w.trim()
                || (!orig_norm.is_empty() && cand_norm.eq_ignore_ascii_case(orig_norm))
            {
                matched_idx = Some(gen_cursor + offset_idx);
                break;
            }
        }

        let chosen_idx = matched_idx.or({
            if gen_cursor < generated.len() {
                Some(gen_cursor)
            } else {
                None
            }
        });

        if let Some(idx) = chosen_idx {
            let gloss = generated[idx]
                .t
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned);
            gen_cursor = idx + 1;
            aligned.push(Token {
                w: orig.w.clone(),
                t: gloss,
            });
        } else {
            aligned.push(orig.clone());
        }
    }

    aligned
}

/// Client asynchrone pour l'API Google Gemini (`Structured Outputs`),
/// sécurisant la clé API via l'en-tête sensible `x-goog-api-key` (jamais exposée dans les URLs).
#[derive(Clone)]
pub struct GeminiClient {
    transport: Arc<dyn GeminiTransport>,
    api_key: String,
    base_url: String,
    model: String,
    max_tokens_per_gloss_batch: usize,
}

impl fmt::Debug for GeminiClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GeminiClient")
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field(
                "max_tokens_per_gloss_batch",
                &self.max_tokens_per_gloss_batch,
            )
            .field("api_key", &"[REDACTED]")
            .finish()
    }
}

impl GeminiClient {
    /// Initialise le client en résolvant automatiquement `GEMINI_API_KEY` depuis l'environnement ou `.env.local`.
    pub fn from_env_or_dir(search_dir: Option<&Path>) -> Result<Self> {
        let key = resolve_gemini_api_key(search_dir).ok_or(MagisterError::MissingApiKey)?;
        Self::with_api_key(key)
    }

    /// Initialise le client avec une clé API fournie explicitement et le transport HTTP `reqwest` par défaut.
    pub fn with_api_key(api_key: impl Into<String>) -> Result<Self> {
        let transport = Arc::new(ReqwestTransport::new()?);
        Self::with_transport(api_key, transport)
    }

    /// Initialise le client avec un transport personnalisé (utile pour les tests hors-ligne).
    pub fn with_transport(
        api_key: impl Into<String>,
        transport: Arc<dyn GeminiTransport>,
    ) -> Result<Self> {
        let key = api_key.into();
        if key.trim().is_empty() {
            return Err(MagisterError::MissingApiKey);
        }

        Ok(Self {
            transport,
            api_key: key.trim().to_string(),
            base_url: DEFAULT_GEMINI_BASE_URL.to_string(),
            model: DEFAULT_GEMINI_MODEL.to_string(),
            max_tokens_per_gloss_batch: DEFAULT_MAX_TOKENS_PER_GLOSS_BATCH,
        })
    }

    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    pub fn with_model(mut self, model: impl Into<String>) -> Self {
        self.model = model.into();
        self
    }

    pub fn with_max_tokens_per_gloss_batch(mut self, max_tokens: usize) -> Self {
        self.max_tokens_per_gloss_batch = max_tokens.max(5);
        self
    }

    async fn call_structured(&self, full_prompt: &str, schema: Value) -> Result<String> {
        self.call_structured_parts(vec![json!({ "text": full_prompt })], schema)
            .await
    }

    async fn call_structured_parts(&self, parts: Vec<Value>, schema: Value) -> Result<String> {
        let endpoint = format!(
            "{}/models/{}:generateContent",
            self.base_url.trim_end_matches('/'),
            self.model
        );

        let payload = json!({
            "contents": [
                {
                    "parts": parts
                }
            ],
            "generationConfig": {
                "responseMimeType": "application/json",
                "responseSchema": schema
            }
        });

        let (status, raw_body) = self
            .transport
            .send_generate(TransportRequest {
                endpoint,
                api_key: self.api_key.clone(),
                payload,
            })
            .await?;

        if !(200..300).contains(&status) {
            return Err(MagisterError::GeminiApi {
                status,
                message: raw_body,
            });
        }

        let parsed: GeminiGenerateResponse = serde_json::from_str(&raw_body)?;
        let text = parsed
            .candidates
            .into_iter()
            .next()
            .and_then(|c| c.content)
            .and_then(|cnt| cnt.parts.into_iter().next())
            .and_then(|p| p.text)
            .filter(|t| !t.trim().is_empty())
            .ok_or_else(|| {
                MagisterError::EmptyAiResponse("Nullus candidatus JSON redditus est.".to_string())
            })?;

        Ok(text)
    }

    /// Extrait un texte unique à partir d'une ou plusieurs photographies (y compris d'éditions anciennes)
    /// puis génère automatiquement ses gloses interlinéaires par lots résilients :
    /// 1. **Étape Vision OCR philologique** : fusionne toutes les pages dans l'ordre, résout les ligatures anciennes
    ///    et césures de fin de ligne/page, et applique les consignes éventuelles de l'utilisateur.
    /// 2. **Étape Gloses interlinéaires** : enrichit mot-à-mot les paragraphes extraits dans la langue cible.
    pub async fn import_text_from_images(&self, req: &OcrImportRequest) -> Result<TextDocument> {
        if req.images.is_empty() {
            return Err(MagisterError::Validation(
                "Nulla imago selecta est.".to_string(),
            ));
        }

        let src_name = human_language_name(&req.source_language);
        let mut parts: Vec<Value> = Vec::with_capacity(req.images.len() + 1);

        for img in &req.images {
            let b64 = base64::engine::general_purpose::STANDARD.encode(&img.data);
            parts.push(json!({
                "inlineData": {
                    "mimeType": img.mime_type,
                    "data": b64
                }
            }));
        }

        let mut instruction = format!(
            "You are an expert philologist and paleographer specializing in classical and modern editions, including old printed books.\n\
             Carefully transcribe the text written in '{src_name}' across ALL {} provided image(s), in their exact sequence, into ONE unified work.\n\
             Rules for antiquarian and printed book photographs:\n\
             - Rejoin words split by end-of-line or end-of-page hyphens seamlessly.\n\
             - Accurately preserve diacritics (especially Ancient Greek polytonic breathings, accents, and iota subscripts).\n\
             - Normalize archaic typographic ligatures (e.g., long 'ſ' -> 's', Renaissance Greek ligatures -> standard Unicode letters).\n\
             - Ignore running page headers, page numbers, marginal line numbers, and bottom critical apparatus/footnotes UNLESS the user's custom instructions ask otherwise.\n\
             - Return clean ordered paragraphs in the JSON schema requested.",
            req.images.len()
        );

        if let Some(custom) = req
            .custom_instructions
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            instruction.push_str("\n\nAdditional user instructions (MUST be respected):\n");
            instruction.push_str(custom);
        }

        parts.push(json!({ "text": instruction }));

        let raw_ocr_json = self
            .call_structured_parts(parts, ocr_transcription_schema())
            .await?;
        let ocr_data: RawOcrTranscription = serde_json::from_str(&raw_ocr_json)?;

        let joined_paragraphs = ocr_data
            .paragraphs
            .into_iter()
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join("\n\n");

        if joined_paragraphs.is_empty() {
            return Err(MagisterError::EmptyAiResponse(
                "Nullus textus ex imaginibus extrahi potuit.".to_string(),
            ));
        }

        let title = ocr_data
            .title
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Textus ex Imaginibus".to_string());
        let author = ocr_data
            .author
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "Incertus Auctor".to_string());

        let base_doc = create_document_from_raw(
            title,
            author,
            &req.source_language,
            &req.target_language,
            &joined_paragraphs,
        )?;

        self.generate_glosses_for_document(&base_doc, Some(&req.target_language))
            .await
    }

    /// Génère un nouveau texte complet (avec ou sans gloses interlinéaires) à partir d'une consigne libre.
    pub async fn generate_text(&self, req: &GenerateTextRequest) -> Result<TextDocument> {
        if req.prompt.trim().is_empty() {
            return Err(MagisterError::Validation(
                "Argumentum textus desiderati deest (consigne vide).".to_string(),
            ));
        }

        let src_name = human_language_name(&req.source_language);
        let tgt_name = human_language_name(&req.target_language);

        let system_instruction = format!(
            "You are a classical and modern language teacher. Your task is to generate a text in '{src_name}' based on the user's description.\n\
             If Generate Interlinear is YES, you MUST translate every single word word-by-word (or close idiom-by-idiom) into '{tgt_name}' and place it in the 't' field of each token.\n\
             If Generate Interlinear is NO, omit 't' or set it to null.\n\
             Keep punctuation marks (commas, periods, semicolons, Greek question marks) attached to their preceding words in 'w' to simplify alignment.\n\
             The response must be valid JSON matching the exact schema requested."
        );

        let user_prompt = format!(
            "Argumentum textus: \"{}\"\nSource Language (Original): {}\nTarget Language (Gloss/Translation): {}\nGenerate Interlinear: {}",
            req.prompt.trim(),
            src_name,
            tgt_name,
            if req.with_interlinear { "YES" } else { "NO" }
        );

        let full_prompt = format!("{system_instruction}\n\n{user_prompt}");
        let raw_json = self
            .call_structured(&full_prompt, text_generation_schema())
            .await?;

        let generated: RawGeneratedText = serde_json::from_str(&raw_json)?;
        if generated.content.is_empty() {
            return Err(MagisterError::EmptyAiResponse(
                "Le texte généré ne contient aucun paragraphe.".to_string(),
            ));
        }

        let mut doc = TextDocument {
            id: Uuid::new_v4().to_string(),
            title: generated
                .title
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "Generatus Textus".to_string()),
            author: generated
                .author
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "Gemini Rhetor".to_string()),
            source_language: req.source_language.clone(),
            target_language: req.target_language.clone(),
            has_interlinear: generated.has_interlinear.unwrap_or(req.with_interlinear),
            word_count: 0,
            folder_id: None,
            folder: None,
            sort_order: None,
            content: generated.content,
        };

        if !req.with_interlinear {
            for para in &mut doc.content {
                for tok in &mut para.tokens {
                    tok.t = None;
                }
            }
            doc.has_interlinear = false;
        }

        doc.normalize(None);
        Ok(doc)
    }

    /// Génère une suite logique (*Generare sequentia*, 1 à 2 paragraphes) dans le même style et la même langue,
    /// et retourne une copie enrichie du `TextDocument` conservant son `id`, son `title` et son `author`.
    pub async fn continue_text(&self, existing: &TextDocument) -> Result<TextDocument> {
        let raw_text = reconstruct_raw_text(&existing.content);
        if raw_text.trim().is_empty() {
            return Err(MagisterError::Validation(
                "Impossible de continuer un texte vide.".to_string(),
            ));
        }

        let continuation_req = GenerateTextRequest {
            prompt: format!(
                "Please write a logical continuation (one or two paragraphs) of the following text in the exact same style and language:\n\n{raw_text}"
            ),
            source_language: existing.source_language.clone(),
            target_language: existing.target_language.clone(),
            with_interlinear: existing.has_interlinear,
        };

        let generated_continuation = self.generate_text(&continuation_req).await?;

        let mut updated = existing.clone();
        updated.content.extend(generated_continuation.content);
        updated.normalize(Some(&existing.id));
        Ok(updated)
    }

    /// Génère les gloses interlinéaires pour une tranche unique de tokens.
    pub async fn generate_glosses_for_slice(
        &self,
        tokens: &[Token],
        source_language: &str,
        target_language: &str,
    ) -> Result<Vec<Token>> {
        if tokens.is_empty() {
            return Ok(Vec::new());
        }

        let src_name = human_language_name(source_language);
        let tgt_name = human_language_name(target_language);
        let words_json = serde_json::to_string(&tokens.iter().map(|t| &t.w).collect::<Vec<_>>())?;

        let prompt = format!(
            "You are a helper that creates word-by-word interlinear translations.\n\
             For the given sequence of words in '{src_name}', return an array of JSON objects with keys 'w' (the original word, including punctuation) and 't' (the interlinear translation/note in '{tgt_name}').\n\
             Keep the array size and order EXACTLY the same as the input words. If a token is pure punctuation, set 't' to an empty string.\n\n\
             Translate these tokens word-by-word from {src_name} to {tgt_name}:\n{words_json}"
        );

        let raw_json = self
            .call_structured(&prompt, gloss_generation_schema())
            .await?;
        let generated_pairs: Vec<GlossPair> = serde_json::from_str(&raw_json)?;

        Ok(align_glosses_to_tokens(tokens, &generated_pairs))
    }

    /// Enrichit un `TextDocument` complet avec des gloses interlinéaires (*Addere Interlinearia*)
    /// en découpant automatiquement les longs textes par lots de paragraphes (`max_tokens_per_gloss_batch`)
    /// pour éviter toute troncature ou dérive d'alignement.
    pub async fn generate_glosses_for_document(
        &self,
        existing: &TextDocument,
        target_language_override: Option<&str>,
    ) -> Result<TextDocument> {
        let total_tokens: usize = existing.content.iter().map(|p| p.tokens.len()).sum();
        if total_tokens == 0 {
            return Err(MagisterError::Validation("Textus vacuus est.".to_string()));
        }

        let target_lang = target_language_override
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&existing.target_language);

        let batch_limit = self.max_tokens_per_gloss_batch;
        let mut updated_paragraphs = Vec::with_capacity(existing.content.len());

        // Regrouper les paragraphes consécutifs jusqu'à `batch_limit` tokens
        let mut pending_para_indices: Vec<usize> = Vec::new();
        let mut pending_count = 0_usize;

        for (idx, para) in existing.content.iter().enumerate() {
            // Si un seul paragraphe dépasse `batch_limit`, vider d'abord le lot courant puis traiter ce gros paragraphe par tranches
            if para.tokens.len() > batch_limit {
                if !pending_para_indices.is_empty() {
                    let glossed = self
                        .gloss_paragraph_group(&existing.content, &pending_para_indices, &existing.source_language, target_lang)
                        .await?;
                    updated_paragraphs.extend(glossed);
                    pending_para_indices.clear();
                    pending_count = 0;
                }

                let mut big_para_tokens = Vec::with_capacity(para.tokens.len());
                for chunk in para.tokens.chunks(batch_limit) {
                    let glossed_chunk = self
                        .generate_glosses_for_slice(chunk, &existing.source_language, target_lang)
                        .await?;
                    big_para_tokens.extend(glossed_chunk);
                }
                updated_paragraphs.push(Paragraph {
                    kind: para.kind.clone(),
                    tokens: big_para_tokens,
                });
                continue;
            }

            if pending_count + para.tokens.len() > batch_limit && !pending_para_indices.is_empty() {
                let glossed = self
                    .gloss_paragraph_group(&existing.content, &pending_para_indices, &existing.source_language, target_lang)
                    .await?;
                updated_paragraphs.extend(glossed);
                pending_para_indices.clear();
                pending_count = 0;
            }

            pending_para_indices.push(idx);
            pending_count += para.tokens.len();
        }

        if !pending_para_indices.is_empty() {
            let glossed = self
                .gloss_paragraph_group(&existing.content, &pending_para_indices, &existing.source_language, target_lang)
                .await?;
            updated_paragraphs.extend(glossed);
        }

        let mut updated_doc = existing.clone();
        updated_doc.target_language = target_lang.to_string();
        updated_doc.has_interlinear = true;
        updated_doc.content = updated_paragraphs;
        updated_doc.normalize(Some(&existing.id));
        Ok(updated_doc)
    }

    async fn gloss_paragraph_group(
        &self,
        all_paragraphs: &[Paragraph],
        indices: &[usize],
        source_lang: &str,
        target_lang: &str,
    ) -> Result<Vec<Paragraph>> {
        let mut flat_tokens = Vec::new();
        for &idx in indices {
            flat_tokens.extend(all_paragraphs[idx].tokens.iter().cloned());
        }

        let glossed_flat = self
            .generate_glosses_for_slice(&flat_tokens, source_lang, target_lang)
            .await?;

        let mut cursor = 0_usize;
        let mut rebuilt = Vec::with_capacity(indices.len());
        for &idx in indices {
            let orig_para = &all_paragraphs[idx];
            let len = orig_para.tokens.len();
            let slice = glossed_flat[cursor..cursor + len].to_vec();
            cursor += len;
            rebuilt.push(Paragraph {
                kind: orig_para.kind.clone(),
                tokens: slice,
            });
        }
        Ok(rebuilt)
    }
}
