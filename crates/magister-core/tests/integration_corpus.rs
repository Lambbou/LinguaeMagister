use std::fs;
use std::path::PathBuf;

use rand::rngs::StdRng;
use rand::SeedableRng;
use tempfile::TempDir;

use magister_core::leitner::{
    compute_box_stats, leitner_weight, next_leitner_box, select_round_questions_with_rng,
    update_question_box,
};
use magister_core::storage::sqlite::SqliteStorage;
use magister_core::text_ops::{
    create_document_from_raw, is_pure_punctuation, merge_documents, reconstruct_raw_text,
};
use magister_core::{
    get_language, get_language_label, ActiveStorageMode, DayId, Difficulty, DualStorage,
    ExerciseBank, LeitnerState, StorageBackend,
};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn embedded_900_exercises_load_and_pass_strict_validation() {
    let bank = ExerciseBank::load_embedded().expect("load embedded exercises");
    assert_eq!(bank.all_declensions().len(), 400);
    assert_eq!(bank.all_conjugations().len(), 500);

    bank.validate()
        .expect("all 900 exercises must satisfy validation rules");

    assert_eq!(bank.declensions_for(Some("lat"), None).len(), 100);
    assert_eq!(bank.declensions_for(Some("grc"), None).len(), 100);
    assert_eq!(bank.declensions_for(Some("deu"), None).len(), 100);
    assert_eq!(bank.declensions_for(Some("ell"), None).len(), 100);

    assert_eq!(bank.conjugations_for(Some("lat"), None).len(), 100);
    assert_eq!(bank.conjugations_for(Some("grc"), None).len(), 100);
    assert_eq!(bank.conjugations_for(Some("deu"), None).len(), 100);
    assert_eq!(bank.conjugations_for(Some("ita"), None).len(), 100);
    assert_eq!(bank.conjugations_for(Some("ell"), None).len(), 100);

    let beginner_lat = bank.declensions_for(Some("lat"), Some(Difficulty::Beginner));
    assert!(!beginner_lat.is_empty());
    for ex in &beginner_lat {
        let (before, after) = ex.sentence_parts();
        assert_ne!(format!("{before}{after}"), ex.sentence);
        assert!(ex.correct_option().is_some());
    }
}

#[test]
fn leitner_progression_and_weighted_sampling_match_expected_probability() {
    assert_eq!(next_leitner_box(1, true), 2);
    assert_eq!(next_leitner_box(4, true), 5);
    assert_eq!(next_leitner_box(5, true), 5);
    assert_eq!(next_leitner_box(5, false), 1);
    assert_eq!(leitner_weight(1), 5);
    assert_eq!(leitner_weight(5), 1);

    let bank = ExerciseBank::load_embedded().unwrap();
    let lat_decl = bank.declensions_for(Some("lat"), None);

    let mut state = LeitnerState::new();
    let first_id = lat_decl[0].id.clone();
    assert_eq!(update_question_box(&mut state, &first_id, true), 2);
    assert_eq!(update_question_box(&mut state, &first_id, true), 3);

    let stats = compute_box_stats(&lat_decl, &state);
    assert_eq!(stats.total(), 100);
    assert_eq!(stats.box1, 99);
    assert_eq!(stats.box3, 1);

    // Sélection sans doublon de 10 questions
    let mut rng = StdRng::seed_from_u64(42);
    let round = select_round_questions_with_rng(&lat_decl, 10, &state, &mut rng);
    assert_eq!(round.len(), 10);
    let unique_ids: std::collections::HashSet<_> = round.iter().map(|e| &e.id).collect();
    assert_eq!(unique_ids.len(), 10);

    // Vérification du biais probabiliste (Boîte 1 poids 5 vs Boîte 5 poids 1 -> ~83.33%)
    let two_items = lat_decl[0..2].to_vec();
    let mut custom_state = LeitnerState::new();
    custom_state.insert(two_items[0].id.clone(), 1);
    custom_state.insert(two_items[1].id.clone(), 5);

    let mut box1_picks = 0_usize;
    let iterations = 6_000_usize;
    for _ in 0..iterations {
        let picked = select_round_questions_with_rng(&two_items, 1, &custom_state, &mut rng);
        if picked[0].id == two_items[0].id {
            box1_picks += 1;
        }
    }
    let ratio = box1_picks as f64 / iterations as f64;
    assert!(
        (0.80..=0.87).contains(&ratio),
        "Expected ~0.833 ratio for Box 1 vs Box 5, got {ratio:.4}"
    );
}

#[test]
fn language_aliases_and_labels_resolve_real_corpus_values() {
    assert_eq!(get_language("Latin").unwrap().code, "lat");
    assert_eq!(get_language("Ancient Greek").unwrap().code, "grc");
    assert_eq!(get_language("French").unwrap().code, "fra");
    assert_eq!(get_language("fra").unwrap().code, "fra");
    assert_eq!(get_language_label("grc"), "📜 Lingua Graeca Antiqua");
    assert_eq!(get_language_label("Ancient Greek"), "📜 Lingua Graeca Antiqua");
}

#[test]
fn existing_sqlite_database_db_loads_without_data_loss() {
    let root = workspace_root();
    let real_db = root.join("database.db");
    assert!(real_db.exists(), "database.db should exist in workspace root");

    // Travailler sur une copie temporaire de database.db pour ne jamais altérer l'original
    let tmp = TempDir::new().unwrap();
    let db_copy = tmp.path().join("database_copy.db");
    fs::copy(&real_db, &db_copy).unwrap();

    let storage = SqliteStorage::open(&db_copy).expect("open existing database.db copy");
    let summaries = storage.list_texts().expect("list texts from database.db");
    assert!(
        summaries.len() >= 3,
        "Expected at least 3 texts in database.db, got {}",
        summaries.len()
    );

    // Vérifier le texte grec polytonique "Ἡ κόρη καὶ ἡ κίσσα"
    let greek_doc = storage
        .get_text("870d7ffe-84fa-4129-bcb8-66bf8d5e61a6")
        .expect("query greek text")
        .expect("greek text must exist");
    assert_eq!(greek_doc.title, "Ἡ κόρη καὶ ἡ κίσσα");
    assert!(greek_doc.has_interlinear);
    assert!(!greek_doc.content.is_empty());
    assert_eq!(greek_doc.content[0].tokens[0].w, "Ἦν");
    assert_eq!(greek_doc.content[0].tokens[0].t.as_deref(), Some("erat"));

    // Vérifier le planner existant
    let planner = storage.get_planner().expect("load planner from database.db");
    assert_eq!(planner.schedule.len(), 7);
    assert_eq!(planner.daily_always, vec!["lat", "grc"]);
}

#[test]
fn dual_storage_bootstraps_seed_and_scans_data_texts_cleanly() {
    let root = workspace_root();
    let seed_file = root.join("De_Oratore_1.json");
    let real_data_dir = root.join("data");

    let tmp = TempDir::new().unwrap();
    let db_path = tmp.path().join("fresh.db");
    let data_dir = tmp.path().join("data");

    let dual = DualStorage::open(&db_path, &data_dir).expect("open DualStorage");
    assert_eq!(dual.active_mode(), ActiveStorageMode::Sqlite);

    let report = dual
        .bootstrap(Some(&seed_file), Some(&real_data_dir))
        .expect("bootstrap from seed + data dir");

    assert!(report.seeded_default_text);
    // data/texts contient cicero-de-oratore-1 (déjà seedé) + Ennius + conte grec = 2 nouveaux importés,
    // tandis que data/exercises/*.json doit être ignoré !
    assert_eq!(report.imported_from_scan, 2);
    assert_eq!(dual.list_texts().unwrap().len(), 3);
}

#[test]
fn dual_storage_falls_back_to_json_when_sqlite_path_is_unavailable() {
    let tmp = TempDir::new().unwrap();
    // Passer un répertoire existant comme chemin de fichier SQLite force l'échec d'ouverture SQLite
    let invalid_db_path = tmp.path().join("not_a_file_dir");
    fs::create_dir_all(&invalid_db_path).unwrap();
    let data_dir = tmp.path().join("json_store");

    let dual = DualStorage::open(&invalid_db_path, &data_dir).expect("open DualStorage in fallback");
    assert_eq!(dual.active_mode(), ActiveStorageMode::JsonFallback);

    // Tester CRUD complet sur TextDocument en mode JSON Fallback
    let doc = create_document_from_raw(
        "Fabula Lupus et Agnus",
        "Phaedrus",
        "lat",
        "fra",
        "Ad rivum eundem lupus et agnus venerant\nsiti compulsi.\n\nSuperior stabat lupus ·",
    )
    .unwrap();
    assert_eq!(doc.content.len(), 2);
    assert_eq!(doc.word_count, 13);
    assert!(is_pure_punctuation("·"));
    assert!(!is_pure_punctuation("lupus,"));

    dual.save_text(&doc).unwrap();
    let loaded = dual.get_text(&doc.id).unwrap().expect("loaded from JSON");
    assert_eq!(loaded.title, "Fabula Lupus et Agnus");
    assert!(reconstruct_raw_text(&loaded.content).contains("Superior stabat lupus"));

    let updated = dual
        .update_text_meta(&doc.id, Some("Lupus et Agnus (I, 1)"), None)
        .unwrap();
    assert_eq!(updated.title, "Lupus et Agnus (I, 1)");

    // Tester fusion de 2 textes
    let doc2 = create_document_from_raw("Pars Secunda", "Phaedrus", "lat", "fra", "Tunc fauce improba.").unwrap();
    dual.save_text(&doc2).unwrap();
    let merged = merge_documents(&[updated.clone(), doc2.clone()], Some("Fabulae Phaedri"), None).unwrap();
    assert_eq!(merged.content.len(), 3);
    assert_eq!(merged.word_count, 16);

    // Tester Planner & Leitner en mode JSON Fallback
    let mut planner = dual.get_planner().unwrap();
    planner.toggle_day(DayId::Monday);
    dual.save_planner(&planner).unwrap();
    assert_eq!(dual.get_planner().unwrap().completed_days_count(), 1);

    dual.set_leitner_box("lat-decl-1", 4).unwrap();
    assert_eq!(dual.get_leitner_state().unwrap().get("lat-decl-1"), Some(&4));

    assert!(dual.delete_text(&doc.id).unwrap());
    assert!(dual.get_text(&doc.id).unwrap().is_none());
}
