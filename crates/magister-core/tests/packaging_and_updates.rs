use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use rusqlite::Connection;
use serde_json::json;
use tempfile::TempDir;

use magister_core::paths::{resolve_os_dirs_from_env, AppStorageLayout};
use magister_core::storage::sqlite::{SqliteStorage, CURRENT_SCHEMA_VERSION};
use magister_core::text_ops::create_document_from_raw;
use magister_core::updater::{
    parse_sha256sums, sha256_hex, BytesFuture, SemVer, TargetPlatform, UpdateClient,
    UpdateTransport,
};
use magister_core::{DualStorage, MagisterError, StorageBackend};

#[test]
fn os_standard_data_directories_follow_windows_xdg_and_macos_conventions() {
    // 1. Windows (%APPDATA%)
    let (win_data, win_cfg) = resolve_os_dirs_from_env(
        true,
        false,
        Some(PathBuf::from(r"C:\Users\Cicero\AppData\Roaming")),
        Some(PathBuf::from(r"C:\Users\Cicero")),
        None,
        None,
        None,
    );
    assert_eq!(
        win_data,
        PathBuf::from(r"C:\Users\Cicero\AppData\Roaming").join("LinguaeMagister")
    );
    assert_eq!(win_data, win_cfg);

    // 2. Linux XDG par défaut (~/.local/share & ~/.config)
    let (lin_data, lin_cfg) = resolve_os_dirs_from_env(
        false,
        false,
        None,
        None,
        None,
        None,
        Some(PathBuf::from("/home/erasmus")),
    );
    assert_eq!(
        lin_data,
        PathBuf::from("/home/erasmus")
            .join(".local")
            .join("share")
            .join("linguae-magister")
    );
    assert_eq!(
        lin_cfg,
        PathBuf::from("/home/erasmus")
            .join(".config")
            .join("linguae-magister")
    );

    // 3. Linux avec XDG_DATA_HOME / XDG_CONFIG_HOME personnalisés
    let (xdg_data, xdg_cfg) = resolve_os_dirs_from_env(
        false,
        false,
        None,
        None,
        Some(PathBuf::from("/var/data")),
        Some(PathBuf::from("/etc/xdg-user")),
        Some(PathBuf::from("/home/erasmus")),
    );
    assert_eq!(xdg_data, PathBuf::from("/var/data").join("linguae-magister"));
    assert_eq!(
        xdg_cfg,
        PathBuf::from("/etc/xdg-user").join("linguae-magister")
    );

    // 4. macOS
    let (mac_data, _) = resolve_os_dirs_from_env(
        false,
        true,
        None,
        None,
        None,
        None,
        Some(PathBuf::from("/Users/budaeus")),
    );
    assert_eq!(
        mac_data,
        PathBuf::from("/Users/budaeus")
            .join("Library")
            .join("Application Support")
            .join("LinguaeMagister")
    );
}

#[test]
fn sqlite_migration_creates_backup_preserves_user_data_and_blocks_downgrades() {
    let tmp = TempDir::new().unwrap();
    let db_path = tmp.path().join("database.db");
    let backups_dir = tmp.path().join("backups");

    // Créer une base SQLite v0 déterministe (`user_version = 0`) avec schéma historique et données utilisateur
    let initial_ver: u32 = {
        let raw_conn = Connection::open(&db_path).unwrap();
        raw_conn
            .execute_batch(
                "CREATE TABLE texts (
                    id TEXT PRIMARY KEY,
                    title TEXT NOT NULL,
                    author TEXT,
                    sourceLanguage TEXT NOT NULL,
                    targetLanguage TEXT,
                    hasInterlinear INTEGER DEFAULT 0,
                    wordCount INTEGER DEFAULT 0,
                    content TEXT NOT NULL
                );
                CREATE TABLE planner (
                    key TEXT PRIMARY KEY,
                    data TEXT NOT NULL
                );
                CREATE TABLE leitner_progress (
                    exercise_id TEXT PRIMARY KEY,
                    box INTEGER NOT NULL
                );
                PRAGMA user_version = 0;",
            )
            .unwrap();
        let ver: i64 = raw_conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(ver, 0, "Legacy v0 database starts at user_version 0");
        raw_conn
            .execute(
                "INSERT INTO texts (id, title, author, sourceLanguage, targetLanguage, hasInterlinear, wordCount, content)
                 VALUES ('cicero-de-oratore-1', 'De Oratore I', 'Cicero', 'lat', 'fra', 0, 2, '[{\"type\":\"paragraph\",\"tokens\":[{\"w\":\"Cogitanti\"},{\"w\":\"mihi\"}]}]')",
                [],
            )
            .unwrap();
        raw_conn
            .execute(
                "INSERT INTO texts (id, title, author, sourceLanguage, targetLanguage, hasInterlinear, wordCount, content)
                 VALUES ('user-private-note-1', 'Commentarii Mei', 'Studiosus', 'lat', 'fra', 0, 2, '[{\"type\":\"paragraph\",\"tokens\":[{\"w\":\"Salve\"},{\"w\":\"munde\"}]}]')",
                [],
            )
            .unwrap();
        ver as u32
    };

    // Ouvrir via SqliteStorage : doit créer un backup pré-migration dans `backups/` puis passer en v3
    let migrated = SqliteStorage::open_with_backups(&db_path, Some(&backups_dir))
        .expect("migrate existing workspace database to latest schema");
    assert_eq!(migrated.schema_version().unwrap(), CURRENT_SCHEMA_VERSION);

    let backup_file = migrated
        .last_backup_path()
        .expect("automatic backup must be created before migrating existing DB");
    assert!(backup_file.exists());
    assert!(backup_file
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with(&format!("database_v{initial_ver}_to_v{CURRENT_SCHEMA_VERSION}_")));

    // Vérifier que le texte personnel de l'utilisateur et les textes existants sont 100 % intacts
    let private_doc = migrated
        .get_text("user-private-note-1")
        .unwrap()
        .expect("user private text preserved across migration");
    assert_eq!(private_doc.title, "Commentarii Mei");
    assert!(migrated.get_text("cicero-de-oratore-1").unwrap().is_some());
    drop(migrated);

    // Vérifier explicitement la migration v2 -> v3 sur une base v2 artificielle
    let tmp_v2 = TempDir::new().unwrap();
    let v2_path = tmp_v2.path().join("legacy_v2.db");
    let v2_backups = tmp_v2.path().join("backups");
    {
        let conn = Connection::open(&v2_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE texts (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                author TEXT,
                sourceLanguage TEXT NOT NULL,
                targetLanguage TEXT,
                hasInterlinear INTEGER DEFAULT 0,
                wordCount INTEGER DEFAULT 0,
                content TEXT NOT NULL
            );
            CREATE TABLE planner (key TEXT PRIMARY KEY, data TEXT NOT NULL);
            CREATE TABLE leitner_progress (exercise_id TEXT PRIMARY KEY, box INTEGER NOT NULL);
            CREATE TABLE seeded_items (item_id TEXT PRIMARY KEY, seeded_at INTEGER NOT NULL DEFAULT 0);
            CREATE TABLE app_metadata (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            INSERT INTO texts (id, title, author, sourceLanguage, targetLanguage, hasInterlinear, wordCount, content)
              VALUES ('t1', 'Primus', 'A', 'lat', 'fra', 0, 1, '[{\"type\":\"paragraph\",\"tokens\":[{\"w\":\"Salve\"}]}]'),
                     ('t2', 'Secundus', 'B', 'lat', 'fra', 0, 1, '[{\"type\":\"paragraph\",\"tokens\":[{\"w\":\"Vale\"}]}]');
            PRAGMA user_version = 2;",
        )
        .unwrap();
    }
    let migrated_v3 = SqliteStorage::open_with_backups(&v2_path, Some(&v2_backups))
        .expect("migrate v2 database to v3");
    assert_eq!(migrated_v3.schema_version().unwrap(), 3);
    assert!(migrated_v3
        .last_backup_path()
        .unwrap()
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("database_v2_to_v3_"));
    assert!(migrated_v3.list_folders().unwrap().is_empty());
    let texts_v3 = migrated_v3.list_texts().unwrap();
    assert_eq!(texts_v3.len(), 2);
    assert_eq!(texts_v3[0].id, "t1");
    assert_eq!(texts_v3[0].sort_order, 0);
    assert_eq!(texts_v3[1].id, "t2");
    assert_eq!(texts_v3[1].sort_order, 1);
    drop(migrated_v3);

    // Ré-ouverture d'une base déjà en v3 : aucune nouvelle sauvegarde inutile ne doit être créée
    let reopened = SqliteStorage::open_with_backups(&db_path, Some(&backups_dir)).unwrap();
    assert!(reopened.last_backup_path().is_none());
    drop(reopened);

    // Simuler une base créée par une version future (`user_version = 99`) : refus strict sans altération
    {
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch("PRAGMA user_version = 99;").unwrap();
    }
    let err = match SqliteStorage::open_with_backups(&db_path, Some(&backups_dir)) {
        Err(e) => e,
        Ok(_) => panic!("must refuse opening newer schema version 99"),
    };
    match err {
        MagisterError::DatabaseNewerThanApp {
            db_version,
            app_version,
        } => {
            assert_eq!(db_version, 99);
            assert_eq!(app_version, CURRENT_SCHEMA_VERSION);
        }
        other => panic!("Expected DatabaseNewerThanApp, got {other:?}"),
    }
}

#[test]
fn installed_os_layout_seeds_embedded_corpus_once_and_never_resurrects_deleted_texts() {
    let tmp = TempDir::new().unwrap();
    let os_data = tmp.path().join("appdata_roaming");
    let os_cfg = tmp.path().join("appdata_config");
    let layout = AppStorageLayout::from_os_dirs(os_data, os_cfg);

    // 1. Premier lancement sur un poste vierge sans aucun fichier externe : les 3 textes embarqués sont installés
    let storage = DualStorage::open_layout(&layout).unwrap();
    let report1 = storage.bootstrap_layout(&layout).unwrap();
    assert_eq!(report1.seeded_embedded_count, 3);
    assert_eq!(storage.list_texts().unwrap().len(), 3);

    // L'utilisateur ajoute son propre texte et supprime volontairement Cicéron
    let user_doc = create_document_from_raw(
        "Epistula Privata",
        "ego",
        "lat",
        "fra",
        "Si vales, bene est, ego valeo.",
    )
    .unwrap();
    storage.save_text(&user_doc).unwrap();
    assert!(storage.delete_text("cicero-de-oratore-1").unwrap());
    assert_eq!(storage.list_texts().unwrap().len(), 3);
    drop(storage);

    // 2. Simulation d'une mise à jour de l'application (`v0.2.0` -> `v0.3.0`) relancée sur le même dossier OS :
    //    - `Epistula Privata` est intacte,
    //    - `cicero-de-oratore-1` (supprimé volontairement) N'EST PAS réinséré !
    let upgraded_storage = DualStorage::open_layout(&layout).unwrap();
    let report2 = upgraded_storage.bootstrap_layout(&layout).unwrap();
    assert_eq!(report2.seeded_embedded_count, 0);
    assert!(upgraded_storage
        .get_text(&user_doc.id)
        .unwrap()
        .is_some());
    assert!(upgraded_storage
        .get_text("cicero-de-oratore-1")
        .unwrap()
        .is_none());
}

#[test]
fn sha256_matches_nist_fips_180_4_vectors_and_semver_orders_correctly() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );

    let v020 = SemVer::parse("v0.2.0").unwrap();
    let v021 = SemVer::parse("0.2.1").unwrap();
    let v030_rc = SemVer::parse("v0.3.0-rc.1").unwrap();
    let v030 = SemVer::parse("v0.3.0").unwrap();
    assert!(v020 < v021);
    assert!(v021 < v030_rc);
    assert!(v030_rc < v030);
}

struct MockUpdateTransport<F> {
    handler: F,
}

impl<F> UpdateTransport for MockUpdateTransport<F>
where
    F: Fn(&str) -> (u16, Vec<u8>) + Send + Sync,
{
    fn get_bytes<'a>(&'a self, url: &'a str) -> BytesFuture<'a> {
        let (status, bytes) = (self.handler)(url);
        Box::pin(async move { Ok((status, bytes)) })
    }
}

#[tokio::test]
async fn update_client_selects_os_installer_verifies_sha256_and_rejects_tampering() {
    let fake_win_exe = b"MZ_FAKE_INNO_SETUP_INSTALLER_PAYLOAD_V030".to_vec();
    let fake_linux_tgz = b"FAKE_LINUX_TAR_GZ_BUNDLE_V030".to_vec();
    let win_sha = sha256_hex(&fake_win_exe);
    let lin_sha = sha256_hex(&fake_linux_tgz);

    let sums_txt = format!(
        "{win_sha}  LinguaeMagister-Setup-v0.3.0-x86_64.exe\n\
         {lin_sha} *linguae-magister-v0.3.0-linux-x86_64.tar.gz\n"
    );
    let parsed_map = parse_sha256sums(&sums_txt);
    assert_eq!(
        parsed_map.get("LinguaeMagister-Setup-v0.3.0-x86_64.exe"),
        Some(&win_sha)
    );
    assert_eq!(
        parsed_map.get("linguae-magister-v0.3.0-linux-x86_64.tar.gz"),
        Some(&lin_sha)
    );

    let release_json = json!({
        "tag_name": "v0.3.0",
        "name": "Linguae Magister v0.3.0 — Fasti Romani & OCR",
        "body": "- Fasti Romani\n- Importatio ex imaginibus",
        "html_url": "https://github.com/Lambbou/LinguaeMagister/releases/tag/v0.3.0",
        "draft": false,
        "prerelease": false,
        "assets": [
            {
                "name": "LinguaeMagister-Setup-v0.3.0-x86_64.exe",
                "browser_download_url": "https://mock.invalid/LinguaeMagister-Setup-v0.3.0-x86_64.exe",
                "size": fake_win_exe.len()
            },
            {
                "name": "linguae-magister-v0.3.0-linux-x86_64.tar.gz",
                "browser_download_url": "https://mock.invalid/linguae-magister-v0.3.0-linux-x86_64.tar.gz",
                "size": fake_linux_tgz.len()
            },
            {
                "name": "SHA256SUMS.txt",
                "browser_download_url": "https://mock.invalid/SHA256SUMS.txt",
                "size": sums_txt.len()
            }
        ]
    })
    .to_string()
    .into_bytes();

    let rel_clone = release_json.clone();
    let win_clone = fake_win_exe.clone();
    let lin_clone = fake_linux_tgz.clone();
    let sums_clone = sums_txt.clone().into_bytes();

    let good_transport = Arc::new(MockUpdateTransport {
        handler: move |url: &str| match url {
            "https://mock.invalid/releases/latest" => (200, rel_clone.clone()),
            "https://mock.invalid/LinguaeMagister-Setup-v0.3.0-x86_64.exe" => {
                (200, win_clone.clone())
            }
            "https://mock.invalid/linguae-magister-v0.3.0-linux-x86_64.tar.gz" => {
                (200, lin_clone.clone())
            }
            "https://mock.invalid/SHA256SUMS.txt" => (200, sums_clone.clone()),
            other => panic!("Unexpected URL: {other}"),
        },
    });

    // 1. Test Windows : détection v0.3.0 > v0.2.0 + vérification SHA-256 réussie
    let win_client = UpdateClient::with_transport(
        "https://mock.invalid/releases/latest",
        TargetPlatform::WindowsX64,
        good_transport.clone(),
    );
    assert!(win_client.check_for_update("0.3.0").await.unwrap().is_none());
    let win_info = win_client
        .check_for_update("0.2.0")
        .await
        .unwrap()
        .expect("update v0.3.0 detected");
    assert_eq!(
        win_info.platform_asset.as_ref().unwrap().name,
        "LinguaeMagister-Setup-v0.3.0-x86_64.exe"
    );

    let tmp = TempDir::new().unwrap();
    let verified = win_client
        .download_and_verify(&win_info, tmp.path())
        .await
        .expect("SHA-256 verified Windows installer");
    assert!(verified.verified_against_manifest);
    assert_eq!(verified.sha256_hex, win_sha);
    assert!(verified.file_path.exists());

    // 2. Test Linux : sélection automatique du bundle `.tar.gz`
    let lin_client = UpdateClient::with_transport(
        "https://mock.invalid/releases/latest",
        TargetPlatform::LinuxX64,
        good_transport,
    );
    let lin_info = lin_client
        .check_for_update("0.2.0")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        lin_info.platform_asset.as_ref().unwrap().name,
        "linguae-magister-v0.3.0-linux-x86_64.tar.gz"
    );

    // 3. Test d'altération (tampered payload) : doit lever `ChecksumMismatch` et ne laisser aucun fichier corrompu
    let rel_clone2 = release_json;
    let sums_clone2 = sums_txt.into_bytes();
    let tampered_transport = Arc::new(MockUpdateTransport {
        handler: move |url: &str| match url {
            "https://mock.invalid/releases/latest" => (200, rel_clone2.clone()),
            "https://mock.invalid/LinguaeMagister-Setup-v0.3.0-x86_64.exe" => {
                (200, b"CORRUPTED_OR_TAMPERED_BYTES".to_vec())
            }
            "https://mock.invalid/SHA256SUMS.txt" => (200, sums_clone2.clone()),
            other => panic!("Unexpected URL: {other}"),
        },
    });
    let tampered_client = UpdateClient::with_transport(
        "https://mock.invalid/releases/latest",
        TargetPlatform::WindowsX64,
        tampered_transport,
    );
    let tmp_bad = TempDir::new().unwrap();
    let err = tampered_client
        .download_and_verify(&win_info, tmp_bad.path())
        .await
        .expect_err("must reject tampered installer");
    assert!(matches!(err, MagisterError::ChecksumMismatch { .. }));
    assert_eq!(fs::read_dir(tmp_bad.path()).unwrap().count(), 0);
}
