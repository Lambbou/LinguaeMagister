use uuid::Uuid;

use crate::error::{MagisterError, Result};
use crate::models::{Paragraph, TextDocument, Token};

/// Segmente un texte brut en paragraphes (séparés par une ligne vide) puis en tokens de mots.
pub fn parse_raw_text_to_paragraphs(raw_text: &str) -> Vec<Paragraph> {
    let normalized = raw_text.replace("\r\n", "\n");
    let mut paragraphs = Vec::new();
    let mut current_lines: Vec<&str> = Vec::new();

    for line in normalized.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !current_lines.is_empty() {
                let joined = current_lines.join(" ");
                let tokens = joined
                    .split_whitespace()
                    .map(Token::plain)
                    .collect::<Vec<_>>();
                if !tokens.is_empty() {
                    paragraphs.push(Paragraph::new(tokens));
                }
                current_lines.clear();
            }
        } else {
            current_lines.push(trimmed);
        }
    }

    if !current_lines.is_empty() {
        let joined = current_lines.join(" ");
        let tokens = joined
            .split_whitespace()
            .map(Token::plain)
            .collect::<Vec<_>>();
        if !tokens.is_empty() {
            paragraphs.push(Paragraph::new(tokens));
        }
    }

    paragraphs
}

/// Construit un nouveau `TextDocument` prêt à sauvegarder à partir d'un texte brut.
pub fn create_document_from_raw(
    title: impl Into<String>,
    author: impl Into<String>,
    source_language: impl Into<String>,
    target_language: impl Into<String>,
    raw_text: &str,
) -> Result<TextDocument> {
    let content = parse_raw_text_to_paragraphs(raw_text);
    if content.is_empty() {
        return Err(MagisterError::Validation(
            "Textus vacuus est (aucun mot détecté).".to_string(),
        ));
    }

    let mut doc = TextDocument {
        id: Uuid::new_v4().to_string(),
        title: title.into(),
        author: author.into(),
        source_language: source_language.into(),
        target_language: target_language.into(),
        has_interlinear: false,
        word_count: 0,
        folder_id: None,
        folder: None,
        sort_order: None,
        content,
    };
    doc.normalize(None);
    Ok(doc)
}

/// Indique si un token est composé exclusivement de signes de ponctuation (latins, grecs ou typographiques),
/// auquel cas aucune glose interlinéaire ne doit être affichée dessous.
pub fn is_pure_punctuation(word: &str) -> bool {
    let trimmed = word.trim();
    !trimmed.is_empty()
        && trimmed.chars().all(|c| {
            c.is_ascii_punctuation()
                || matches!(
                    c,
                    '·' | '·' | '’' | '‘' | '“' | '”' | '«' | '»' | '—' | '–' | '…' | ';' | ';'
                )
        })
}

/// Reconstruit le texte brut (paragraphes séparés par `\n\n`) à partir d'un `TextDocument`,
/// utile notamment pour demander une suite cohérente (*Generare sequentia*) au modèle IA.
pub fn reconstruct_raw_text(paragraphs: &[Paragraph]) -> String {
    paragraphs
        .iter()
        .map(|p| {
            p.tokens
                .iter()
                .map(|t| t.w.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Fusionne deux ou plusieurs textes dans l'ordre fourni en un nouveau `TextDocument`.
pub fn merge_documents(
    documents: &[TextDocument],
    custom_title: Option<&str>,
    custom_author: Option<&str>,
) -> Result<TextDocument> {
    if documents.len() < 2 {
        return Err(MagisterError::Validation(
            "Duos vel plures textus eligendi sunt ad fusionem.".to_string(),
        ));
    }

    let first = &documents[0];
    let mut merged_paragraphs = Vec::new();
    let mut has_interlinear = false;

    for doc in documents {
        merged_paragraphs.extend(doc.content.iter().cloned());
        if doc.has_interlinear {
            has_interlinear = true;
        }
    }

    let title = custom_title
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&first.title)
        .to_string();

    let author = custom_author
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&first.author)
        .to_string();

    let mut merged = TextDocument {
        id: Uuid::new_v4().to_string(),
        title,
        author,
        source_language: first.source_language.clone(),
        target_language: first.target_language.clone(),
        has_interlinear,
        word_count: 0,
        folder_id: None,
        folder: None,
        sort_order: None,
        content: merged_paragraphs,
    };
    merged.normalize(None);
    Ok(merged)
}

/// Calcule le nouvel index d'insertion lors du déplacement d'un élément déjà présent dans une liste.
/// Retourne `None` si le dépôt ne change pas l'ordre (`target_slot == old_index` ou `old_index + 1`).
pub fn adjusted_insert_index(old_index: usize, target_slot: usize, len: usize) -> Option<usize> {
    if len == 0 || target_slot == old_index || target_slot == old_index + 1 {
        return None;
    }
    let adjusted = if old_index < target_slot {
        target_slot.saturating_sub(1)
    } else {
        target_slot
    };
    Some(adjusted.min(len.saturating_sub(1)))
}
