use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{MagisterError, Result};
use crate::leitner::LeitnerState;
use crate::models::{Paragraph, TextDocument, TextSummary, WeeklyPlannerState};
use crate::storage::StorageBackend;

const PLANNER_KEY: &str = "user_planner";

/// Version courante du schéma SQLite de `magister-core` (`PRAGMA user_version`).
/// - `0` : ancienne base non versionnée (`v0.1.0` / `v0.2.0` initial)
/// - `1` : schéma fondamental (`texts`, `planner`, `leitner_progress`)
/// - `2` : ajout de `seeded_items` (suivi idempotent du corpus officiel) et `app_metadata` + index langue
pub const CURRENT_SCHEMA_VERSION: u32 = 2;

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
    }

    Ok(())
}

impl StorageBackend for SqliteStorage {
    fn list_texts(&self) -> Result<Vec<TextSummary>> {
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT id, title, author, sourceLanguage, targetLanguage, hasInterlinear, wordCount
             FROM texts",
        )?;

        let rows = stmt.query_map([], |row| {
            let has_interlinear_int: i64 = row.get(5).unwrap_or(0);
            let word_count_int: i64 = row.get(6).unwrap_or(0);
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
            "SELECT id, title, author, sourceLanguage, targetLanguage, hasInterlinear, wordCount, content
             FROM texts
             WHERE id = ?1",
        )?;

        let maybe_raw = stmt
            .query_row(params![id], |row| {
                let has_interlinear_int: i64 = row.get(5).unwrap_or(0);
                let word_count_int: i64 = row.get(6).unwrap_or(0);
                let raw_content: String = row.get(7)?;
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
            content: paragraphs,
        }))
    }

    fn save_text(&self, doc: &TextDocument) -> Result<()> {
        let mut normalized = doc.clone();
        normalized.normalize(None);
        let serialized_content = serde_json::to_string(&normalized.content)?;

        let conn = self.lock_conn()?;
        conn.execute(
            "INSERT INTO texts (id, title, author, sourceLanguage, targetLanguage, hasInterlinear, wordCount, content)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
               title = excluded.title,
               author = excluded.author,
               sourceLanguage = excluded.sourceLanguage,
               targetLanguage = excluded.targetLanguage,
               hasInterlinear = excluded.hasInterlinear,
               wordCount = excluded.wordCount,
               content = excluded.content",
            params![
                normalized.id,
                normalized.title,
                normalized.author,
                normalized.source_language,
                normalized.target_language,
                i64::from(normalized.has_interlinear),
                normalized.word_count as i64,
                serialized_content,
            ],
        )?;
        Ok(())
    }

    fn delete_text(&self, id: &str) -> Result<bool> {
        let conn = self.lock_conn()?;
        let affected = conn.execute("DELETE FROM texts WHERE id = ?1", params![id])?;
        Ok(affected > 0)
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
