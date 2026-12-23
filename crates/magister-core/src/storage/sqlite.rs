use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};
use uuid::Uuid;

use crate::error::{MagisterError, Result};
use crate::leitner::LeitnerState;
use crate::models::{
    LibraryEntryId, Paragraph, TextDocument, TextFolder, TextSummary, WeeklyPlannerState,
};
use crate::storage::StorageBackend;

const PLANNER_KEY: &str = "user_planner";

/// Version courante du schéma SQLite de `magister-core` (`PRAGMA user_version`).
/// - `0` : ancienne base non versionnée (`v0.1.0` / `v0.2.0` initial)
/// - `1` : schéma fondamental (`texts`, `planner`, `leitner_progress`)
/// - `2` : ajout de `seeded_items` (suivi idempotent du corpus officiel) et `app_metadata` + index langue
/// - `3` : ajout de `folders` (*Scrinia*), `texts.folderId` et `texts.sortOrder`
pub const CURRENT_SCHEMA_VERSION: u32 = 3;

/// Nombre maximal de sauvegardes pré-migration conservées dans `backups/`.
pub const MAX_MIGRATION_BACKUPS: usize = 5;

/// Moteur de persistance principal basé sur SQLite embarqué (`rusqlite` bundled),
/// doté de migrations atomiques versionnées et de sauvegardes automatiques avant mise à niveau.
pub struct SqliteStorage {
    conn: Mutex<Connection>,
    last_backup_path: Option<PathBuf>,
}

impl SqliteStorage {
    /// Ouvre (ou crée) la base SQLite au chemin indiqué et applique les migrations nécessaires.
    /// Si le fichier existe déjà avec des données d'une version antérieure, une sauvegarde
    /// automatique est créée dans `<dossier_parent>/backups/` avant toute modification du schéma.
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self> {
        let path_ref = db_path.as_ref();
        let default_backups = path_ref
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("backups");
        Self::open_with_backups(path_ref, Some(&default_backups))
    }

    /// Ouvre (ou crée) la base SQLite avec un répertoire de sauvegardes pré-migration explicite.
    pub fn open_with_backups(
        db_path: impl AsRef<Path>,
        backups_dir: Option<&Path>,
    ) -> Result<Self> {
        let path_ref = db_path.as_ref();
        let pre_existing_non_empty = path_ref
            .metadata()
            .map(|m| m.is_file() && m.len() > 0)
            .unwrap_or(false);

        let mut conn = Connection::open(path_ref)?;
        let current_ver = read_user_version(&conn)?;

        if current_ver > CURRENT_SCHEMA_VERSION {
            return Err(MagisterError::DatabaseNewerThanApp {
                db_version: current_ver,
                app_version: CURRENT_SCHEMA_VERSION,
            });
        }

        let mut created_backup = None;
        if pre_existing_non_empty && current_ver < CURRENT_SCHEMA_VERSION {
            if let Some(bdir) = backups_dir {
                // Fermer la connexion le temps de copier proprement le fichier SQLite existant
                drop(conn);
                created_backup = Some(create_pre_migration_backup(
                    path_ref,
                    bdir,
                    current_ver,
                    CURRENT_SCHEMA_VERSION,
                )?);
                conn = Connection::open(path_ref)?;
            }
        }

        apply_migrations(&mut conn, current_ver)?;

        Ok(Self {
            conn: Mutex::new(conn),
            last_backup_path: created_backup,
        })
    }

    /// Ouvre une base SQLite en mémoire vive (idéal pour les tests rapides).
    pub fn open_in_memory() -> Result<Self> {
        let mut conn = Connection::open_in_memory()?;
        apply_migrations(&mut conn, 0)?;
        Ok(Self {
            conn: Mutex::new(conn),
            last_backup_path: None,
        })
    }

    /// Retourne la version `PRAGMA user_version` active de la base.
    pub fn schema_version(&self) -> Result<u32> {
        let conn = self.lock_conn()?;
        read_user_version(&conn)
    }

    /// Si une migration a déclenché une sauvegarde automatique à l'ouverture, retourne son chemin.
    pub fn last_backup_path(&self) -> Option<&Path> {
        self.last_backup_path.as_deref()
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn.lock().map_err(|_| {
            MagisterError::Validation("Verrou SQLite corrompu (poisoned mutex).".to_string())
        })
    }
}

fn read_user_version(conn: &Connection) -> Result<u32> {
    let ver: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    Ok(ver.max(0) as u32)
}

fn create_pre_migration_backup(
    db_path: &Path,
    backups_dir: &Path,
    from_ver: u32,
    to_ver: u32,
) -> Result<PathBuf> {
    fs::create_dir_all(backups_dir)?;
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let backup_name = format!("database_v{from_ver}_to_v{to_ver}_{ts}.db");
    let backup_path = backups_dir.join(backup_name);
    fs::copy(db_path, &backup_path)?;
    prune_old_backups(backups_dir, MAX_MIGRATION_BACKUPS);
    Ok(backup_path)
}

fn prune_old_backups(backups_dir: &Path, keep_max: usize) {
    let Ok(entries) = fs::read_dir(backups_dir) else {
        return;
    };
    let mut files: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()) != Some("db") {
                return None;
            }
            let mtime = e
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            Some((mtime, p))
        })
        .collect();

    if files.len() <= keep_max {
        return;
    }
    // Trier du plus ancien au plus récent pour supprimer uniquement l'excédent ancien
    files.sort_by_key(|(mtime, _)| *mtime);
    let to_remove = files.len() - keep_max;
    for (_, old_path) in files.into_iter().take(to_remove) {
        let _ = fs::remove_file(old_path);
    }
}

fn apply_migrations(conn: &mut Connection, start_version: u32) -> Result<()> {
    let mut ver = start_version;

    if ver < 1 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS texts (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                author TEXT,
                sourceLanguage TEXT NOT NULL,
                targetLanguage TEXT,
                hasInterlinear INTEGER DEFAULT 0,
                wordCount INTEGER DEFAULT 0,
                content TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS planner (
                key TEXT PRIMARY KEY,
                data TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS leitner_progress (
                exercise_id TEXT PRIMARY KEY,
                box INTEGER NOT NULL
            );
            PRAGMA user_version = 1;",
        )?;
        tx.commit()?;
        ver = 1;
    }

    if ver < 2 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS seeded_items (
                item_id TEXT PRIMARY KEY,
                seeded_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS app_metadata (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_texts_source_lang ON texts(sourceLanguage);
            -- Si la base existait déjà avant la v2, enregistrer les textes déjà présents dans seeded_items
            -- afin qu'aucune mise à jour ultérieure ne les écrase ni ne les réinsère s'ils sont supprimés ensuite.
            INSERT OR IGNORE INTO seeded_items (item_id, seeded_at)
                SELECT id, 0 FROM texts;
            PRAGMA user_version = 2;",
        )?;
        tx.commit()?;
        ver = 2;
    }

    if ver < 3 {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS folders (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                sortOrder INTEGER NOT NULL DEFAULT 0
            );
            ALTER TABLE texts ADD COLUMN folderId TEXT REFERENCES folders(id) ON DELETE SET NULL;
            ALTER TABLE texts ADD COLUMN sortOrder INTEGER NOT NULL DEFAULT 0;
            CREATE INDEX IF NOT EXISTS idx_texts_folder_order ON texts(folderId, sortOrder);
            CREATE INDEX IF NOT EXISTS idx_folders_order ON folders(sortOrder);
            UPDATE texts
            SET sortOrder = (
                SELECT COUNT(*) FROM texts AS t2 WHERE t2.rowid < texts.rowid
            );
            PRAGMA user_version = 3;",
        )?;
        tx.commit()?;
    }

    Ok(())
}

fn next_top_level_sort_order(conn: &Connection) -> Result<i64> {
    let max_folder: Option<i64> =
        conn.query_row("SELECT MAX(sortOrder) FROM folders", [], |r| r.get(0))?;
    let max_root_text: Option<i64> = conn.query_row(
        "SELECT MAX(sortOrder) FROM texts WHERE folderId IS NULL",
        [],
        |r| r.get(0),
    )?;
    let max_any = match (max_folder, max_root_text) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    Ok(max_any.map(|m| m + 1).unwrap_or(0))
}

fn next_folder_text_sort_order(conn: &Connection, folder_id: &str) -> Result<i64> {
    let max_order: Option<i64> = conn.query_row(
        "SELECT MAX(sortOrder) FROM texts WHERE folderId = ?1",
        params![folder_id],
        |r| r.get(0),
    )?;
    Ok(max_order.map(|m| m + 1).unwrap_or(0))
}

fn read_top_level_entries_tx(conn: &Connection) -> Result<Vec<LibraryEntryId>> {
    let mut entries: Vec<(i64, u8, String, LibraryEntryId)> = Vec::new();
    {
        let mut stmt = conn.prepare("SELECT id, sortOrder FROM folders")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get(0)?;
            let ord: i64 = row.get(1)?;
            Ok((id, ord))
        })?;
        for r in rows {
            let (id, ord) = r?;
            entries.push((ord, 0, id.clone(), LibraryEntryId::Folder(id)));
        }
    }
    {
        let mut stmt = conn.prepare(
            "SELECT t.id, t.sortOrder
             FROM texts t
             LEFT JOIN folders f ON t.folderId = f.id
             WHERE t.folderId IS NULL OR f.id IS NULL",
        )?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get(0)?;
            let ord: i64 = row.get(1)?;
            Ok((id, ord))
        })?;
        for r in rows {
            let (id, ord) = r?;
            entries.push((ord, 1, id.clone(), LibraryEntryId::Text(id)));
        }
    }
    entries.sort_by(|a, b| (a.0, a.1, a.2.as_str()).cmp(&(b.0, b.1, b.2.as_str())));
    Ok(entries.into_iter().map(|(_, _, _, e)| e).collect())
}

fn read_folder_text_ids_tx(conn: &Connection, folder_id: &str) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT id FROM texts WHERE folderId = ?1 ORDER BY sortOrder ASC, id ASC",
    )?;
    let rows = stmt.query_map(params![folder_id], |row| row.get::<_, String>(0))?;
    let mut ids = Vec::new();
    for r in rows {
        ids.push(r?);
    }
    Ok(ids)
}

fn write_top_level_order_tx(conn: &Connection, entries: &[LibraryEntryId]) -> Result<()> {
    let mut seen: HashSet<LibraryEntryId> = HashSet::new();
    let mut order = 0_i64;
    for entry in entries {
        if !seen.insert(entry.clone()) {
            continue;
        }
        match entry {
            LibraryEntryId::Folder(fid) => {
                conn.execute(
                    "UPDATE folders SET sortOrder = ?1 WHERE id = ?2",
                    params![order, fid],
                )?;
            }
            LibraryEntryId::Text(tid) => {
                conn.execute(
                    "UPDATE texts SET folderId = NULL, sortOrder = ?1 WHERE id = ?2",
                    params![order, tid],
                )?;
            }
        }
        order += 1;
    }
    Ok(())
}

fn write_folder_order_tx(conn: &Connection, folder_id: &str, text_ids: &[String]) -> Result<()> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut order = 0_i64;
    for tid in text_ids {
        if !seen.insert(tid.as_str()) {
            continue;
        }
        conn.execute(
            "UPDATE texts SET folderId = ?1, sortOrder = ?2 WHERE id = ?3",
            params![folder_id, order, tid],
        )?;
        order += 1;
    }
    Ok(())
}

fn dedup_preserve_order(ids: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for id in ids {
        if seen.insert(id.as_str()) {
            out.push(id.clone());
        }
    }
    out
}

impl StorageBackend for SqliteStorage {
    fn list_texts(&self) -> Result<Vec<TextSummary>> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, title, author, sourceLanguage, targetLanguage, hasInterlinear, wordCount, folderId, sortOrder
             FROM texts
             ORDER BY sortOrder ASC, id ASC",
        )?;

        let rows = stmt.query_map([], |row| {
            let has_interlinear_int: i64 = row.get(5).unwrap_or(0);
            let word_count_int: i64 = row.get(6).unwrap_or(0);
            let folder_id: Option<String> = row.get(7).unwrap_or(None);
            let sort_order: i64 = row.get(8).unwrap_or(0);
            Ok(TextSummary {
                id: row.get(0)?,
                title: row.get(1)?,
                author: row
                    .get::<_, Option<String>>(2)?
                    .unwrap_or_else(|| "Incertus".to_string()),
                source_language: row.get(3)?,
                target_language: row
                    .get::<_, Option<String>>(4)?
                    .unwrap_or_else(|| "lat".to_string()),
                has_interlinear: has_interlinear_int != 0,
                word_count: word_count_int.max(0) as usize,
                folder_id,
                sort_order,
            })
        })?;

        let mut list = Vec::new();
        for item in rows {
            list.push(item?);
        }
        Ok(list)
    }

    fn get_text(&self, id: &str) -> Result<Option<TextDocument>> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT t.id, t.title, t.author, t.sourceLanguage, t.targetLanguage,
                    t.hasInterlinear, t.wordCount, t.content, t.folderId, t.sortOrder, f.name
             FROM texts t
             LEFT JOIN folders f ON t.folderId = f.id
             WHERE t.id = ?1",
        )?;

        let maybe_raw = stmt
            .query_row(params![id], |row| {
                let has_interlinear_int: i64 = row.get(5).unwrap_or(0);
                let word_count_int: i64 = row.get(6).unwrap_or(0);
                let raw_content: String = row.get(7)?;
                let folder_id: Option<String> = row.get(8).unwrap_or(None);
                let sort_order: i64 = row.get(9).unwrap_or(0);
                let folder_name: Option<String> = row.get(10).unwrap_or(None);
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?
                        .unwrap_or_else(|| "Incertus".to_string()),
                    row.get::<_, String>(3)?,
                    row.get::<_, Option<String>>(4)?
                        .unwrap_or_else(|| "lat".to_string()),
                    has_interlinear_int != 0,
                    word_count_int.max(0) as usize,
                    raw_content,
                    folder_id,
                    sort_order,
                    folder_name,
                ))
            })
            .optional()?;

        let Some((
            doc_id,
            title,
            author,
            source_language,
            target_language,
            has_interlinear,
            word_count,
            raw_content,
            folder_id,
            sort_order,
            folder_name,
        )) = maybe_raw
        else {
            return Ok(None);
        };

        let paragraphs: Vec<Paragraph> = if raw_content.trim().is_empty() {
            Vec::new()
        } else {
            serde_json::from_str(&raw_content)?
        };

        Ok(Some(TextDocument {
            id: doc_id,
            title,
            author,
            source_language,
            target_language,
            has_interlinear,
            word_count,
            folder_id,
            folder: folder_name,
            sort_order: Some(sort_order),
            content: paragraphs,
        }))
    }

    fn save_text(&self, doc: &TextDocument) -> Result<()> {
        let mut normalized = doc.clone();
        normalized.normalize(None);
        let serialized_content = serde_json::to_string(&normalized.content)?;

        let conn = self.lock_conn()?;
        let existing: Option<(Option<String>, i64)> = conn
            .query_row(
                "SELECT folderId, sortOrder FROM texts WHERE id = ?1",
                params![normalized.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;

        let effective_sort_order = match normalized.sort_order {
            Some(explicit) => explicit,
            None => match existing {
                Some((ref prev_folder, prev_order)) if prev_folder == &normalized.folder_id => {
                    prev_order
                }
                _ => match normalized.folder_id.as_deref() {
                    Some(fid) => next_folder_text_sort_order(&conn, fid)?,
                    None => next_top_level_sort_order(&conn)?,
                },
            },
        };

        conn.execute(
            "INSERT INTO texts (id, title, author, sourceLanguage, targetLanguage, hasInterlinear, wordCount, content, folderId, sortOrder)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(id) DO UPDATE SET
               title = excluded.title,
               author = excluded.author,
               sourceLanguage = excluded.sourceLanguage,
               targetLanguage = excluded.targetLanguage,
               hasInterlinear = excluded.hasInterlinear,
               wordCount = excluded.wordCount,
               content = excluded.content,
               folderId = excluded.folderId,
               sortOrder = excluded.sortOrder",
            params![
                normalized.id,
                normalized.title,
                normalized.author,
                normalized.source_language,
                normalized.target_language,
                i64::from(normalized.has_interlinear),
                normalized.word_count as i64,
                serialized_content,
                normalized.folder_id,
                effective_sort_order,
            ],
        )?;
        Ok(())
    }

    fn delete_text(&self, id: &str) -> Result<bool> {
        let conn = self.lock_conn()?;
        let affected = conn.execute("DELETE FROM texts WHERE id = ?1", params![id])?;
        Ok(affected > 0)
    }

    fn list_folders(&self) -> Result<Vec<TextFolder>> {
        let conn = self.lock_conn()?;
        let mut stmt =
            conn.prepare("SELECT id, name, sortOrder FROM folders ORDER BY sortOrder ASC, id ASC")?;
        let rows = stmt.query_map([], |row| {
            Ok(TextFolder {
                id: row.get(0)?,
                name: row.get(1)?,
                sort_order: row.get(2).unwrap_or(0),
            })
        })?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item?);
        }
        Ok(out)
    }

    fn create_folder(&self, name: &str) -> Result<TextFolder> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(MagisterError::Validation(
                "Nomen scrinii vacuum esse non potest.".to_string(),
            ));
        }
        let conn = self.lock_conn()?;
        let sort_order = next_top_level_sort_order(&conn)?;
        let folder = TextFolder {
            id: Uuid::new_v4().to_string(),
            name: trimmed.to_string(),
            sort_order,
        };
        conn.execute(
            "INSERT INTO folders (id, name, sortOrder) VALUES (?1, ?2, ?3)",
            params![folder.id, folder.name, folder.sort_order],
        )?;
        Ok(folder)
    }

    fn rename_folder(&self, folder_id: &str, new_name: &str) -> Result<TextFolder> {
        let trimmed = new_name.trim();
        if trimmed.is_empty() {
            return Err(MagisterError::Validation(
                "Nomen scrinii vacuum esse non potest.".to_string(),
            ));
        }
        let conn = self.lock_conn()?;
        let affected = conn.execute(
            "UPDATE folders SET name = ?1 WHERE id = ?2",
            params![trimmed, folder_id],
        )?;
        if affected == 0 {
            return Err(MagisterError::NotFound(folder_id.to_string()));
        }
        let sort_order: i64 = conn.query_row(
            "SELECT sortOrder FROM folders WHERE id = ?1",
            params![folder_id],
            |r| r.get(0),
        )?;
        Ok(TextFolder {
            id: folder_id.to_string(),
            name: trimmed.to_string(),
            sort_order,
        })
    }

    fn delete_folder(&self, folder_id: &str) -> Result<bool> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;

        let exists: Option<i64> = tx
            .query_row(
                "SELECT 1 FROM folders WHERE id = ?1",
                params![folder_id],
                |r| r.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Ok(false);
        }

        let children = read_folder_text_ids_tx(&tx, folder_id)?;
        let top_level = read_top_level_entries_tx(&tx)?;
        let mut rebuilt: Vec<LibraryEntryId> =
            Vec::with_capacity(top_level.len() + children.len());
        for entry in top_level {
            if matches!(&entry, LibraryEntryId::Folder(fid) if fid == folder_id) {
                for child_id in &children {
                    rebuilt.push(LibraryEntryId::Text(child_id.clone()));
                }
            } else {
                rebuilt.push(entry);
            }
        }

        tx.execute(
            "UPDATE texts SET folderId = NULL WHERE folderId = ?1",
            params![folder_id],
        )?;
        tx.execute("DELETE FROM folders WHERE id = ?1", params![folder_id])?;
        write_top_level_order_tx(&tx, &rebuilt)?;
        tx.commit()?;
        Ok(true)
    }

    fn move_text_to_folder(
        &self,
        text_id: &str,
        target_folder_id: Option<&str>,
        target_index: Option<usize>,
    ) -> Result<()> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;

        let prev_folder: Option<String> = tx
            .query_row(
                "SELECT folderId FROM texts WHERE id = ?1",
                params![text_id],
                |r| r.get(0),
            )
            .optional()?
            .ok_or_else(|| MagisterError::NotFound(text_id.to_string()))?;

        if let Some(target_fid) = target_folder_id {
            let folder_exists: Option<i64> = tx
                .query_row(
                    "SELECT 1 FROM folders WHERE id = ?1",
                    params![target_fid],
                    |r| r.get(0),
                )
                .optional()?;
            if folder_exists.is_none() {
                return Err(MagisterError::NotFound(target_fid.to_string()));
            }
        }

        let target_norm = target_folder_id.map(ToOwned::to_owned);
        match target_folder_id {
            Some(target_fid) => {
                let mut ids = read_folder_text_ids_tx(&tx, target_fid)?;
                ids.retain(|id| id != text_id);
                let pos = target_index.unwrap_or(ids.len()).min(ids.len());
                ids.insert(pos, text_id.to_string());
                write_folder_order_tx(&tx, target_fid, &ids)?;
            }
            None => {
                let mut entries = read_top_level_entries_tx(&tx)?;
                entries.retain(|e| !matches!(e, LibraryEntryId::Text(id) if id == text_id));
                let pos = target_index.unwrap_or(entries.len()).min(entries.len());
                entries.insert(pos, LibraryEntryId::Text(text_id.to_string()));
                write_top_level_order_tx(&tx, &entries)?;
            }
        }

        if prev_folder != target_norm {
            match prev_folder.as_deref() {
                Some(old_fid) => {
                    let old_ids = read_folder_text_ids_tx(&tx, old_fid)?;
                    write_folder_order_tx(&tx, old_fid, &old_ids)?;
                }
                None => {
                    let top = read_top_level_entries_tx(&tx)?;
                    write_top_level_order_tx(&tx, &top)?;
                }
            }
        }

        tx.commit()?;
        Ok(())
    }

    fn reorder_top_level(&self, ordered_entries: &[LibraryEntryId]) -> Result<()> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        let current = read_top_level_entries_tx(&tx)?;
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

        write_top_level_order_tx(&tx, &final_order)?;
        tx.commit()?;
        Ok(())
    }

    fn reorder_folder_texts(&self, folder_id: &str, ordered_text_ids: &[String]) -> Result<()> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;

        let exists: Option<i64> = tx
            .query_row(
                "SELECT 1 FROM folders WHERE id = ?1",
                params![folder_id],
                |r| r.get(0),
            )
            .optional()?;
        if exists.is_none() {
            return Err(MagisterError::NotFound(folder_id.to_string()));
        }

        let current = read_folder_text_ids_tx(&tx, folder_id)?;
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

        write_folder_order_tx(&tx, folder_id, &final_ids)?;
        tx.commit()?;
        Ok(())
    }

    fn merge_folders(&self, folder_ids: &[String], custom_name: Option<&str>) -> Result<TextFolder> {
        let unique_ids = dedup_preserve_order(folder_ids);
        if unique_ids.len() < 2 {
            return Err(MagisterError::Validation(
                "Duo vel plura scrinia eligendi sunt ad fusionem.".to_string(),
            ));
        }

        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;

        let mut first_folder: Option<TextFolder> = None;
        let mut merged_text_ids: Vec<String> = Vec::new();
        for (idx, fid) in unique_ids.iter().enumerate() {
            let folder: TextFolder = tx
                .query_row(
                    "SELECT id, name, sortOrder FROM folders WHERE id = ?1",
                    params![fid],
                    |row| {
                        Ok(TextFolder {
                            id: row.get(0)?,
                            name: row.get(1)?,
                            sort_order: row.get(2).unwrap_or(0),
                        })
                    },
                )
                .optional()?
                .ok_or_else(|| MagisterError::NotFound(fid.clone()))?;
            if idx == 0 {
                first_folder = Some(folder);
            }
            let ids = read_folder_text_ids_tx(&tx, fid)?;
            merged_text_ids.extend(ids);
        }

        let mut target = first_folder.expect("at least 2 folders");
        if let Some(new_name) = custom_name.map(str::trim).filter(|s| !s.is_empty()) {
            tx.execute(
                "UPDATE folders SET name = ?1 WHERE id = ?2",
                params![new_name, target.id],
            )?;
            target.name = new_name.to_string();
        }

        write_folder_order_tx(&tx, &target.id, &merged_text_ids)?;
        for src_id in &unique_ids[1..] {
            tx.execute("DELETE FROM folders WHERE id = ?1", params![src_id])?;
        }

        let top = read_top_level_entries_tx(&tx)?;
        write_top_level_order_tx(&tx, &top)?;
        target.sort_order = tx.query_row(
            "SELECT sortOrder FROM folders WHERE id = ?1",
            params![target.id],
            |r| r.get(0),
        )?;

        tx.commit()?;
        Ok(target)
    }

    fn get_planner(&self) -> Result<WeeklyPlannerState> {
        let conn = self.lock_conn()?;
        let maybe_json: Option<String> = conn
            .query_row(
                "SELECT data FROM planner WHERE key = ?1",
                params![PLANNER_KEY],
                |row| row.get(0),
            )
            .optional()?;

        match maybe_json {
            Some(raw) => Ok(serde_json::from_str(&raw)?),
            None => Ok(WeeklyPlannerState::default()),
        }
    }

    fn save_planner(&self, state: &WeeklyPlannerState) -> Result<()> {
        let raw = serde_json::to_string(state)?;
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO planner (key, data) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET data = excluded.data",
            params![PLANNER_KEY, raw],
        )?;
        Ok(())
    }

    fn get_leitner_state(&self) -> Result<LeitnerState> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare("SELECT exercise_id, box FROM leitner_progress")?;
        let rows = stmt.query_map([], |row| {
            let id: String = row.get(0)?;
            let box_num: i64 = row.get(1)?;
            Ok((id, box_num.clamp(1, 5) as u8))
        })?;

        let mut state = LeitnerState::new();
        for entry in rows {
            let (id, box_num) = entry?;
            state.insert(id, box_num);
        }
        Ok(state)
    }

    fn set_leitner_box(&self, exercise_id: &str, box_num: u8) -> Result<()> {
        let clamped = i64::from(box_num.clamp(1, 5));
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO leitner_progress (exercise_id, box) VALUES (?1, ?2)
             ON CONFLICT(exercise_id) DO UPDATE SET box = excluded.box",
            params![exercise_id, clamped],
        )?;
        Ok(())
    }

    fn save_leitner_state(&self, state: &LeitnerState) -> Result<()> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        tx.execute("DELETE FROM leitner_progress", [])?;
        {
            let mut stmt =
                tx.prepare("INSERT INTO leitner_progress (exercise_id, box) VALUES (?1, ?2)")?;
            for (exercise_id, box_num) in state {
                stmt.execute(params![exercise_id, i64::from((*box_num).clamp(1, 5))])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn has_seeded_item(&self, item_id: &str) -> Result<bool> {
        let conn = self.lock_conn()?;
        let found: Option<i64> = conn
            .query_row(
                "SELECT 1 FROM seeded_items WHERE item_id = ?1",
                params![item_id],
                |r| r.get(0),
            )
            .optional()?;
        Ok(found.is_some())
    }

    fn mark_seeded_item(&self, item_id: &str) -> Result<()> {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT OR IGNORE INTO seeded_items (item_id, seeded_at) VALUES (?1, ?2)",
            params![item_id, ts],
        )?;
        Ok(())
    }
}
