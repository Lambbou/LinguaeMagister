pub mod json_fs;
pub mod sqlite;

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::error::{MagisterError, Result};
use crate::leitner::LeitnerState;
use crate::models::{
    LibraryEntryId, TextDocument, TextFolder, TextSummary, WeeklyPlannerState,
};
use crate::paths::AppStorageLayout;
use crate::storage::json_fs::JsonFileStorage;
use crate::storage::sqlite::SqliteStorage;

/// Corpus officiel embarqué directement dans le binaire afin qu'une installation autonome
/// (Windows `.exe` ou Linux `~/.local/bin`) dispose immédiatement des 3 œuvres de référence
/// sans dépendre de fichiers externes ni écraser la base lors d'une mise à jour.
const EMBEDDED_CORPUS: &[(&str, &str)] = &[
    (
        "cicero-de-oratore-1",
        include_str!("../../../../De_Oratore_1.json"),
    ),
    (
        "29207847-a62d-4f09-b771-a8db7b3b0c8f",
        include_str!("../../../../data/texts/29207847-a62d-4f09-b771-a8db7b3b0c8f.json"),
    ),
    (
        "870d7ffe-84fa-4129-bcb8-66bf8d5e61a6",
        include_str!("../../../../data/texts/870d7ffe-84fa-4129-bcb8-66bf8d5e61a6.json"),
    ),
];

/// Contrat unifié de persistance pour Linguae Magister.
pub trait StorageBackend: Send + Sync {
    fn list_texts(&self) -> Result<Vec<TextSummary>>;
    fn get_text(&self, id: &str) -> Result<Option<TextDocument>>;
    fn save_text(&self, doc: &TextDocument) -> Result<()>;
    fn delete_text(&self, id: &str) -> Result<bool>;

    fn list_folders(&self) -> Result<Vec<TextFolder>>;
    fn create_folder(&self, name: &str) -> Result<TextFolder>;
    fn rename_folder(&self, folder_id: &str, new_name: &str) -> Result<TextFolder>;
    fn delete_folder(&self, folder_id: &str) -> Result<bool>;
    fn move_text_to_folder(
        &self,
        text_id: &str,
        target_folder_id: Option<&str>,
        target_index: Option<usize>,
    ) -> Result<()>;
    fn reorder_top_level(&self, ordered_entries: &[LibraryEntryId]) -> Result<()>;
    fn reorder_folder_texts(&self, folder_id: &str, ordered_text_ids: &[String]) -> Result<()>;
    fn merge_folders(&self, folder_ids: &[String], custom_name: Option<&str>) -> Result<TextFolder>;

    /// Importe un document en résolvant automatiquement son dossier cible (`folder` par nom
    /// avec correspondance insensible à la casse Unicode après trim, ou `folder_id` existant).
    /// Si `folder` est renseigné et qu'aucun dossier portant ce nom n'existe, il est créé automatiquement.
    fn import_text_document(&self, doc: &TextDocument) -> Result<TextDocument> {
        let mut prepared = doc.clone();
        prepared.normalize(None);

        let folders = self.list_folders()?;
        if let Some(folder_name) = prepared
            .folder
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
        {
            let target_lower = folder_name.to_lowercase();
            let matching_by_id = prepared.folder_id.as_deref().and_then(|fid| {
                folders
                    .iter()
                    .find(|f| f.id == fid && f.name.trim().to_lowercase() == target_lower)
            });
            let existing = matching_by_id.or_else(|| {
                folders
                    .iter()
                    .find(|f| f.name.trim().to_lowercase() == target_lower)
            });

            let resolved_folder = match existing {
                Some(f) => f.clone(),
                None => self.create_folder(&folder_name)?,
            };
            prepared.folder_id = Some(resolved_folder.id);
            prepared.folder = Some(resolved_folder.name);
        } else if let Some(fid) = prepared.folder_id.as_deref() {
            if let Some(existing) = folders.iter().find(|f| f.id == fid) {
                prepared.folder = Some(existing.name.clone());
            } else {
                prepared.folder_id = None;
                prepared.folder = None;
            }
        }

        self.save_text(&prepared)?;
        Ok(self.get_text(&prepared.id)?.unwrap_or(prepared))
    }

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

    fn has_seeded_item(&self, item_id: &str) -> Result<bool>;
    fn mark_seeded_item(&self, item_id: &str) -> Result<()>;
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
    pub seeded_embedded_count: usize,
    pub imported_from_scan: usize,
}

/// Orchestrateur de persistance robuste : utilise `SqliteStorage` en priorité et bascule
/// automatiquement sur `JsonFileStorage` si SQLite est inaccessible ou échoue.
pub struct DualStorage {
    sqlite: Option<SqliteStorage>,
    json_fallback: JsonFileStorage,
}

impl DualStorage {
    /// Initialise le double moteur à partir du chemin `database.db` et du dossier de secours JSON.
    /// Propage explicitement `DatabaseNewerThanApp` afin de ne jamais masquer une base plus récente.
    pub fn open(db_path: impl AsRef<Path>, data_dir: impl AsRef<Path>) -> Result<Self> {
        let backups_dir = db_path
            .as_ref()
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("backups");
        Self::open_with_backups(db_path, data_dir, Some(&backups_dir))
    }

    /// Initialise le double moteur à partir d'une disposition complète [`AppStorageLayout`].
    pub fn open_layout(layout: &AppStorageLayout) -> Result<Self> {
        layout.ensure_dirs()?;
        Self::open_with_backups(
            &layout.db_path,
            &layout.json_fallback_dir,
            Some(&layout.backups_dir),
        )
    }

    pub fn open_with_backups(
        db_path: impl AsRef<Path>,
        json_fallback_dir: impl AsRef<Path>,
        backups_dir: Option<&Path>,
    ) -> Result<Self> {
        let json_fallback = JsonFileStorage::new(&json_fallback_dir)?;
        let sqlite = match SqliteStorage::open_with_backups(db_path, backups_dir) {
            Ok(s) => Some(s),
            Err(e @ MagisterError::DatabaseNewerThanApp { .. }) => return Err(e),
            Err(_) => None,
        };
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

    /// Séquence d'amorçage complète utilisée par l'application installée ou en développement :
    /// 1. Insère de façon idempotente les textes officiels embarqués (`seeded_items`) jamais vus auparavant,
    ///    sans jamais écraser les textes existants ni réinsérer un texte supprimé par l'utilisateur.
    /// 2. Scanne optionnellement `layout.scan_texts_dir` pour importer tout nouveau `.json` déposé par l'utilisateur.
    pub fn bootstrap_layout(&self, layout: &AppStorageLayout) -> Result<BootstrapReport> {
        let mut report = self.bootstrap(
            layout.legacy_seed_file.as_deref(),
            layout.scan_texts_dir.as_deref(),
        )?;
        report.seeded_embedded_count = self.seed_embedded_corpus()?;
        Ok(report)
    }

    /// Insère de façon idempotente le corpus officiel embarqué via la table `seeded_items`.
    pub fn seed_embedded_corpus(&self) -> Result<usize> {
        // S'assurer que tout texte déjà présent en base (ex. importé par `bootstrap`) est marqué dans `seeded_items`
        for summary in self.list_texts()? {
            if !self.has_seeded_item(&summary.id)? {
                self.mark_seeded_item(&summary.id)?;
            }
        }

        let mut inserted = 0_usize;
        for &(canonical_id, raw_json) in EMBEDDED_CORPUS {
            if self.has_seeded_item(canonical_id)? {
                continue;
            }
            if self.get_text(canonical_id)?.is_none() {
                let mut doc: TextDocument = serde_json::from_str(raw_json)?;
                if doc.id.trim().is_empty() {
                    doc.id = canonical_id.to_string();
                }
                doc.normalize(Some(canonical_id));
                self.save_text(&doc)?;
                inserted += 1;
            }
            self.mark_seeded_item(canonical_id)?;
        }
        Ok(inserted)
    }

    /// Exécute la séquence d'amorçage historique sur fichiers externes :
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
            seeded_embedded_count: 0,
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
                let _ = self.mark_seeded_item(&seed_doc.id);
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
                if !val.is_object() || val.get("content").is_none() {
                    continue;
                }
                let Ok(mut doc) = serde_json::from_value::<TextDocument>(val) else {
                    continue;
                };
                let stem = file_path.file_stem().and_then(|s| s.to_str());
                doc.normalize(stem);

                if self.get_text(&doc.id)?.is_none() {
                    self.import_text_document(&doc)?;
                    let _ = self.mark_seeded_item(&doc.id);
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

    fn list_folders(&self) -> Result<Vec<TextFolder>> {
        if let Some(sqlite) = &self.sqlite {
            return sqlite.list_folders();
        }
        self.json_fallback.list_folders()
    }

    fn create_folder(&self, name: &str) -> Result<TextFolder> {
        if let Some(sqlite) = &self.sqlite {
            return sqlite.create_folder(name);
        }
        self.json_fallback.create_folder(name)
    }

    fn rename_folder(&self, folder_id: &str, new_name: &str) -> Result<TextFolder> {
        if let Some(sqlite) = &self.sqlite {
            return sqlite.rename_folder(folder_id, new_name);
        }
        self.json_fallback.rename_folder(folder_id, new_name)
    }

    fn delete_folder(&self, folder_id: &str) -> Result<bool> {
        if let Some(sqlite) = &self.sqlite {
            return sqlite.delete_folder(folder_id);
        }
        self.json_fallback.delete_folder(folder_id)
    }

    fn move_text_to_folder(
        &self,
        text_id: &str,
        target_folder_id: Option<&str>,
        target_index: Option<usize>,
    ) -> Result<()> {
        if let Some(sqlite) = &self.sqlite {
            return sqlite.move_text_to_folder(text_id, target_folder_id, target_index);
        }
        self.json_fallback
            .move_text_to_folder(text_id, target_folder_id, target_index)
    }

    fn reorder_top_level(&self, ordered_entries: &[LibraryEntryId]) -> Result<()> {
        if let Some(sqlite) = &self.sqlite {
            return sqlite.reorder_top_level(ordered_entries);
        }
        self.json_fallback.reorder_top_level(ordered_entries)
    }

    fn reorder_folder_texts(&self, folder_id: &str, ordered_text_ids: &[String]) -> Result<()> {
        if let Some(sqlite) = &self.sqlite {
            return sqlite.reorder_folder_texts(folder_id, ordered_text_ids);
        }
        self.json_fallback
            .reorder_folder_texts(folder_id, ordered_text_ids)
    }

    fn merge_folders(&self, folder_ids: &[String], custom_name: Option<&str>) -> Result<TextFolder> {
        if let Some(sqlite) = &self.sqlite {
            return sqlite.merge_folders(folder_ids, custom_name);
        }
        self.json_fallback.merge_folders(folder_ids, custom_name)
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

    fn has_seeded_item(&self, item_id: &str) -> Result<bool> {
        if let Some(sqlite) = &self.sqlite {
            if let Ok(v) = sqlite.has_seeded_item(item_id) {
                return Ok(v);
            }
        }
        self.json_fallback.has_seeded_item(item_id)
    }

    fn mark_seeded_item(&self, item_id: &str) -> Result<()> {
        if let Some(sqlite) = &self.sqlite {
            if sqlite.mark_seeded_item(item_id).is_ok() {
                return Ok(());
            }
        }
        self.json_fallback.mark_seeded_item(item_id)
    }
}
