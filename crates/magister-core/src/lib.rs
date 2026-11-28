//! `magister-core` — Noyau métier de **Linguae Magister**.
//!
//! Ce crate regroupe toute la logique indépendante de l'interface graphique :
//! - Modèles de données (`TextDocument`, `Paragraph`, `Token`, `Language`, `Exercise`, `WeeklyPlannerState`)
//! - Persistance hybride SQLite (`rusqlite`) + fallback fichiers JSON (`data/`)
//! - Client API Gemini avec schémas JSON structurés (génération, continuation, gloses interlinéaires)
//! - Système de répétition espacée de Leitner (5 boîtes, tirage pondéré de sessions de 10 questions)
//! - Segmentation de textes bruts et fusion de textes

/// Code ISO 639-3 des langues supportées par Linguae Magister.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LanguageCode {
    /// Lingua Latina (`lat`)
    Latin,
    /// Lingua Graeca Antiqua (`grc`)
    AncientGreek,
    /// Lingua Germanica (`deu`)
    German,
    /// Lingua Italica (`ita`)
    Italian,
    /// Lingua Graeca Moderna (`ell`)
    ModernGreek,
    /// Lingua Gallica (`fra`)
    French,
    /// Lingua Angelica (`eng`)
    English,
}

impl LanguageCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Latin => "lat",
            Self::AncientGreek => "grc",
            Self::German => "deu",
            Self::Italian => "ita",
            Self::ModernGreek => "ell",
            Self::French => "fra",
            Self::English => "eng",
        }
    }

    pub fn name_latin(self) -> &'static str {
        match self {
            Self::Latin => "Lingua Latina",
            Self::AncientGreek => "Lingua Graeca Antiqua",
            Self::German => "Lingua Germanica",
            Self::Italian => "Lingua Italica",
            Self::ModernGreek => "Lingua Graeca Moderna",
            Self::French => "Lingua Gallica",
            Self::English => "Lingua Angelica",
        }
    }
}

/// Un mot original (`w`) associé à sa glose interlinéaire optionnelle (`t`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub w: String,
    pub t: Option<String>,
}

/// Un paragraphe composé d'une séquence ordonnée de tokens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paragraph {
    pub kind: String,
    pub tokens: Vec<Token>,
}

/// Calcule la nouvelle boîte Leitner (1..=5) après une réponse.
pub fn next_leitner_box(current_box: u8, is_correct: bool) -> u8 {
    if is_correct {
        (current_box.max(1) + 1).min(5)
    } else {
        1
    }
}

/// Poids de sélection probabiliste associé à une boîte Leitner (Boîte 1 -> poids 5, Boîte 5 -> poids 1).
pub fn leitner_weight(box_num: u8) -> u32 {
    u32::from(6_u8.saturating_sub(box_num.clamp(1, 5)).max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leitner_progression_rules() {
        assert_eq!(next_leitner_box(1, true), 2);
        assert_eq!(next_leitner_box(4, true), 5);
        assert_eq!(next_leitner_box(5, true), 5);
        assert_eq!(next_leitner_box(5, false), 1);
        assert_eq!(next_leitner_box(3, false), 1);
    }

    #[test]
    fn leitner_weights_match_spec() {
        assert_eq!(leitner_weight(1), 5);
        assert_eq!(leitner_weight(3), 3);
        assert_eq!(leitner_weight(5), 1);
    }
}
