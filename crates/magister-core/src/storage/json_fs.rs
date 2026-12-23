use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::error::{MagisterError, Result};
use crate::leitner::LeitnerState;
use crate::models::{
    LibraryEntryId, TextDocument, TextFolder, TextSummary, WeeklyPlannerState,
};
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

    fn folders_path(&self) -> PathBuf {
        self.data_dir.join("folders.json")
    }

    fn read_folders(&self) -> Result<Vec<TextFolder>> {
        let path = self.folders_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let raw = fs::read_to_string(path)?;
        let mut folders: Vec<TextFolder> = serde_json::from_str(&raw)?;
        folders.sort_by(|a, b| (a.sort_order, a.id.as_str()).cmp(&(b.sort_order, b.id.as_str())));
        Ok(folders)
    }

    fn write_folders(&self, folders: &[TextFolder]) -> Result<()> {
        fs::create_dir_all(&self.data_dir)?;
        let pretty = serde_json::to_string_pretty(folders)?;
        fs::write(self.folders_path(), pretty)?;
        Ok(())
    }

    fn load_all_docs(&self) -> Result<Vec<TextDocument>> {
        let texts_dir = self.texts_dir();
        if !texts_dir.exists() {
            return Ok(Vec::new());
        }
        let mut entries: Vec<_> = fs::read_dir(&texts_dir)?
            .filter_map(std::result::Result::ok)
            .collect();
        entries.sort_by_key(|e| e.file_name());

        let mut docs = Vec::new();
        for entry in entries {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let Ok(raw) = fs::read_to_string(&path) else {
                continue;
            };
            if let Ok(mut doc) = serde_json::from_str::<TextDocument>(&raw) {
                let fallback_id = path.file_stem().and_then(|s| s.to_str());
                doc.normalize(fallback_id);
                docs.push(doc);
            }
        }
        Ok(docs)
    }

    fn write_raw_doc(&self, doc: &TextDocument) -> Result<()> {
        fs::create_dir_all(self.texts_dir())?;
        let path = self.text_path(&doc.id);
        let pretty = serde_json::to_string_pretty(doc)?;
        fs::write(path, pretty)?;
        Ok(())
    }

    fn next_top_level_sort_order(&self, folders: &[TextFolder], docs: &[TextDocument]) -> i64 {
        let folder_ids: HashSet<&str> = folders.iter().map(|f| f.id.as_str()).collect();
        let max_folder = folders.iter().map(|f| f.sort_order).max();
        let max_root_text = docs
            .iter()
            .filter(|d| {
                d.folder_id
                    .as_deref()
                    .is_none_or(|fid| !folder_ids.contains(fid))
            })
            .filter_map(|d| d.sort_order)
            .max();
        match (max_folder, max_root_text) {
            (Some(a), Some(b)) => a.max(b) + 1,
            (Some(a), None) => a + 1,
            (None, Some(b)) => b + 1,
            (None, None) => 0,
        }
    }

    fn read_top_level_entries(
        &self,
        folders: &[TextFolder],
        docs: &[TextDocument],
    ) -> Vec<LibraryEntryId> {
        let valid_folder_ids: HashSet<&str> = folders.iter().map(|f| f.id.as_str()).collect();
        let mut entries: Vec<(i64, u8, String, LibraryEntryId)> = Vec::new();
        for f in folders {
            entries.push((
                f.sort_order,
                0,
                f.id.clone(),
                LibraryEntryId::Folder(f.id.clone()),
            ));
        }
        for d in docs {
            let in_valid_folder = d
                .folder_id
                .as_deref()
                .is_some_and(|fid| valid_folder_ids.contains(fid));
            if !in_valid_folder {
                entries.push((
                    d.sort_order.unwrap_or(0),
                    1,
                    d.id.clone(),
                    LibraryEntryId::Text(d.id.clone()),
                ));
            }
        }
        entries.sort_by(|a, b| (a.0, a.1, a.2.as_str()).cmp(&(b.0, b.1, b.2.as_str())));
        entries.into_iter().map(|(_, _, _, e)| e).collect()
    }

    fn apply_top_level_order(
        &self,
        folders: &mut [TextFolder],
        docs: &mut [TextDocument],
        entries: &[LibraryEntryId],
    ) -> Result<()> {
        let mut seen: HashSet<LibraryEntryId> = HashSet::new();
        let mut order = 0_i64;
        for entry in entries {
            if !seen.insert(entry.clone()) {
                continue;
            }
            match entry {
                LibraryEntryId::Folder(fid) => {
                    if let Some(f) = folders.iter_mut().find(|f| &f.id == fid) {
                        f.sort_order = order;
                    }
                }
                LibraryEntryId::Text(tid) => {
                    if let Some(d) = docs.iter_mut().find(|d| &d.id == tid) {
                        d.folder_id = None;
                        d.folder = None;
                        d.sort_order = Some(order);
                        self.write_raw_doc(d)?;
                    }
                }
            }
            order += 1;
        }
        folders.sort_by(|a, b| (a.sort_order, a.id.as_str()).cmp(&(b.sort_order, b.id.as_str())));
        self.write_folders(folders)?;
        Ok(())
    }

    fn apply_folder_order(
        &self,
        docs: &mut [TextDocument],
        folder_id: &str,
        folder_name: &str,
        text_ids: &[String],
    ) -> Result<()> {
        let mut seen: HashSet<&str> = HashSet::new();
        let mut order = 0_i64;
        for tid in text_ids {
            if !seen.insert(tid.as_str()) {
                continue;
            }
            if let Some(d) = docs.iter_mut().find(|d| &d.id == tid) {
                d.folder_id = Some(folder_id.to_string());
                d.folder = Some(folder_name.to_string());
                d.sort_order = Some(order);
                self.write_raw_doc(d)?;
            }
            order += 1;
        }
        Ok(())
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
        let mut summaries: Vec<TextSummary> =
            self.load_all_docs()?.iter().map(TextDocument::summary).collect();
        summaries.sort_by(|a, b| (a.sort_order, a.id.as_str()).cmp(&(b.sort_order, b.id.as_str())));
        Ok(summaries)
    }

    fn get_text(&self, id: &str) -> Result<Option<TextDocument>> {
        let folders = self.read_folders().unwrap_or_default();
        let enrich = |mut doc: TextDocument| -> TextDocument {
            if let Some(fid) = doc.folder_id.as_deref() {
                if let Some(f) = folders.iter().find(|f| f.id == fid) {
                    doc.folder = Some(f.name.clone());
                } else {
                    doc.folder = None;
                }
            }
            doc
        };

        let direct_path = self.text_path(id);
        if direct_path.exists() {
            let raw = fs::read_to_string(&direct_path)?;
            let mut doc: TextDocument = serde_json::from_str(&raw)?;
            doc.normalize(Some(id));
            return Ok(Some(enrich(doc)));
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
                            return Ok(Some(enrich(doc)));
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

        let folders = self.read_folders().unwrap_or_default();
        let existing_docs = self.load_all_docs().unwrap_or_default();
        let existing = existing_docs.iter().find(|d| d.id == normalized.id);

        if normalized.sort_order.is_none() {
            normalized.sort_order = Some(match existing {
                Some(prev) if prev.folder_id == normalized.folder_id => prev.sort_order.unwrap_or(0),
                _ => match normalized.folder_id.as_deref() {
                    Some(fid) => existing_docs
                        .iter()
                        .filter(|d| d.folder_id.as_deref() == Some(fid) && d.id != normalized.id)
                        .filter_map(|d| d.sort_order)
                        .max()
                        .map(|m| m + 1)
                        .unwrap_or(0),
                    None => self.next_top_level_sort_order(&folders, &existing_docs),
                },
            });
        }

        if let Some(fid) = normalized.folder_id.as_deref() {
            if let Some(f) = folders.iter().find(|f| f.id == fid) {
                normalized.folder = Some(f.name.clone());
            }
        }

        self.write_raw_doc(&normalized)
    }

    fn delete_text(&self, id: &str) -> Result<bool> {
        let direct_path = self.text_path(id);
        if direct_path.exists() {
            fs::remove_file(direct_path)?;
            return Ok(true);
        }
        Ok(false)
    }

    fn list_folders(&self) -> Result<Vec<TextFolder>> {
        self.read_folders()
    }

    fn create_folder(&self, name: &str) -> Result<TextFolder> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(MagisterError::Validation(
                "Nomen scrinii vacuum esse non potest.".to_string(),
            ));
        }
        let mut folders = self.read_folders()?;
        let docs = self.load_all_docs()?;
        let sort_order = self.next_top_level_sort_order(&folders, &docs);
        let folder = TextFolder {
            id: Uuid::new_v4().to_string(),
            name: trimmed.to_string(),
            sort_order,
        };
        folders.push(folder.clone());
        self.write_folders(&folders)?;
        Ok(folder)
    }

    fn rename_folder(&self, folder_id: &str, new_name: &str) -> Result<TextFolder> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return Err(MagisterError::Validation(
                "Nomen scrinii vacuum esse non potest.".to_string(),
            ));
        }
        let mut folders = self.read_folders()?;
        let Some(folder) = folders.iter_mut().find(|f| f.id == folder_id) else {
            return Err(MagisterError::NotFound(folder_id.to_string()));
        };
        folder.name = trimmed.to_string();
        let updated = folder.clone();
        self.write_folders(&folders)?;

        let mut docs = self.load_all_docs()?;
        for d in docs
            .iter_mut()
            .filter(|d| d.folder_id.as_deref() == Some(folder_id))
        {
            d.folder = Some(updated.name.clone());
            self.write_raw_doc(d)?;
        }
        Ok(updated)
    }

    fn delete_folder(&self, folder_id: &str) -> Result<bool> {
        let mut folders = self.read_folders()?;
        if !folders.iter().any(|f| f.id == folder_id) {
            return Ok(false);
        }
        let mut docs = self.load_all_docs()?;
        let mut children: Vec<TextDocument> = docs
            .iter()
            .filter(|d| d.folder_id.as_deref() == Some(folder_id))
            .cloned()
            .collect();
        children.sort_by(|a, b| {
            (a.sort_order.unwrap_or(0), a.id.as_str())
                .cmp(&(b.sort_order.unwrap_or(0), b.id.as_str()))
        });
        let child_ids: Vec<String> = children.into_iter().map(|d| d.id).collect();

        let top_level = self.read_top_level_entries(&folders, &docs);
        let mut rebuilt: Vec<LibraryEntryId> =
            Vec::with_capacity(top_level.len() + child_ids.len());
        for entry in top_level {
            if matches!(&entry, LibraryEntryId::Folder(fid) if fid == folder_id) {
                for cid in &child_ids {
                    rebuilt.push(LibraryEntryId::Text(cid.clone()));
                }
            } else {
                rebuilt.push(entry);
            }
        }

        folders.retain(|f| f.id != folder_id);
        for d in docs
            .iter_mut()
            .filter(|d| d.folder_id.as_deref() == Some(folder_id))
        {
            d.folder_id = None;
            d.folder = None;
            self.write_raw_doc(d)?;
        }
        self.apply_top_level_order(&mut folders, &mut docs, &rebuilt)?;
        Ok(true)
    }

    fn move_text_to_folder(
        &self,
        text_id: &str,
        target_folder_id: Option<&str>,
        target_index: Option<usize>,
    ) -> Result<()> {
        let mut folders = self.read_folders()?;
        let mut docs = self.load_all_docs()?;

        let prev_folder = docs
            .iter()
            .find(|d| d.id == text_id)
            .ok_or_else(|| MagisterError::NotFound(text_id.to_string()))?
            .folder_id
            .clone();

        let target_name = if let Some(target_fid) = target_folder_id {
            let f = folders
                .iter()
                .find(|f| f.id == target_fid)
                .ok_or_else(|| MagisterError::NotFound(target_fid.to_string()))?;
            Some(f.name.clone())
        } else {
            None
        };

        let target_norm = target_folder_id.map(ToOwned::to_owned);
        match target_folder_id {
            Some(target_fid) => {
                let mut ids: Vec<String> = {
                    let mut list: Vec<&TextDocument> = docs
                        .iter()
                        .filter(|d| d.folder_id.as_deref() == Some(target_fid) && d.id != text_id)
                        .collect();
                    list.sort_by(|a, b| {
                        (a.sort_order.unwrap_or(0), a.id.as_str())
                            .cmp(&(b.sort_order.unwrap_or(0), b.id.as_str()))
                    });
                    list.into_iter().map(|d| d.id.clone()).collect()
                };
                let pos = target_index.unwrap_or(ids.len()).min(ids.len());
                ids.insert(pos, text_id.to_string());
                self.apply_folder_order(
                    &mut docs,
                    target_fid,
                    target_name.as_deref().unwrap_or(""),
                    &ids,
                )?;
            }
            None => {
                let mut entries = self.read_top_level_entries(&folders, &docs);
                entries.retain(|e| !matches!(e, LibraryEntryId::Text(id) if id == text_id));
                let pos = target_index.unwrap_or(entries.len()).min(entries.len());
                entries.insert(pos, LibraryEntryId::Text(text_id.to_string()));
                self.apply_top_level_order(&mut folders, &mut docs, &entries)?;
            }
        }

        if prev_folder != target_norm {
            match prev_folder.as_deref() {
                Some(old_fid) => {
                    if let Some(old_folder) = folders.iter().find(|f| f.id == old_fid) {
                        let old_name = old_folder.name.clone();
                        let mut list: Vec<&TextDocument> = docs
                            .iter()
                            .filter(|d| d.folder_id.as_deref() == Some(old_fid))
                            .collect();
                        list.sort_by(|a, b| {
                            (a.sort_order.unwrap_or(0), a.id.as_str())
                                .cmp(&(b.sort_order.unwrap_or(0), b.id.as_str()))
                        });
                        let old_ids: Vec<String> = list.into_iter().map(|d| d.id.clone()).collect();
                        self.apply_folder_order(&mut docs, old_fid, &old_name, &old_ids)?;
                    }
                }
                None => {
                    let top = self.read_top_level_entries(&folders, &docs);
                    self.apply_top_level_order(&mut folders, &mut docs, &top)?;
                }
            }
        }

        Ok(())
    }

    fn reorder_top_level(&self, ordered_entries: &[LibraryEntryId]) -> Result<()> {
        let mut folders = self.read_folders()?;
        let mut docs = self.load_all_docs()?;
        let current = self.read_top_level_entries(&folders, &docs);
        let current_set: HashSet<&LibraryEntryId> = current.iter().collect();

        let mut final_order: Vec<LibraryEntryId> = Vec::with_capacity(current.len());
        let mut seen: HashSet<LibraryEntryId> = HashSet::new();
        for entry in ordered_entries {
            if current_set.contains(entry) && seen.insert(entry.clone()) {
                final_order.push(entry.clone());
            }
        }
        for entry in current {
            if seen.insert(entry.clone()) {
                final_order.push(entry);
            }
        }

        self.apply_top_level_order(&mut folders, &mut docs, &final_order)
    }

    fn reorder_folder_texts(&self, folder_id: &str, ordered_text_ids: &[String]) -> Result<()> {
        let folders = self.read_folders()?;
        let folder = folders
            .iter()
            .find(|f| f.id == folder_id)
            .ok_or_else(|| MagisterError::NotFound(folder_id.to_string()))?;
        let mut docs = self.load_all_docs()?;

        let mut current_docs: Vec<&TextDocument> = docs
            .iter()
            .filter(|d| d.folder_id.as_deref() == Some(folder_id))
            .collect();
        current_docs.sort_by(|a, b| {
            (a.sort_order.unwrap_or(0), a.id.as_str())
                .cmp(&(b.sort_order.unwrap_or(0), b.id.as_str()))
        });
        let current: Vec<String> = current_docs.into_iter().map(|d| d.id.clone()).collect();
        let current_set: HashSet<&str> = current.iter().map(String::as_str).collect();

        let mut final_ids: Vec<String> = Vec::with_capacity(current.len());
        let mut seen: HashSet<&str> = HashSet::new();
        for tid in ordered_text_ids {
            if current_set.contains(tid.as_str()) && seen.insert(tid.as_str()) {
                final_ids.push(tid.clone());
            }
        }
        for tid in &current {
            if seen.insert(tid.as_str()) {
                final_ids.push(tid.clone());
            }
        }

        self.apply_folder_order(&mut docs, folder_id, &folder.name, &final_ids)
    }

    fn merge_folders(&self, folder_ids: &[String], custom_name: Option<&str>) -> Result<TextFolder> {
        let mut seen = HashSet::new();
        let unique_ids: Vec<String> = folder_ids
            .iter()
            .filter(|id| seen.insert(id.as_str()))
            .cloned()
            .collect();
        if unique_ids.len() < 2 {
            return Err(MagisterError::Validation(
                "Duo vel plura scrinia eligendi sunt ad fusionem.".to_string(),
            ));
        }

        let mut folders = self.read_folders()?;
        let mut docs = self.load_all_docs()?;

        let mut merged_text_ids: Vec<String> = Vec::new();
        for fid in &unique_ids {
            if !folders.iter().any(|f| &f.id == fid) {
                return Err(MagisterError::NotFound(fid.clone()));
            }
            let mut list: Vec<&TextDocument> = docs
                .iter()
                .filter(|d| d.folder_id.as_deref() == Some(fid.as_str()))
                .collect();
            list.sort_by(|a, b| {
                (a.sort_order.unwrap_or(0), a.id.as_str())
                    .cmp(&(b.sort_order.unwrap_or(0), b.id.as_str()))
            });
            merged_text_ids.extend(list.into_iter().map(|d| d.id.clone()));
        }

        let target_id = unique_ids[0].clone();
        let target_name = {
            let target = folders
                .iter_mut()
                .find(|f| f.id == target_id)
                .expect("target exists");
            if let Some(new_name) = custom_name.map(str::trim).filter(|s| !s.is_empty()) {
                target.name = new_name.to_string();
            }
            target.name.clone()
        };

        self.apply_folder_order(&mut docs, &target_id, &target_name, &merged_text_ids)?;
        let remove_set: HashSet<&str> = unique_ids[1..].iter().map(String::as_str).collect();
        folders.retain(|f| !remove_set.contains(f.id.as_str()));
        let top = self.read_top_level_entries(&folders, &docs);
        self.apply_top_level_order(&mut folders, &mut docs, &top)?;

        Ok(folders
            .into_iter()
            .find(|f| f.id == target_id)
            .expect("merged target folder present"))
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
