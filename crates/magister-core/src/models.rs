use std::collections::{HashMap, HashSet};

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

fn default_paragraph_type() -> String {
    "paragraph".to_string()
}

fn default_source_language() -> String {
    "grc".to_string()
}

fn default_target_language() -> String {
    "lat".to_string()
}

fn default_author() -> String {
    "Incertus".to_string()
}

fn default_title() -> String {
    "Innominatus Textus".to_string()
}

/// Un token individuel : forme originale (`w`) et glose interlinéaire optionnelle (`t`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Token {
    pub w: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub t: Option<String>,
}

impl Token {
    pub fn plain(word: impl Into<String>) -> Self {
        Self {
            w: word.into(),
            t: None,
        }
    }

    pub fn glossed(word: impl Into<String>, gloss: impl Into<String>) -> Self {
        Self {
            w: word.into(),
            t: Some(gloss.into()),
        }
    }
}

/// Un paragraphe composé d'une séquence ordonnée de tokens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Paragraph {
    #[serde(rename = "type", default = "default_paragraph_type")]
    pub kind: String,
    pub tokens: Vec<Token>,
}

impl Paragraph {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            kind: default_paragraph_type(),
            tokens,
        }
    }
}

/// Désérialise `content` qu'il soit fourni sous forme de tableau JSON (`[...]`)
/// ou de chaîne JSON sérialisée (`"[...]"` comme dans SQLite).
fn deserialize_paragraphs_flexible<'de, D>(deserializer: D) -> Result<Vec<Paragraph>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum ContentRepr {
        Direct(Vec<Paragraph>),
        EncodedString(String),
    }

    match ContentRepr::deserialize(deserializer)? {
        ContentRepr::Direct(paragraphs) => Ok(paragraphs),
        ContentRepr::EncodedString(raw) => {
            if raw.trim().is_empty() {
                Ok(Vec::new())
            } else {
                serde_json::from_str(&raw).map_err(de::Error::custom)
            }
        }
    }
}

/// Dossier de classement (`Scrinium`) regroupant des textes dans l'`Index Textuum`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextFolder {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub sort_order: i64,
}

/// Identifiant polymorphe d'une entrée au plus haut niveau de la bibliothèque.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LibraryEntryId {
    Folder(String),
    Text(String),
}

/// Entrée ordonnée de plus haut niveau prête pour l'affichage arborescent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopLevelEntry<'a> {
    Folder {
        folder: &'a TextFolder,
        texts: Vec<&'a TextSummary>,
    },
    Text(&'a TextSummary),
}

/// Résumé léger d'un texte pour l'affichage dans l'`Index Textuum` (sans charger tout le corps).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextSummary {
    pub id: String,
    pub title: String,
    pub author: String,
    pub source_language: String,
    pub target_language: String,
    pub has_interlinear: bool,
    pub word_count: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<String>,
    #[serde(default)]
    pub sort_order: i64,
}

/// Document complet stocké dans la bibliothèque Linguae Magister.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TextDocument {
    #[serde(default)]
    pub id: String,
    #[serde(default = "default_title")]
    pub title: String,
    #[serde(default = "default_author")]
    pub author: String,
    #[serde(default = "default_source_language")]
    pub source_language: String,
    #[serde(default = "default_target_language")]
    pub target_language: String,
    #[serde(default)]
    pub has_interlinear: bool,
    #[serde(default)]
    pub word_count: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        alias = "folderName",
        alias = "dossier"
    )]
    pub folder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_order: Option<i64>,
    #[serde(deserialize_with = "deserialize_paragraphs_flexible")]
    pub content: Vec<Paragraph>,
}

impl TextDocument {
    /// Garantit que `id`, `title`, `author`, `word_count` et `has_interlinear` sont cohérents.
    pub fn normalize(&mut self, fallback_id: Option<&str>) {
        if self.id.trim().is_empty() {
            self.id = fallback_id
                .filter(|s| !s.trim().is_empty())
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| Uuid::new_v4().to_string());
        }
        if self.title.trim().is_empty() {
            self.title = default_title();
        }
        if self.author.trim().is_empty() {
            self.author = default_author();
        }
        if self.source_language.trim().is_empty() {
            self.source_language = default_source_language();
        }
        if self.target_language.trim().is_empty() {
            self.target_language = default_target_language();
        }

        let computed_words: usize = self.content.iter().map(|p| p.tokens.len()).sum();
        if self.word_count == 0 || self.word_count != computed_words {
            self.word_count = computed_words;
        }

        let any_gloss = self.content.iter().any(|p| {
            p.tokens
                .iter()
                .any(|tok| tok.t.as_deref().is_some_and(|g| !g.trim().is_empty()))
        });
        if any_gloss {
            self.has_interlinear = true;
        }

        self.folder_id = self
            .folder_id
            .take()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        self.folder = self
            .folder
            .take()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
    }

    /// Extrait les métadonnées légères (`TextSummary`) de ce document.
    pub fn summary(&self) -> TextSummary {
        TextSummary {
            id: self.id.clone(),
            title: self.title.clone(),
            author: self.author.clone(),
            source_language: self.source_language.clone(),
            target_language: self.target_language.clone(),
            has_interlinear: self.has_interlinear,
            word_count: self.word_count,
            folder_id: self.folder_id.clone(),
            sort_order: self.sort_order.unwrap_or(0),
        }
    }
}

/// Construit l'arborescence ordonnée de plus haut niveau à partir des dossiers et résumés de textes.
/// Les textes dont `folder_id` pointe vers un dossier inexistant sont replacés à la racine.
pub fn build_library_tree<'a>(
    folders: &'a [TextFolder],
    texts: &'a [TextSummary],
) -> Vec<TopLevelEntry<'a>> {
    let valid_folder_ids: HashSet<&str> = folders.iter().map(|f| f.id.as_str()).collect();
    let mut grouped: HashMap<&str, Vec<&'a TextSummary>> = HashMap::new();
    let mut root_texts: Vec<&'a TextSummary> = Vec::new();

    for t in texts {
        if let Some(fid) = t.folder_id.as_deref() {
            if valid_folder_ids.contains(fid) {
                grouped.entry(fid).or_default().push(t);
                continue;
            }
        }
        root_texts.push(t);
    }

    for items in grouped.values_mut() {
        items.sort_by(|a, b| (a.sort_order, a.id.as_str()).cmp(&(b.sort_order, b.id.as_str())));
    }

    let mut entries: Vec<(i64, u8, &str, TopLevelEntry<'a>)> =
        Vec::with_capacity(folders.len() + root_texts.len());

    for folder in folders {
        let mut children = grouped.remove(folder.id.as_str()).unwrap_or_default();
        children.sort_by(|a, b| (a.sort_order, a.id.as_str()).cmp(&(b.sort_order, b.id.as_str())));
        entries.push((
            folder.sort_order,
            0,
            folder.id.as_str(),
            TopLevelEntry::Folder {
                folder,
                texts: children,
            },
        ));
    }

    for t in root_texts {
        entries.push((t.sort_order, 1, t.id.as_str(), TopLevelEntry::Text(t)));
    }

    entries.sort_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2)));
    entries.into_iter().map(|(_, _, _, e)| e).collect()
}

/// Identifiant des 7 jours de la semaine dans l'`Ordo Hebdomadalis`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DayId {
    Monday,
    Tuesday,
    Wednesday,
    Thursday,
    Friday,
    Saturday,
    Sunday,
}

/// Planification d'une journée d'étude.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayPlan {
    pub day_id: DayId,
    pub day_name_french: String,
    pub day_name_latin: String,
    pub languages: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_notes: Option<String>,
    #[serde(default)]
    pub completed: bool,
}

/// État complet de l'`Ordo Hebdomadalis` (planificateur sur 7 jours).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyPlannerState {
    pub daily_always: Vec<String>,
    pub schedule: Vec<DayPlan>,
}

impl WeeklyPlannerState {
    pub fn completed_days_count(&self) -> usize {
        self.schedule.iter().filter(|d| d.completed).count()
    }

    pub fn completion_percent(&self) -> u8 {
        if self.schedule.is_empty() {
            return 0;
        }
        let ratio = (self.completed_days_count() as f64 / self.schedule.len() as f64) * 100.0;
        ratio.round() as u8
    }

    pub fn toggle_day(&mut self, target: DayId) {
        if let Some(day) = self.schedule.iter_mut().find(|d| d.day_id == target) {
            day.completed = !day.completed;
        }
    }
}

impl Default for WeeklyPlannerState {
    fn default() -> Self {
        Self {
            daily_always: vec!["lat".to_string(), "grc".to_string()],
            schedule: vec![
                DayPlan {
                    day_id: DayId::Monday,
                    day_name_french: "Lundi".to_string(),
                    day_name_latin: "Dies Lunae".to_string(),
                    languages: vec!["deu".to_string()],
                    custom_notes: Some("Grammatica et copia verborum Germanica".to_string()),
                    completed: false,
                },
                DayPlan {
                    day_id: DayId::Tuesday,
                    day_name_french: "Mardi".to_string(),
                    day_name_latin: "Dies Martis".to_string(),
                    languages: vec!["ita".to_string()],
                    custom_notes: Some("Coniugatio et lectio Italica".to_string()),
                    completed: false,
                },
                DayPlan {
                    day_id: DayId::Wednesday,
                    day_name_french: "Mercredi".to_string(),
                    day_name_latin: "Dies Mercurii".to_string(),
                    languages: vec!["ell".to_string()],
                    custom_notes: Some("Declinationes et sermo Graecus recens".to_string()),
                    completed: false,
                },
                DayPlan {
                    day_id: DayId::Thursday,
                    day_name_french: "Jeudi".to_string(),
                    day_name_latin: "Dies Iovis".to_string(),
                    languages: vec!["deu".to_string()],
                    custom_notes: Some("Exercitatio casuum Germanicorum".to_string()),
                    completed: false,
                },
                DayPlan {
                    day_id: DayId::Friday,
                    day_name_french: "Vendredi".to_string(),
                    day_name_latin: "Dies Veneris".to_string(),
                    languages: vec!["ita".to_string()],
                    custom_notes: Some("Praeteritum et coniunctivus Italicus".to_string()),
                    completed: false,
                },
                DayPlan {
                    day_id: DayId::Saturday,
                    day_name_french: "Samedi".to_string(),
                    day_name_latin: "Dies Saturni".to_string(),
                    languages: vec!["ell".to_string()],
                    custom_notes: Some("Lectio et vocabula Graeca recentia".to_string()),
                    completed: false,
                },
                DayPlan {
                    day_id: DayId::Sunday,
                    day_name_french: "Dimanche".to_string(),
                    day_name_latin: "Dies Solis".to_string(),
                    languages: vec!["revisions".to_string()],
                    custom_notes: Some("Recognitio generalis totius hebdomadis".to_string()),
                    completed: false,
                },
            ],
        }
    }
}

/// Niveau de difficulté d'un exercice grammatical.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Difficulty {
    Beginner,
    Intermediate,
    Advanced,
}

/// Type de jeu grammatical.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExerciseKind {
    Declension,
    Conjugation,
}

/// Exercice QCM de déclinaison ou de conjugaison compatible avec le système Leitner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrammarExercise {
    pub id: String,
    pub language_code: String,
    pub title: String,
    pub category: String,
    pub difficulty: Difficulty,
    pub sentence: String,
    pub sentence_translation: String,
    pub target_lemma: String,
    pub grammatical_target: String,
    pub options: Vec<String>,
    pub correct_index: usize,
    pub explanation: String,
}

impl GrammarExercise {
    /// Découpe la phrase à trous autour du marqueur `"____"`.
    pub fn sentence_parts(&self) -> (&str, &str) {
        self.sentence.split_once("____").unwrap_or((&self.sentence, ""))
    }

    /// Retourne la bonne réponse textuelle.
    pub fn correct_option(&self) -> Option<&str> {
        self.options.get(self.correct_index).map(String::as_str)
    }
}
