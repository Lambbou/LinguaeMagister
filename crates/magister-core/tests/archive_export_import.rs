use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

use magister_core::text_ops::create_document_from_raw;
use magister_core::{
    ensure_zip_extension, export_all_texts_to_zip, export_texts_to_zip, import_texts_from_zip,
    inspect_text_archive, parse_documents_from_zip_bytes, ArchiveConflictPolicy, DualStorage,
    StorageBackend,
};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn partial_and_full_export_roundtrip_preserves_glosses_and_polytonic_greek() {
    let root = workspace_root();
    let seed_file = root.join("De_Oratore_1.json");
    let real_data_dir = root.join("data");

    let src_tmp = TempDir::new().unwrap();
    let src_storage =
        DualStorage::open(src_tmp.path().join("src.db"), src_tmp.path().join("data")).unwrap();
    src_storage
        .bootstrap(Some(&seed_file), Some(&real_data_dir))
        .unwrap();

    let all_src = src_storage.list_texts().unwrap();
    let total_src = all_src.len();
    assert!(total_src >= 3, "Expected at least 3 texts in corpus, got {total_src}");

    // 1. Export partiel (2 textes sélectionnés sur 3, sans extension .zip explicite)
    let selected_ids = vec![
        "cicero-de-oratore-1".to_string(),
        "870d7ffe-84fa-4129-bcb8-66bf8d5e61a6".to_string(),
    ];
    let out_dir = TempDir::new().unwrap();
    let partial_dest = out_dir.path().join("selection_partielle");
    assert_eq!(
        ensure_zip_extension(&partial_dest),
        out_dir.path().join("selection_partielle.zip")
    );

    let export_report =
        export_texts_to_zip(&src_storage, &selected_ids, &partial_dest).expect("partial export");
    assert_eq!(export_report.exported_count, 2);
    assert!(export_report.archive_path.exists());
    assert!(export_report.archive_size_bytes > 100);
    assert_eq!(
        export_report.archive_path.extension().and_then(|e| e.to_str()),
        Some("zip")
    );

    // 2. Inspection préalable de l'archive partielle
    let inspection = inspect_text_archive(&export_report.archive_path).expect("inspect zip");
    assert_eq!(inspection.summaries.len(), 2);
    assert!(inspection
        .summaries
        .iter()
        .any(|s| s.title == "Ἡ κόρη καὶ ἡ κίσσα" && s.has_interlinear));

    // 3. Importation dans une nouvelle base vierge
    let dst_tmp = TempDir::new().unwrap();
    let dst_storage =
        DualStorage::open(dst_tmp.path().join("dst.db"), dst_tmp.path().join("data")).unwrap();
    let import_report = import_texts_from_zip(
        &dst_storage,
        &export_report.archive_path,
        ArchiveConflictPolicy::Overwrite,
    )
    .expect("import partial zip");

    assert_eq!(import_report.imported_new, 2);
    assert_eq!(import_report.overwritten, 0);
    assert_eq!(import_report.skipped_existing, 0);
    assert_eq!(dst_storage.list_texts().unwrap().len(), 2);

    // Vérifier l'intégrité mot à mot du texte grec polytonique et de ses gloses interlinéaires
    let orig_greek = src_storage
        .get_text("870d7ffe-84fa-4129-bcb8-66bf8d5e61a6")
        .unwrap()
        .unwrap();
    let imp_greek = dst_storage
        .get_text("870d7ffe-84fa-4129-bcb8-66bf8d5e61a6")
        .unwrap()
        .unwrap();
    let mut orig_greek_cmp = orig_greek;
    let mut imp_greek_cmp = imp_greek;
    orig_greek_cmp.sort_order = None;
    imp_greek_cmp.sort_order = None;
    assert_eq!(orig_greek_cmp, imp_greek_cmp);

    // 4. Export complet de tous les textes et réimport avec politique SkipExisting puis Overwrite
    let full_zip = out_dir.path().join("tota_bibliotheca.zip");
    let full_export = export_all_texts_to_zip(&src_storage, &full_zip).expect("full export");
    assert_eq!(full_export.exported_count, total_src);

    // Modifier localement le titre de Cicéron dans dst_storage pour tester SkipExisting vs Overwrite
    dst_storage
        .update_text_meta("cicero-de-oratore-1", Some("Titulus Localis Mutatus"), None)
        .unwrap();

    // 4a. SkipExisting : importe uniquement les textes manquants sans écraser Cicéron ni le conte grec
    let skip_report = import_texts_from_zip(
        &dst_storage,
        &full_zip,
        ArchiveConflictPolicy::SkipExisting,
    )
    .expect("import with SkipExisting");
    assert_eq!(skip_report.imported_new, total_src - 2);
    assert_eq!(skip_report.overwritten, 0);
    assert_eq!(skip_report.skipped_existing, 2);
    assert_eq!(dst_storage.list_texts().unwrap().len(), total_src);
    assert_eq!(
        dst_storage
            .get_text("cicero-de-oratore-1")
            .unwrap()
            .unwrap()
            .title,
        "Titulus Localis Mutatus"
    );

    // 4b. Overwrite : restaure le titre original de Cicéron depuis l'archive
    let overwrite_report =
        import_texts_from_zip(&dst_storage, &full_zip, ArchiveConflictPolicy::Overwrite)
            .expect("import with Overwrite");
    assert_eq!(overwrite_report.imported_new, 0);
    assert_eq!(overwrite_report.overwritten, total_src);
    assert_eq!(overwrite_report.skipped_existing, 0);
    assert_ne!(
        dst_storage
            .get_text("cicero-de-oratore-1")
            .unwrap()
            .unwrap()
            .title,
        "Titulus Localis Mutatus"
    );
}

#[test]
fn archive_rejects_corrupted_crc_and_empty_inputs_cleanly() {
    let tmp = TempDir::new().unwrap();
    let storage = DualStorage::open(tmp.path().join("db.sqlite"), tmp.path().join("data")).unwrap();

    let doc = create_document_from_raw(
        "Epistula ad Lucilium",
        "Seneca",
        "lat",
        "fra",
        "Ita fac, mi Lucili : vindica te tibi.",
    )
    .unwrap();
    storage.save_text(&doc).unwrap();

    // Aucune sélection -> erreur de validation
    assert!(export_texts_to_zip(&storage, &[], tmp.path().join("empty.zip")).is_err());

    let zip_path = tmp.path().join("seneca.zip");
    export_all_texts_to_zip(&storage, &zip_path).unwrap();

    // Altérer un octet dans les données compressées pour déclencher une erreur d'intégrité / décompression
    let mut raw_bytes = fs::read(&zip_path).unwrap();
    assert_eq!(&raw_bytes[0..4], b"PK\x03\x04");
    // Corrompre le champ CRC-32 dans le Central Directory et le Local Header
    let eocd_offset = raw_bytes.len() - 22;
    let cd_offset = u32::from_le_bytes([
        raw_bytes[eocd_offset + 16],
        raw_bytes[eocd_offset + 17],
        raw_bytes[eocd_offset + 18],
        raw_bytes[eocd_offset + 19],
    ]) as usize;
    raw_bytes[cd_offset + 16] ^= 0xFF;
    raw_bytes[14] ^= 0xFF;

    let err = parse_documents_from_zip_bytes(&raw_bytes).unwrap_err();
    assert!(
        err.to_string().contains("CRC-32"),
        "Expected CRC-32 validation error, got: {err}"
    );
}

#[test]
fn exported_zip_is_standard_pkzip_and_imports_external_stored_and_nested_archives() {
    use std::process::Command;

    let tmp = TempDir::new().unwrap();
    let storage = DualStorage::open(tmp.path().join("db.sqlite"), tmp.path().join("data")).unwrap();

    let doc1 = create_document_from_raw(
        "Carmen V",
        "Catullus",
        "lat",
        "fra",
        "Vivamus, mea Lesbia, atque amemus.",
    )
    .unwrap();
    storage.save_text(&doc1).unwrap();

    let exported_zip = tmp.path().join("catullus_export.zip");
    export_all_texts_to_zip(&storage, &exported_zip).unwrap();

    // Si python3 est disponible sur l'environnement de test, vérifier l'interopérabilité bidirectionnelle PKZIP
    if let Ok(status) = Command::new("python3")
        .arg("-c")
        .arg(
            "import sys, zipfile, json
exp_path, ext_path = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(exp_path, 'r') as zf:
    assert zf.testzip() is None, 'CRC check in Python zipfile failed'
    names = zf.namelist()
    assert len(names) == 1 and names[0].endswith('.json')
    payload = json.loads(zf.read(names[0]).decode('utf-8'))
    assert payload['title'] == 'Carmen V'

# Créer une archive externe avec sous-dossiers, méthode STORED + DEFLATED, et entrée __MACOSX à ignorer
with zipfile.ZipFile(ext_path, 'w') as zf:
    zf.writestr('__MACOSX/._hidden.json', b'not json', compress_type=zipfile.ZIP_STORED)
    zf.writestr('manifest.json', json.dumps({'exporter': 'external'}), compress_type=zipfile.ZIP_STORED)
    zf.writestr('corpus/horatius.json', json.dumps({
        'id': 'horatius-carm-1-11',
        'title': 'Carpe Diem (I, 11)',
        'author': 'Horatius',
        'sourceLanguage': 'lat',
        'targetLanguage': 'fra',
        'hasInterlinear': False,
        'wordCount': 2,
        'content': [{'type': 'paragraph', 'tokens': [{'w': 'Carpe'}, {'w': 'diem.'}]}]
    }), compress_type=zipfile.ZIP_STORED)
",
        )
        .arg(&exported_zip)
        .arg(tmp.path().join("external_created.zip"))
        .status()
    {
        assert!(status.success(), "Python zipfile interoperability script failed");

        let dst_storage =
            DualStorage::open(tmp.path().join("dst.sqlite"), tmp.path().join("dst_data")).unwrap();
        let rep = import_texts_from_zip(
            &dst_storage,
            tmp.path().join("external_created.zip"),
            ArchiveConflictPolicy::Overwrite,
        )
        .expect("import external zip with subdirectories and STORED compression");
        assert_eq!(rep.imported_new, 1);
        let horace = dst_storage
            .get_text("horatius-carm-1-11")
            .unwrap()
            .expect("Horace text imported");
        assert_eq!(horace.title, "Carpe Diem (I, 11)");
        assert_eq!(horace.word_count, 2);
    }
}

#[test]
fn archive_export_and_import_preserve_folders_relative_order_and_conflict_policies() {
    let src_tmp = TempDir::new().unwrap();
    let src = DualStorage::open(src_tmp.path().join("src.db"), src_tmp.path().join("data")).unwrap();

    let f_ath = src.create_folder("Athenaze").unwrap();
    let f_log = src.create_folder("Logos").unwrap();

    let mut d1 = create_document_from_raw("Caput I", "Balme", "grc", "fra", "Ὁ Δικαιόπολις.").unwrap();
    d1.id = "ath-1".to_string();
    let mut d2 = create_document_from_raw("Caput II", "Balme", "grc", "fra", "Χαῖρε.").unwrap();
    d2.id = "ath-2".to_string();
    let mut d3 = create_document_from_raw("Logos I", "Anon", "grc", "fra", "Λόγος.").unwrap();
    d3.id = "log-1".to_string();
    let mut d_root = create_document_from_raw("Liber Solus", "Anon", "lat", "fra", "Salve.").unwrap();
    d_root.id = "root-1".to_string();

    for d in [&d1, &d2, &d3, &d_root] {
        src.save_text(d).unwrap();
    }
    // Mettre ath-2 AVANT ath-1 dans Athenaze pour vérifier la conservation de l'ordre relatif
    src.move_text_to_folder("ath-2", Some(&f_ath.id), Some(0)).unwrap();
    src.move_text_to_folder("ath-1", Some(&f_ath.id), Some(1)).unwrap();
    src.move_text_to_folder("log-1", Some(&f_log.id), Some(0)).unwrap();

    let out_dir = TempDir::new().unwrap();
    let zip_path = out_dir.path().join("corpus_avec_dossiers.zip");
    let exp = export_all_texts_to_zip(&src, &zip_path).unwrap();
    assert_eq!(exp.exported_count, 4);

    // 1. Inspection préalable : vérifie `detected_folders` et `folder_by_id`
    let inspection = inspect_text_archive(&zip_path).unwrap();
    assert_eq!(inspection.detected_folders, vec!["Athenaze", "Logos"]);
    assert_eq!(
        inspection.folder_by_id.get("ath-1").map(String::as_str),
        Some("Athenaze")
    );
    assert_eq!(
        inspection.folder_by_id.get("log-1").map(String::as_str),
        Some("Logos")
    );
    assert!(!inspection.folder_by_id.contains_key("root-1"));

    // 2. Import dans une base où "athenaze" (casse différente) existe déjà
    let dst_tmp = TempDir::new().unwrap();
    let dst = DualStorage::open(dst_tmp.path().join("dst.db"), dst_tmp.path().join("data")).unwrap();
    let existing_ath = dst.create_folder("athenaze").unwrap();

    // Insérer ath-1 déjà présent à la racine pour tester SkipExisting vs Overwrite
    dst.save_text(&d1).unwrap();

    let rep_skip =
        import_texts_from_zip(&dst, &zip_path, ArchiveConflictPolicy::SkipExisting).unwrap();
    assert_eq!(rep_skip.imported_new, 3);
    assert_eq!(rep_skip.skipped_existing, 1);
    assert_eq!(rep_skip.created_folders, 1);
    assert_eq!(rep_skip.created_folder_names, vec!["Logos"]);
    // ath-1 a été ignoré : reste à la racine
    assert!(dst.get_text("ath-1").unwrap().unwrap().folder_id.is_none());
    // ath-2 a réutilisé le dossier "athenaze" existant (pas de doublon)
    assert_eq!(
        dst.get_text("ath-2").unwrap().unwrap().folder_id.as_deref(),
        Some(existing_ath.id.as_str())
    );
    assert_eq!(dst.list_folders().unwrap().len(), 2);

    // 3. Overwrite : ath-1 est déplacé dans "athenaze"
    let rep_ow =
        import_texts_from_zip(&dst, &zip_path, ArchiveConflictPolicy::Overwrite).unwrap();
    assert_eq!(rep_ow.overwritten, 4);
    assert_eq!(rep_ow.created_folders, 0);
    assert_eq!(
        dst.get_text("ath-1").unwrap().unwrap().folder_id.as_deref(),
        Some(existing_ath.id.as_str())
    );

    // 4. Import vierge : recrée les 2 dossiers et préserve l'ordre [ath-2, ath-1]
    let fresh_tmp = TempDir::new().unwrap();
    let fresh =
        DualStorage::open(fresh_tmp.path().join("fresh.db"), fresh_tmp.path().join("data"))
            .unwrap();
    let rep_fresh =
        import_texts_from_zip(&fresh, &zip_path, ArchiveConflictPolicy::Overwrite).unwrap();
    assert_eq!(rep_fresh.imported_new, 4);
    assert_eq!(rep_fresh.created_folders, 2);
    let fresh_ath = fresh
        .list_folders()
        .unwrap()
        .into_iter()
        .find(|f| f.name == "Athenaze")
        .unwrap();
    let ath_order: Vec<String> = fresh
        .list_texts()
        .unwrap()
        .into_iter()
        .filter(|t| t.folder_id.as_deref() == Some(fresh_ath.id.as_str()))
        .map(|t| t.id)
        .collect();
    assert_eq!(ath_order, vec!["ath-2", "ath-1"]);
}

