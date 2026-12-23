//! `magister-core` — Noyau métier de **Linguae Magister** (100 % Rust, découplé de l'UI).
//!
//! Ce crate regroupe l'ensemble des fondations de l'application :
//! - [`models`] : Structures de données rétrocompatibles (`TextDocument`, `Paragraph`, `Token`, `WeeklyPlannerState`, `GrammarExercise`)
//! - [`languages`] : Catalogue des 7 langues classiques et modernes + résolution d'alias
//! - [`text_ops`] : Segmentation de textes bruts, détection de ponctuation grecque/latine, fusion ordonnée
//! - [`leitner`] : Algorithme de répétition espacée à 5 boîtes et tirage pondéré de sessions de 10 questions
//! - [`exercises`] : Banque embarquée et validée des 900 exercices de déclinaisons et conjugaisons
//! - [`storage`] : Persistance hybride `DualStorage` (`SqliteStorage` via `rusqlite` bundled + `JsonFileStorage` fallback)
//! - [`gemini`] : Client asynchrone Google Gemini (`Structured Outputs` : génération, continuation et gloses par lots)

pub mod archive;
pub mod error;
pub mod exercises;
pub mod gemini;
pub mod languages;
pub mod leitner;
pub mod models;
pub mod paths;
pub mod roman_calendar;
pub mod storage;
pub mod text_ops;
pub mod updater;

pub use archive::{
    ensure_zip_extension, export_all_texts_to_zip, export_documents_to_zip_bytes,
    export_texts_to_zip, import_texts_from_zip, import_texts_from_zip_bytes, inspect_text_archive,
    parse_documents_from_zip_bytes, ArchiveConflictPolicy, ArchiveExportReport,
    ArchiveImportReport, ArchiveInspection,
};
pub use error::{MagisterError, Result};
pub use exercises::ExerciseBank;
pub use gemini::{GeminiClient, GenerateTextRequest, ImagePayload, OcrImportRequest};
pub use languages::{get_language, get_language_label, LanguageInfo, LANGUAGES};
pub use leitner::{LeitnerBoxStats, LeitnerState};
pub use models::{
    build_library_tree, DayId, DayPlan, Difficulty, ExerciseKind, GrammarExercise, LibraryEntryId,
    Paragraph, TextDocument, TextFolder, TextSummary, Token, TopLevelEntry, WeeklyPlannerState,
};
pub use text_ops::adjusted_insert_index;
pub use paths::{resolve_app_paths, AppStorageLayout, RuntimeDataMode};
pub use roman_calendar::{
    auc_to_civil_year, build_month_days, civil_to_auc_year, current_local_date,
    date_from_unix_secs, format_civil_year_latin, is_leap_year, months_for_era,
    resolve_today_date, to_roman_numeral, CalendarEra, CivilDate, RomanDayDetails, RomanDayKind,
    RomanMonthSpec, SeasonalTheme,
};
pub use storage::{ActiveStorageMode, BootstrapReport, DualStorage, StorageBackend};
pub use updater::{
    launch_update_installer, open_in_system, sha256_hex, InstallerLaunchOutcome, SemVer,
    TargetPlatform, UpdateClient, UpdateInfo, VerifiedUpdatePackage, APP_VERSION,
};
