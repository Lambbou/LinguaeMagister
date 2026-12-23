use std::fs;

use tempfile::TempDir;

use magister_core::storage::json_fs::JsonFileStorage;
use magister_core::storage::sqlite::SqliteStorage;
use magister_core::text_ops::{adjusted_insert_index, create_document_from_raw};
use magister_core::{
    build_library_tree, ActiveStorageMode, DualStorage, LibraryEntryId, StorageBackend,
    TextDocument, TopLevelEntry,
};

fn make_doc(id: &str, title: &str, raw: &str) -> TextDocument {
    let mut doc = create_document_from_raw(title, "Auctor", "lat", "fra", raw).unwrap();
    doc.id = id.to_string();
    doc
}

fn run_folder_matrix(storage: &dyn StorageBackend) {
    // 1. Textes initiaux à la racine
    let d1 = make_doc("doc-1", "Primus", "Salve Roma.");
    let d2 = make_doc("doc-2", "Secundus", "Ave Caesar.");
    let d3 = make_doc("doc-3", "Tertius", "Vale frater.");
    let d4 = make_doc("doc-4", "Quartus", "Carpe diem.");
    storage.save_text(&d1).unwrap();
    storage.save_text(&d2).unwrap();
    storage.save_text(&d3).unwrap();
    storage.save_text(&d4).unwrap();

    // 2. Création et renommage de dossiers
    let mut f_athenaze = storage.create_folder("Athenaze").unwrap();
    let f_logos = storage.create_folder("Logos").unwrap();
    let f_cicero = storage.create_folder("Cicero").unwrap();
    assert_eq!(storage.list_folders().unwrap().len(), 3);

    f_athenaze = storage
        .rename_folder(&f_athenaze.id, "Athenaze I-V")
        .unwrap();
    assert_eq!(f_athenaze.name, "Athenaze I-V");

    // 3. Déplacements de textes (racine -> dossier, avec index explicite)
    storage
        .move_text_to_folder("doc-1", Some(&f_athenaze.id), None)
        .unwrap();
    storage
        .move_text_to_folder("doc-2", Some(&f_athenaze.id), Some(0))
        .unwrap();
    storage
        .move_text_to_folder("doc-3", Some(&f_logos.id), None)
        .unwrap();

    let folders = storage.list_folders().unwrap();
    let texts = storage.list_texts().unwrap();
    let tree = build_library_tree(&folders, &texts);
    let athenaze_children: Vec<&str> = tree
        .iter()
        .find_map(|e| match e {
            TopLevelEntry::Folder { folder, texts } if folder.id == f_athenaze.id => {
                Some(texts.iter().map(|t| t.id.as_str()).collect())
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(athenaze_children, vec!["doc-2", "doc-1"]);

    // Vérifier que get_text retourne bien le nom du dossier courant
    let loaded_d1 = storage.get_text("doc-1").unwrap().unwrap();
    assert_eq!(loaded_d1.folder_id.as_deref(), Some(f_athenaze.id.as_str()));
    assert_eq!(loaded_d1.folder.as_deref(), Some("Athenaze I-V"));

    // 4. Réordonnancement interne d'un dossier
    storage
        .reorder_folder_texts(&f_athenaze.id, &["doc-1".to_string(), "doc-2".to_string()])
        .unwrap();
    let folders = storage.list_folders().unwrap();
    let texts = storage.list_texts().unwrap();
    let tree = build_library_tree(&folders, &texts);
    let reordered_children: Vec<&str> = tree
        .iter()
        .find_map(|e| match e {
            TopLevelEntry::Folder { folder, texts } if folder.id == f_athenaze.id => {
                Some(texts.iter().map(|t| t.id.as_str()).collect())
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(reordered_children, vec!["doc-1", "doc-2"]);

    // 5. Réordonnancement mixte dossiers + textes au plus haut niveau
    let desired_top = vec![
        LibraryEntryId::Folder(f_cicero.id.clone()),
        LibraryEntryId::Text("doc-4".to_string()),
        LibraryEntryId::Folder(f_athenaze.id.clone()),
        LibraryEntryId::Folder(f_logos.id.clone()),
    ];
    storage.reorder_top_level(&desired_top).unwrap();
    let folders = storage.list_folders().unwrap();
    let texts = storage.list_texts().unwrap();
    let tree = build_library_tree(&folders, &texts);
    let got_top: Vec<LibraryEntryId> = tree
        .iter()
        .map(|e| match e {
            TopLevelEntry::Folder { folder, .. } => LibraryEntryId::Folder(folder.id.clone()),
            TopLevelEntry::Text(t) => LibraryEntryId::Text(t.id.clone()),
        })
        .collect();
    assert_eq!(got_top, desired_top);

    // 6. Changement de dossier : dossier A -> dossier B, puis dossier -> racine
    storage
        .move_text_to_folder("doc-2", Some(&f_cicero.id), None)
        .unwrap();
    assert_eq!(
        storage.get_text("doc-2").unwrap().unwrap().folder.as_deref(),
        Some("Cicero")
    );
    storage
        .move_text_to_folder("doc-2", Some(&f_athenaze.id), Some(1))
        .unwrap();

    // 7. Fusion de 3 dossiers avec nom personnalisé
    let merged = storage
        .merge_folders(
            &[f_athenaze.id.clone(), f_logos.id.clone(), f_cicero.id.clone()],
            Some("Corpus Antiquum"),
        )
        .unwrap();
    assert_eq!(merged.id, f_athenaze.id);
    assert_eq!(merged.name, "Corpus Antiquum");
    assert_eq!(storage.list_folders().unwrap().len(), 1);
    let folders = storage.list_folders().unwrap();
    let texts = storage.list_texts().unwrap();
    let tree = build_library_tree(&folders, &texts);
    let merged_children: Vec<&str> = tree
        .iter()
        .find_map(|e| match e {
            TopLevelEntry::Folder { folder, texts } if folder.id == merged.id => {
                Some(texts.iter().map(|t| t.id.as_str()).collect())
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(merged_children, vec!["doc-1", "doc-2", "doc-3"]);

    // 8. Suppression sûre d'un dossier : les textes survivent à la racine à la place du dossier
    let top_with_folder = vec![
        LibraryEntryId::Text("doc-4".to_string()),
        LibraryEntryId::Folder(merged.id.clone()),
    ];
    storage.reorder_top_level(&top_with_folder).unwrap();
    assert!(storage.delete_folder(&merged.id).unwrap());
    assert!(!storage.delete_folder(&merged.id).unwrap());
    assert!(storage.list_folders().unwrap().is_empty());

    let texts_after = storage.list_texts().unwrap();
    let ids_after: Vec<&str> = texts_after.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids_after, vec!["doc-4", "doc-1", "doc-2", "doc-3"]);
    assert!(texts_after.iter().all(|t| t.folder_id.is_none()));
}

#[test]
fn folders_and_ordering_matrix_passes_on_sqlite_json_and_dual() {
    // SQLite en mémoire
    let sqlite = SqliteStorage::open_in_memory().unwrap();
    run_folder_matrix(&sqlite);

    // JsonFileStorage
    let tmp_json = TempDir::new().unwrap();
    let json_fs = JsonFileStorage::new(tmp_json.path()).unwrap();
    run_folder_matrix(&json_fs);

    // DualStorage (SQLite) + persistance après réouverture
    let tmp_dual = TempDir::new().unwrap();
    let db_path = tmp_dual.path().join("lib.db");
    let json_dir = tmp_dual.path().join("json_backup");
    {
        let dual = DualStorage::open(&db_path, &json_dir).unwrap();
        assert_eq!(dual.active_mode(), ActiveStorageMode::Sqlite);
        run_folder_matrix(&dual);
    }
    let reopened = DualStorage::open(&db_path, &json_dir).unwrap();
    assert_eq!(reopened.list_texts().unwrap().len(), 4);
}

#[test]
fn json_import_resolves_or_creates_folders_case_insensitively_and_supports_aliases() {
    let sqlite = SqliteStorage::open_in_memory().unwrap();
    run_json_import_cases(&sqlite);

    let tmp_json = TempDir::new().unwrap();
    let json_fs = JsonFileStorage::new(tmp_json.path()).unwrap();
    run_json_import_cases(&json_fs);
}

fn run_json_import_cases(storage: &dyn StorageBackend) {
    // 1. JSON avec "folder" inexistant -> création automatique
    let raw1 = r#"{
        "id": "ath-1",
        "title": "Athenaze Capitulum I",
        "author": "Balme",
        "sourceLanguage": "grc",
        "targetLanguage": "fra",
        "folder": "Athenaze",
        "content": [{ "type": "paragraph", "tokens": [{ "w": "Ὁ", "t": "le" }, { "w": "Δικαιόπολις" }] }]
    }"#;
    let doc1: TextDocument = serde_json::from_str(raw1).unwrap();
    let saved1 = storage.import_text_document(&doc1).unwrap();
    assert_eq!(saved1.folder.as_deref(), Some("Athenaze"));
    assert_eq!(storage.list_folders().unwrap().len(), 1);
    let fid = saved1.folder_id.clone().unwrap();

    // 2. Second JSON avec casse différente -> réutilisation sans doublon
    let raw2 = r#"{
        "id": "ath-2",
        "title": "Athenaze Capitulum II",
        "author": "Balme",
        "sourceLanguage": "grc",
        "targetLanguage": "fra",
        "folder": "  athenaze  ",
        "content": [{ "type": "paragraph", "tokens": [{ "w": "Χαῖρε" }] }]
    }"#;
    let doc2: TextDocument = serde_json::from_str(raw2).unwrap();
    let saved2 = storage.import_text_document(&doc2).unwrap();
    assert_eq!(storage.list_folders().unwrap().len(), 1);
    assert_eq!(saved2.folder_id.as_deref(), Some(fid.as_str()));

    // 3. Alias "folderName" et "dossier"
    let raw3 = r#"{
        "id": "log-1",
        "title": "Logos 1",
        "sourceLanguage": "grc",
        "folderName": "Logos",
        "content": [{ "type": "paragraph", "tokens": [{ "w": "Λόγος" }] }]
    }"#;
    let saved3 = storage
        .import_text_document(&serde_json::from_str(raw3).unwrap())
        .unwrap();
    assert_eq!(saved3.folder.as_deref(), Some("Logos"));

    let raw4 = r#"{
        "id": "log-2",
        "title": "Logos 2",
        "sourceLanguage": "grc",
        "dossier": "logos",
        "content": [{ "type": "paragraph", "tokens": [{ "w": "Μῦθος" }] }]
    }"#;
    let saved4 = storage
        .import_text_document(&serde_json::from_str(raw4).unwrap())
        .unwrap();
    assert_eq!(saved4.folder_id, saved3.folder_id);
    assert_eq!(storage.list_folders().unwrap().len(), 2);

    // 4. JSON sans dossier -> racine
    let raw5 = r#"{
        "id": "root-1",
        "title": "Liber Solus",
        "sourceLanguage": "lat",
        "content": [{ "type": "paragraph", "tokens": [{ "w": "Salve" }] }]
    }"#;
    let saved5 = storage
        .import_text_document(&serde_json::from_str(raw5).unwrap())
        .unwrap();
    assert!(saved5.folder_id.is_none());
    assert!(saved5.folder.is_none());
}

#[test]
fn bootstrap_scan_auto_creates_folders_from_json_files() {
    let tmp = TempDir::new().unwrap();
    let scan_dir = tmp.path().join("data").join("texts");
    fs::create_dir_all(&scan_dir).unwrap();
    fs::write(
        scan_dir.join("ch1.json"),
        r#"{
            "id": "scan-1",
            "title": "Caput I",
            "sourceLanguage": "lat",
            "folder": "Familia Romana",
            "content": [{ "type": "paragraph", "tokens": [{ "w": "Roma" }] }]
        }"#,
    )
    .unwrap();
    fs::write(
        scan_dir.join("ch2.json"),
        r#"{
            "id": "scan-2",
            "title": "Caput II",
            "sourceLanguage": "lat",
            "folder": "familia romana",
            "content": [{ "type": "paragraph", "tokens": [{ "w": "Iulius" }] }]
        }"#,
    )
    .unwrap();

    let dual = DualStorage::open(tmp.path().join("db.sqlite"), tmp.path().join("fallback")).unwrap();
    let report = dual.bootstrap(None, Some(&scan_dir)).unwrap();
    assert_eq!(report.imported_from_scan, 2);
    let folders = dual.list_folders().unwrap();
    assert_eq!(folders.len(), 1);
    assert_eq!(folders[0].name, "Familia Romana");
    let texts = dual.list_texts().unwrap();
    assert_eq!(texts.len(), 2);
    assert!(texts
        .iter()
        .all(|t| t.folder_id.as_deref() == Some(folders[0].id.as_str())));
}

#[test]
fn adjusted_insert_index_handles_noops_and_direction() {
    assert_eq!(adjusted_insert_index(1, 1, 4), None);
    assert_eq!(adjusted_insert_index(1, 2, 4), None);
    assert_eq!(adjusted_insert_index(0, 3, 4), Some(2));
    assert_eq!(adjusted_insert_index(0, 4, 4), Some(3));
    assert_eq!(adjusted_insert_index(3, 0, 4), Some(0));
    assert_eq!(adjusted_insert_index(2, 1, 4), Some(1));
    assert_eq!(adjusted_insert_index(0, 0, 0), None);
}
