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
use magister_core::roman_calendar::{
    auc_to_civil_year, build_month_days, civil_to_auc_year, current_local_date,
    date_from_unix_secs, format_civil_year_latin, is_leap_year, months_for_era, to_roman_numeral,
    CalendarEra, CivilDate, RomanDayKind, SeasonalTheme,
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
    // Compter dynamiquement les fichiers .json présents dans data/texts (tout en vérifiant que data/exercises/*.json est ignoré)
    let expected_total = fs::read_dir(real_data_dir.join("texts"))
        .unwrap()
        .flatten()
        .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("json"))
        .count();
    assert!(expected_total >= 3);
    assert_eq!(report.imported_from_scan, expected_total - 1);
    assert_eq!(dual.list_texts().unwrap().len(), expected_total);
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

#[test]
fn roman_calendar_models_all_four_eras_inclusive_counting_auc_and_bis_sextum() {
    // 1. Correspondance Varronienne AUC <-> Grégorien / Julien (sans an 0)
    assert_eq!(auc_to_civil_year(1), (753, false));
    assert_eq!(format_civil_year_latin(1), "753 a.Chr.n.");
    assert_eq!(auc_to_civil_year(710), (44, false));
    assert_eq!(auc_to_civil_year(753), (1, false));
    assert_eq!(auc_to_civil_year(754), (1, true));
    assert_eq!(auc_to_civil_year(2779), (2026, true));
    assert_eq!(format_civil_year_latin(2779), "2026 p.Chr.n.");
    assert_eq!(civil_to_auc_year(753, false), 1);
    assert_eq!(civil_to_auc_year(44, false), 710);
    assert_eq!(civil_to_auc_year(2026, true), 2779);
    assert_eq!(to_roman_numeral(2779), "MMDCCLXXIX");

    // 2. Ère I — Calendrier archaïque de Romulus : 10 mois = 304 jours (Martius -> December)
    let romulean = months_for_era(CalendarEra::ArchaicRomulean, 1);
    assert_eq!(romulean.len(), 10);
    assert_eq!(romulean[0].name_nominative, "Martius");
    assert_eq!(romulean[9].name_nominative, "December");
    let romulean_total: u32 = romulean.iter().map(|m| u32::from(m.days)).sum();
    assert_eq!(romulean_total, 304);

    // 3. Ère II — Calendrier républicain de Numa : 12 mois = 355 jours ; Novembre a 29 jours
    let republican = months_for_era(CalendarEra::RepublicanNuma, 691);
    assert_eq!(republican.len(), 12);
    let rep_total: u32 = republican.iter().map(|m| u32::from(m.days)).sum();
    assert_eq!(rep_total, 355);
    // En Novembre républicain (29 jours) :
    // - le 28 novembre est `ante diem tertium Kalendas Decembres` (28, 29, 1er déc. = 3 jours inclusifs),
    // - et le 29 novembre est `pridie Kalendas Decembres`.
    let rep_nov_days = build_month_days(CalendarEra::RepublicanNuma, 691, 10);
    assert_eq!(rep_nov_days.len(), 29);
    assert_eq!(rep_nov_days[27].day_of_month, 28);
    assert_eq!(rep_nov_days[27].kind, RomanDayKind::AnteDiemKalendas(3));
    assert_eq!(
        rep_nov_days[27].latin_date_formula,
        "ante diem tertium Kalendas Decembres"
    );
    assert_eq!(rep_nov_days[28].day_of_month, 29);
    assert_eq!(rep_nov_days[28].kind, RomanDayKind::PridieKalendas);
    assert_eq!(rep_nov_days[28].latin_date_formula, "pridie Kalendas Decembres");

    // 4. Ère III — Réforme de Jules César (710 a.U.c. = 44 a.Chr.n.) : Iulius + Sextilis, Ides de Mars
    let julian = months_for_era(CalendarEra::JulianCaesar, 710);
    assert_eq!(julian[6].name_nominative, "Iulius");
    assert_eq!(julian[7].name_nominative, "Sextilis");
    let mar_44bc = build_month_days(CalendarEra::JulianCaesar, 710, 2);
    let ides_mar = &mar_44bc[14]; // 15 mars
    assert_eq!(ides_mar.day_of_month, 15);
    assert_eq!(ides_mar.kind, RomanDayKind::Idus);
    assert_eq!(ides_mar.latin_date_formula, "Idibus Martiis");
    assert!(ides_mar.hero_sentence_latin.contains("DCCX"));
    assert!(ides_mar.hero_sentence_latin.contains("44 a.Chr.n."));

    // 5. Ère IV — Auguste & époque moderne : 28 novembre 2026 (2779 a.U.c.) = `ante diem quartum Kalendas Decembres`
    let aug_months = months_for_era(CalendarEra::AugustanModern, 2779);
    assert_eq!(aug_months[6].name_nominative, "Iulius");
    assert_eq!(aug_months[7].name_nominative, "Augustus");
    let nov_2026 = build_month_days(CalendarEra::AugustanModern, 2779, 10);
    assert_eq!(nov_2026.len(), 30);
    let nov_28 = &nov_2026[27];
    assert_eq!(nov_28.day_of_month, 28);
    assert_eq!(nov_28.kind, RomanDayKind::AnteDiemKalendas(4));
    assert_eq!(nov_28.latin_date_formula, "ante diem quartum Kalendas Decembres");

    // 6. Année bissextile (2024 p.Chr.n. = 2777 a.U.c.) : Février de 29 jours avec `ante diem bis sextum Kalendas Martias` le 24
    assert!(is_leap_year(CalendarEra::AugustanModern, 2777));
    assert!(!is_leap_year(CalendarEra::AugustanModern, 2779));
    let feb_2024 = build_month_days(CalendarEra::AugustanModern, 2777, 1);
    assert_eq!(feb_2024.len(), 29);
    assert_eq!(feb_2024[23].day_of_month, 24);
    assert_eq!(feb_2024[23].kind, RomanDayKind::BisSextumKalendas);
    assert_eq!(
        feb_2024[23].latin_date_formula,
        "ante diem bis sextum Kalendas Martias"
    );
    assert_eq!(feb_2024[24].day_of_month, 25);
    assert_eq!(feb_2024[24].kind, RomanDayKind::AnteDiemKalendas(6));
}

#[test]
fn local_date_conversion_and_seasonal_themes_work_accurately() {
    // Vérifier la conversion Unix -> CivilDate sur des dates connues
    assert_eq!(date_from_unix_secs(0), CivilDate::new(1970, 1, 1));
    assert_eq!(date_from_unix_secs(1_766_620_800), CivilDate::new(2025, 12, 25)); // 2025-12-25 00:00:00 UTC
    assert_eq!(date_from_unix_secs(1_767_225_600), CivilDate::new(2026, 1, 1));   // 2026-01-01 00:00:00 UTC

    let today = current_local_date();
    assert!(today.year >= 2024);
    assert!((1..=12).contains(&today.month));
    assert!((1..=31).contains(&today.day));

    // Vérifier les thèmes saisonniers
    let dec_16 = CivilDate::new(2026, 12, 16);
    assert_eq!(SeasonalTheme::for_date(dec_16), SeasonalTheme::DecemberHolly);
    assert!(SeasonalTheme::for_date(dec_16).has_window_decoration());
    assert!(SeasonalTheme::for_date(dec_16).greeting_latin().is_none());

    let xmas = CivilDate::new(2026, 12, 25);
    assert_eq!(SeasonalTheme::for_date(xmas), SeasonalTheme::ChristmasDay);
    assert!(SeasonalTheme::for_date(xmas)
        .greeting_latin()
        .unwrap()
        .contains("Natalis Domini"));
    let xmas_essay = SeasonalTheme::for_date(xmas)
        .historical_essay_latin()
        .unwrap();
    assert!(xmas_essay.contains("Saeculis quarto, quinto et sexto"));

    let new_year = CivilDate::new(2027, 1, 1);
    assert_eq!(SeasonalTheme::for_date(new_year), SeasonalTheme::NewYearsDay);
    assert!(SeasonalTheme::for_date(new_year)
        .greeting_latin()
        .unwrap()
        .contains("Annum Novum"));
    let ny_essay = SeasonalTheme::for_date(new_year)
        .historical_essay_latin()
        .unwrap();
    assert!(ny_essay.contains("Primo saeculo"));
    assert!(ny_essay.contains("Iano"));

    assert_eq!(
        SeasonalTheme::for_date(CivilDate::new(2026, 6, 15)),
        SeasonalTheme::None
    );
}
