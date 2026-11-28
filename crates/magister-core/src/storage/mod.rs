pub mod json_fs;
pub mod sqlite;

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::error::{MagisterError, Result};
use crate::leitner::LeitnerState;
use crate::models::{TextDocument, TextSummary, WeeklyPlannerState};
use crate::storage::json_fs::JsonFileStorage;
use crate::storage::sqlite::SqliteStorage;

/// Contrat unifié de persistance pour Linguae Magister.
pub trait StorageBackend: Send + Sync {
    fn list_texts(&self) -> Result<Vec<TextSummary>>;
    fn get_text(&self, id: &str) -> Result<Option<TextDocument>>;
    fn save_text(&self, doc: &TextDocument) -> Result<()>;
    fn delete_text(&self, id: &str) -> Result<bool>;

    fn update_text_meta(
        &self,
        id: &str,
        title: Option<&str>,
        author: Option<&str>,
    ) -> Result<TextDocument> {
        let mut doc = self
            .get_text(id)?
            .ok_or_else(|| MagisterError::NotFound(id.to_string()))?;

        if let Some(new_title) = title.map(str::trim).filter(|s| !s.is_empty()) {
            doc.title = new_title.to_string();
        }
        if let Some(new_author) = author.map(str::trim) {
            doc.author = if new_author.is_empty() {
                "Incertus".to_string()
            } else {
                new_author.to_string()
            };
        }

        self.save_text(&doc)?;
        Ok(doc)
    }

    fn get_planner(&self) -> Result<WeeklyPlannerState>;
    fn save_planner(&self, state: &WeeklyPlannerState) -> Result<()>;

    fn get_leitner_state(&self) -> Result<LeitnerState>;
    fn set_leitner_box(&self, exercise_id: &str, box_num: u8) -> Result<()>;
    fn save_leitner_state(&self, state: &LeitnerState) -> Result<()>;
}

/// Mode actif du moteur `DualStorage`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveStorageMode {
    Sqlite,
    JsonFallback,
}

/// Rapport d'initialisation au démarrage (seeding + scan du dossier `data/`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BootstrapReport {
    pub active_mode: Option<ActiveStorageMode>,
    pub seeded_default_text: bool,
    pub imported_from_scan: usize,
}

/// Orchestrateur de persistance robuste : utilise `SqliteStorage` en priorité et bascule
/// automatiquement sur `JsonFileStorage` si SQLite est inaccessible ou échoue.
pub struct DualStorage {
    sqlite: Option<SqliteStorage>,
    json_fallback: JsonFileStorage,
}

impl DualStorage {
    /// Initialise le double moteur à partir du chemin `database.db` et du dossier `data/`.
    pub fn open(db_path: impl AsRef<Path>, data_dir: impl AsRef<Path>) -> Result<Self> {
        let json_fallback = JsonFileStorage::new(&data_dir)?;
        let sqlite = SqliteStorage::open(db_path).ok();
        Ok(Self {
            sqlite,
            json_fallback,
        })
    }

    /// Indique si le moteur principal SQLite est actif ou si le fallback JSON a pris le relais.
    pub fn active_mode(&self) -> ActiveStorageMode {
        if self.sqlite.is_some() {
            ActiveStorageMode::Sqlite
        } else {
            ActiveStorageMode::JsonFallback
        }
    }

    /// Exécute la séquence d'amorçage fidèle à `db.ts` :
    /// 1. Si la bibliothèque est vide et que `seed_file` (`De_Oratore_1.json`) existe, l'importe avec l'ID `"cicero-de-oratore-1"`.
    /// 2. Parcourt récursivement `scan_dir` (`data/texts` ou `data/`) pour importer tout fichier texte `.json` non encore enregistré.
    pub fn bootstrap(
        &self,
        seed_file: Option<&Path>,
        scan_dir: Option<&Path>,
    ) -> Result<BootstrapReport> {
        let mut report = BootstrapReport {
            active_mode: Some(self.active_mode()),
            seeded_default_text: false,
            imported_from_scan: 0,
        };

        if self.list_texts()?.is_empty() {
            if let Some(seed_path) = seed_file.filter(|p| p.exists()) {
                let raw = fs::read_to_string(seed_path)?;
                let mut seed_doc: TextDocument = serde_json::from_str(&raw)?;
                if seed_doc.id.trim().is_empty() {
                    seed_doc.id = "cicero-de-oratore-1".to_string();
                }
                seed_doc.normalize(Some("cicero-de-oratore-1"));
                self.save_text(&seed_doc)?;
                report.seeded_default_text = true;
            }
        }

        if let Some(dir) = scan_dir.filter(|p| p.exists()) {
            let mut json_files = Vec::new();
            collect_json_files_ignoring_exercises(dir, &mut json_files)?;

            for file_path in json_files {
                let Ok(raw) = fs::read_to_string(&file_path) else {
                    continue;
                };
                let Ok(val) = serde_json::from_str::<Value>(&raw) else {
                    continue;
                };
                // Seuls les objets JSON possédant un champ `content` sont des textes Linguae Magister
                if !val.is_object() || val.get("content").is_none() {
                    continue;
                }
                let Ok(mut doc) = serde_json::from_value::<TextDocument>(val) else {
                    continue;
                };
                let stem = file_path.file_stem().and_then(|s| s.to_str());
                doc.normalize(stem);

                if self.get_text(&doc.id)?.is_none() {
                    self.save_text(&doc)?;
                    report.imported_from_scan += 1;
                }
            }
        }

        Ok(report)
    }
}

fn collect_json_files_ignoring_exercises(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?
        .filter_map(std::result::Result::ok)
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            // Ignorer le sous-dossier des exercices grammaticaux statiques
            if path.file_name().and_then(|n| n.to_str()) == Some("exercises") {
                continue;
            }
            collect_json_files_ignoring_exercises(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("json") {
            out.push(path);
        }
    }
    Ok(())
}

impl StorageBackend for DualStorage {
    fn list_texts(&self) -> Result<Vec<TextSummary>> {
        if let Some(sqlite) = &self.sqlite {
            if let Ok(items) = sqlite.list_texts() {
                return Ok(items);
            }
        }
        self.json_fallback.list_texts()
    }

    fn get_text(&self, id: &str) -> Result<Option<TextDocument>> {
        if let Some(sqlite) = &self.sqlite {
            if let Ok(res) = sqlite.get_text(id) {
                return Ok(res);
            }
        }
        self.json_fallback.get_text(id)
    }

    fn save_text(&self, doc: &TextDocument) -> Result<()> {
        if let Some(sqlite) = &self.sqlite {
            if sqlite.save_text(doc).is_ok() {
                return Ok(());
            }
        }
        self.json_fallback.save_text(doc)
    }

    fn delete_text(&self, id: &str) -> Result<bool> {
        if let Some(sqlite) = &self.sqlite {
            if let Ok(deleted) = sqlite.delete_text(id) {
                return Ok(deleted);
            }
        }
        self.json_fallback.delete_text(id)
    }

    fn get_planner(&self) -> Result<WeeklyPlannerState> {
        if let Some(sqlite) = &self.sqlite {
            if let Ok(state) = sqlite.get_planner() {
                return Ok(state);
            }
        }
        self.json_fallback.get_planner()
    }

    fn save_planner(&self, state: &WeeklyPlannerState) -> Result<()> {
        if let Some(sqlite) = &self.sqlite {
            if sqlite.save_planner(state).is_ok() {
                return Ok(());
            }
        }
        self.json_fallback.save_planner(state)
    }

    fn get_leitner_state(&self) -> Result<LeitnerState> {
        if let Some(sqlite) = &self.sqlite {
            if let Ok(state) = sqlite.get_leitner_state() {
                return Ok(state);
            }
        }
        self.json_fallback.get_leitner_state()
    }

    fn set_leitner_box(&self, exercise_id: &str, box_num: u8) -> Result<()> {
        if let Some(sqlite) = &self.sqlite {
            if sqlite.set_leitner_box(exercise_id, box_num).is_ok() {
                return Ok(());
            }
        }
        self.json_fallback.set_leitner_box(exercise_id, box_num)
    }

    fn save_leitner_state(&self, state: &LeitnerState) -> Result<()> {
        if let Some(sqlite) = &self.sqlite {
            if sqlite.save_leitner_state(state).is_ok() {
                return Ok(());
            }
        }
        self.json_fallback.save_leitner_state(state)
    }
}
