use std::fs;
use std::path::{Path, PathBuf};

use crate::error::Result;
use crate::leitner::LeitnerState;
use crate::models::{TextDocument, TextSummary, WeeklyPlannerState};
use crate::storage::StorageBackend;

/// Moteur de persistance léger sur système de fichiers JSON (`data/texts/*.json`, `planner.json`, `leitner.json`),
/// utilisé en mode fallback automatique ou pour l'export/partage direct de fichiers.
#[derive(Debug, Clone)]
pub struct JsonFileStorage {
    data_dir: PathBuf,
}

impl JsonFileStorage {
    pub fn new(data_dir: impl AsRef<Path>) -> Result<Self> {
        let data_dir = data_dir.as_ref().to_path_buf();
        fs::create_dir_all(data_dir.join("texts"))?;
        Ok(Self { data_dir })
    }

    fn texts_dir(&self) -> PathBuf {
        self.data_dir.join("texts")
    }

    fn text_path(&self, id: &str) -> PathBuf {
        let safe_name: String = id
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || matches!(c, '-' | '_' | '.') {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        self.texts_dir().join(format!("{safe_name}.json"))
    }

    fn planner_path(&self) -> PathBuf {
        self.data_dir.join("planner.json")
    }

    fn leitner_path(&self) -> PathBuf {
        self.data_dir.join("leitner.json")
    }

    fn seeded_items_path(&self) -> PathBuf {
        self.data_dir.join("seeded_items.json")
    }

    fn read_seeded_set(&self) -> Result<std::collections::BTreeSet<String>> {
        let path = self.seeded_items_path();
        if !path.exists() {
            return Ok(std::collections::BTreeSet::new());
        }
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }
}

impl StorageBackend for JsonFileStorage {
    fn list_texts(&self) -> Result<Vec<TextSummary>> {
        let texts_dir = self.texts_dir();
        if !texts_dir.exists() {
            return Ok(Vec::new());
        }

        let mut summaries = Vec::new();
        let mut entries: Vec<_> = fs::read_dir(&texts_dir)?
            .filter_map(std::result::Result::ok)
            .collect();
        entries.sort_by_key(|e| e.file_name());

        for entry in entries {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let raw = match fs::read_to_string(&path) {
                Ok(r) => r,
                Err(_) => continue,
            };
            if let Ok(mut doc) = serde_json::from_str::<TextDocument>(&raw) {
                let fallback_id = path.file_stem().and_then(|s| s.to_str());
                doc.normalize(fallback_id);
                summaries.push(doc.summary());
            }
        }

        Ok(summaries)
    }

    fn get_text(&self, id: &str) -> Result<Option<TextDocument>> {
        let direct_path = self.text_path(id);
        if direct_path.exists() {
            let raw = fs::read_to_string(&direct_path)?;
            let mut doc: TextDocument = serde_json::from_str(&raw)?;
            doc.normalize(Some(id));
            return Ok(Some(doc));
        }

        // Recherche par champ `id` interne si le nom du fichier diffère de l'ID
        let texts_dir = self.texts_dir();
        if texts_dir.exists() {
            for entry in fs::read_dir(texts_dir)?.flatten() {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                if let Ok(raw) = fs::read_to_string(&path) {
                    if let Ok(mut doc) = serde_json::from_str::<TextDocument>(&raw) {
                        let stem = path.file_stem().and_then(|s| s.to_str());
                        doc.normalize(stem);
                        if doc.id == id {
                            return Ok(Some(doc));
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    fn save_text(&self, doc: &TextDocument) -> Result<()> {
        fs::create_dir_all(self.texts_dir())?;
        let mut normalized = doc.clone();
        normalized.normalize(None);
        let path = self.text_path(&normalized.id);
        let pretty = serde_json::to_string_pretty(&normalized)?;
        fs::write(path, pretty)?;
        Ok(())
    }

    fn delete_text(&self, id: &str) -> Result<bool> {
        let direct_path = self.text_path(id);
        if direct_path.exists() {
            fs::remove_file(direct_path)?;
            return Ok(true);
        }
        Ok(false)
    }

    fn get_planner(&self) -> Result<WeeklyPlannerState> {
        let path = self.planner_path();
        if !path.exists() {
            return Ok(WeeklyPlannerState::default());
        }
        let raw = fs::read_to_string(path)?;
        Ok(serde_json::from_str(&raw)?)
    }

    fn save_planner(&self, state: &WeeklyPlannerState) -> Result<()> {
        fs::create_dir_all(&self.data_dir)?;
        let pretty = serde_json::to_string_pretty(state)?;
        fs::write(self.planner_path(), pretty)?;
        Ok(())
    }

    fn get_leitner_state(&self) -> Result<LeitnerState> {
        let path = self.leitner_path();
        if !path.exists() {
            return Ok(LeitnerState::new());
        }
        let raw = fs::read_to_string(path)?;
        let mut map: LeitnerState = serde_json::from_str(&raw)?;
        for val in map.values_mut() {
            *val = (*val).clamp(1, 5);
        }
        Ok(map)
    }

    fn set_leitner_box(&self, exercise_id: &str, box_num: u8) -> Result<()> {
        let mut state = self.get_leitner_state()?;
        state.insert(exercise_id.to_string(), box_num.clamp(1, 5));
        self.save_leitner_state(&state)
    }

    fn save_leitner_state(&self, state: &LeitnerState) -> Result<()> {
        fs::create_dir_all(&self.data_dir)?;
        let pretty = serde_json::to_string_pretty(state)?;
        fs::write(self.leitner_path(), pretty)?;
        Ok(())
    }

    fn has_seeded_item(&self, item_id: &str) -> Result<bool> {
        Ok(self.read_seeded_set()?.contains(item_id))
    }

    fn mark_seeded_item(&self, item_id: &str) -> Result<()> {
        fs::create_dir_all(&self.data_dir)?;
        let mut set = self.read_seeded_set()?;
        set.insert(item_id.to_string());
        let pretty = serde_json::to_string_pretty(&set)?;
        fs::write(self.seeded_items_path(), pretty)?;
        Ok(())
    }
}
