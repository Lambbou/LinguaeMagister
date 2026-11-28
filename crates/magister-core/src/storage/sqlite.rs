use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::{MagisterError, Result};
use crate::leitner::LeitnerState;
use crate::models::{Paragraph, TextDocument, TextSummary, WeeklyPlannerState};
use crate::storage::StorageBackend;

const PLANNER_KEY: &str = "user_planner";

/// Moteur de persistance principal basé sur SQLite embarqué (`rusqlite` bundled).
/// Compatible à 100 % avec le schéma existant de `database.db` (`v0.1.0`).
pub struct SqliteStorage {
    conn: Mutex<Connection>,
}

impl SqliteStorage {
    /// Ouvre (ou crée) la base SQLite au chemin indiqué et initialise le schéma si nécessaire.
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        let storage = Self {
            conn: Mutex::new(conn),
        };
        storage.init_schema()?;
        Ok(storage)
    }

    /// Ouvre une base SQLite en mémoire vive (idéal pour les tests rapides).
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let storage = Self {
            conn: Mutex::new(conn),
        };
        storage.init_schema()?;
        Ok(storage)
    }

    fn init_schema(&self) -> Result<()> {
        let conn = self.lock_conn()?;
        conn.execute_batch(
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
            );",
        )?;
        Ok(())
    }

    fn lock_conn(&self) -> Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn.lock().map_err(|_| {
            MagisterError::Validation("Verrou SQLite corrompu (poisoned mutex).".to_string())
        })
    }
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
}
