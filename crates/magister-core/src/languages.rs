use serde::{Deserialize, Serialize};

/// Métadonnées complètes d'une langue gérée par Linguae Magister.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageInfo {
    pub code: &'static str,
    pub name_latin: &'static str,
    pub name_french: &'static str,
    pub name_native: &'static str,
    pub flag_emoji: &'static str,
    pub has_declensions: bool,
    pub has_conjugations: bool,
    pub is_source_language: bool,
    pub is_target_language: bool,
}

/// Catalogue des 7 langues supportées (classiques et modernes).
pub const LANGUAGES: &[LanguageInfo] = &[
    LanguageInfo {
        code: "lat",
        name_latin: "Lingua Latina",
        name_french: "Latin",
        name_native: "Lingua Latina",
        flag_emoji: "🏛️",
        has_declensions: true,
        has_conjugations: true,
        is_source_language: true,
        is_target_language: true,
    },
    LanguageInfo {
        code: "grc",
        name_latin: "Lingua Graeca Antiqua",
        name_french: "Grec ancien",
        name_native: "Ἑλληνικὴ γλῶσσα",
        flag_emoji: "📜",
        has_declensions: true,
        has_conjugations: true,
        is_source_language: true,
        is_target_language: true,
    },
    LanguageInfo {
        code: "deu",
        name_latin: "Lingua Germanica",
        name_french: "Allemand",
        name_native: "Deutsch",
        flag_emoji: "🇩🇪",
        has_declensions: true,
        has_conjugations: true,
        is_source_language: true,
        is_target_language: true,
    },
    LanguageInfo {
        code: "ita",
        name_latin: "Lingua Italica",
        name_french: "Italien",
        name_native: "Italiano",
        flag_emoji: "🇮🇹",
        has_declensions: false,
        has_conjugations: true,
        is_source_language: true,
        is_target_language: true,
    },
    LanguageInfo {
        code: "ell",
        name_latin: "Lingua Graeca Moderna",
        name_french: "Grec moderne",
        name_native: "Ελληνικά",
        flag_emoji: "🇬🇷",
        has_declensions: true,
        has_conjugations: true,
        is_source_language: true,
        is_target_language: true,
    },
    LanguageInfo {
        code: "fra",
        name_latin: "Lingua Gallica",
        name_french: "Français",
        name_native: "Français",
        flag_emoji: "🇫🇷",
        has_declensions: false,
        has_conjugations: false,
        is_source_language: false,
        is_target_language: true,
    },
    LanguageInfo {
        code: "eng",
        name_latin: "Lingua Angelica",
        name_french: "Anglais",
        name_native: "English",
        flag_emoji: "🇬🇧",
        has_declensions: false,
        has_conjugations: false,
        is_source_language: false,
        is_target_language: true,
    },
];

/// Recherche une langue par code ISO (`lat`, `grc`, `la`, `fr`...) ou par nom (latin, français, anglais, natif).
pub fn get_language(query: &str) -> Option<&'static LanguageInfo> {
    let normalized = query.trim().to_lowercase();
    if normalized.is_empty() {
        return None;
    }

    if let Some(found) = LANGUAGES.iter().find(|l| {
        l.code.eq_ignore_ascii_case(&normalized)
            || l.name_french.to_lowercase() == normalized
            || l.name_latin.to_lowercase() == normalized
            || l.name_native.to_lowercase() == normalized
    }) {
        return Some(found);
    }

    let canonical_code = match normalized.as_str() {
        "la" | "latin" => "lat",
        "gr" | "greek" | "ancient greek" | "grec" => "grc",
        "de" | "german" => "deu",
        "it" | "italian" => "ita",
        "el" | "modern greek" => "ell",
        "fr" | "french" | "francais" => "fra",
        "en" | "english" => "eng",
        _ => return None,
    };

    LANGUAGES.iter().find(|l| l.code == canonical_code)
}

/// Normalise une chaîne de langue vers son code ISO 639-3 canonique si reconnu, sinon conserve la valeur.
pub fn normalize_language_code(query: &str) -> String {
    get_language(query)
        .map(|l| l.code.to_string())
        .unwrap_or_else(|| query.trim().to_string())
}

/// Retourne l'étiquette d'affichage humaniste (drapeau + nom latin), ex. `"🏛️ Lingua Latina"`.
pub fn get_language_label(query: &str) -> String {
    if let Some(lang) = get_language(query) {
        format!("{} {}", lang.flag_emoji, lang.name_latin)
    } else if query.trim().is_empty() {
        "Incerta Lingua".to_string()
    } else {
        query.trim().to_string()
    }
}

pub fn source_languages() -> impl Iterator<Item = &'static LanguageInfo> {
    LANGUAGES.iter().filter(|l| l.is_source_language)
}

pub fn target_languages() -> impl Iterator<Item = &'static LanguageInfo> {
    LANGUAGES.iter().filter(|l| l.is_target_language)
}

pub fn declension_languages() -> impl Iterator<Item = &'static LanguageInfo> {
    LANGUAGES.iter().filter(|l| l.has_declensions)
}

pub fn conjugation_languages() -> impl Iterator<Item = &'static LanguageInfo> {
    LANGUAGES.iter().filter(|l| l.has_conjugations)
}
