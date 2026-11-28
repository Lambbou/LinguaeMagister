use std::fmt;
use std::path::PathBuf;

use magister_core::languages::{source_languages, target_languages, LanguageInfo};

/// Les 5 espaces de travail de Linguae Magister.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveTab {
    Home,
    #[default]
    Reader,
    Planner,
    Declensions,
    Conjugations,
}

/// Option de langue affichée dans les listes déroulantes (`pick_list`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageChoice {
    pub code: &'static str,
    pub label: &'static str,
}

impl LanguageChoice {
    pub fn from_info(info: &'static LanguageInfo) -> Self {
        Self {
            code: info.code,
            label: info.name_latin,
        }
    }

    pub fn sources() -> Vec<Self> {
        source_languages().map(Self::from_info).collect()
    }

    pub fn targets() -> Vec<Self> {
        target_languages().map(Self::from_info).collect()
    }

    pub fn find_or_default(list: &[Self], code: &str) -> Self {
        list.iter()
            .copied()
            .find(|c| c.code.eq_ignore_ascii_case(code))
            .or_else(|| list.first().copied())
            .unwrap_or(Self {
                code: "lat",
                label: "Lingua Latina",
            })
    }
}

impl fmt::Display for LanguageChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.label, self.code)
    }
}

/// Sous-mode de la modale *Importare Textum*.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImportMode {
    #[default]
    RawText,
    JsonFile,
}

/// Fenêtre modale active superposée à l'espace de travail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    Import {
        mode: ImportMode,
        title: String,
        author: String,
        source_lang: LanguageChoice,
        target_lang: LanguageChoice,
        selected_json_path: Option<PathBuf>,
        error: Option<String>,
    },
    Generate {
        source_lang: LanguageChoice,
        target_lang: LanguageChoice,
        with_interlinear: bool,
        api_key_override: String,
        error: Option<String>,
    },
    EditMeta {
        text_id: String,
        title: String,
        author: String,
    },
    Merge {
        selected_ids: Vec<String>,
        use_first_meta: bool,
        custom_title: String,
        custom_author: String,
        error: Option<String>,
    },
    ConfirmDelete {
        text_id: String,
        title: String,
    },
}
