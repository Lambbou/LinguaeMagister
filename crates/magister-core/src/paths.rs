//! `paths` — Résolution multi-plateforme des répertoires de données et de configuration.
//!
//! Sépare strictement le binaire applicatif (remplaçable lors des mises à jour) des données
//! persistantes de l'utilisateur (`database.db`, `backups/`, `.env.local`), tout en conservant
//! automatiquement un mode **Développement** (`Cargo.toml` détecté) et un mode **Portable** (`.portable`).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::Result;

pub const APP_QUALIFIER_DIR: &str = "LinguaeMagister";
pub const APP_LINUX_SLUG: &str = "linguae-magister";

/// Mode de résolution des répertoires d'exécution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeDataMode {
    /// Exécution depuis le dépôt Cargo (`cargo run` ou binaire dans `target/`) : utilise la racine du projet.
    DevWorkspace,
    /// Fichier marqueur `.portable` présent à côté de l'exécutable : données stockées dans le dossier de l'app.
    Portable,
    /// Application installée : données isolées dans `%APPDATA%\LinguaeMagister` (Windows) ou `~/.local/share/linguae-magister` (Linux).
    InstalledOsData,
}

impl RuntimeDataMode {
    pub fn label_latin(self) -> &'static str {
        match self {
            Self::DevWorkspace => "Modus Operis (Repositorium)",
            Self::Portable => "Modus Portabilis",
            Self::InstalledOsData => "Modus Institutus (Data Systematis)",
        }
    }
}

/// Architecture complète des chemins résolus pour une session de Linguae Magister.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppStorageLayout {
    pub mode: RuntimeDataMode,
    /// Dossier principal des données utilisateur (`database.db`, `backups/`, etc.).
    pub data_dir: PathBuf,
    /// Dossier de configuration utilisateur (`.env.local` pour la clé API Gemini).
    pub config_dir: PathBuf,
    /// Chemin complet vers le fichier SQLite principal.
    pub db_path: PathBuf,
    /// Dossier des sauvegardes automatiques pré-migration (`backups/`).
    pub backups_dir: PathBuf,
    /// Dossier des mises à jour téléchargées temporairement (`updates/`).
    pub updates_dir: PathBuf,
    /// Dossier utilisé par `JsonFileStorage` si SQLite est indisponible.
    pub json_fallback_dir: PathBuf,
    /// Fichier `De_Oratore_1.json` local éventuel (en mode Dev/Portable).
    pub legacy_seed_file: Option<PathBuf>,
    /// Dossier local à scanner pour importer des textes `.json` déposés manuellement.
    pub scan_texts_dir: Option<PathBuf>,
}

impl AppStorageLayout {
    /// Construit une disposition enracinée dans un répertoire unique (idéal pour Dev, Portable et tests).
    pub fn from_single_root(root: impl AsRef<Path>, mode: RuntimeDataMode) -> Self {
        let root = root.as_ref().to_path_buf();
        let data_subdir = root.join("data");
        let seed = root.join("De_Oratore_1.json");
        Self {
            mode,
            db_path: root.join("database.db"),
            backups_dir: root.join("backups"),
            updates_dir: root.join("updates"),
            json_fallback_dir: data_subdir.clone(),
            legacy_seed_file: seed.exists().then_some(seed),
            scan_texts_dir: Some(data_subdir),
            config_dir: root.clone(),
            data_dir: root,
        }
    }

    /// Construit une disposition installée séparant `data_dir` et `config_dir` selon les conventions de l'OS.
    pub fn from_os_dirs(data_dir: PathBuf, config_dir: PathBuf) -> Self {
        let imports_dir = data_dir.join("imports");
        Self {
            mode: RuntimeDataMode::InstalledOsData,
            db_path: data_dir.join("database.db"),
            backups_dir: data_dir.join("backups"),
            updates_dir: data_dir.join("updates"),
            json_fallback_dir: data_dir.join("json_store"),
            legacy_seed_file: None,
            scan_texts_dir: Some(imports_dir),
            data_dir,
            config_dir,
        }
    }

    /// Crée sur disque les répertoires nécessaires (`data_dir`, `config_dir`, `backups_dir`).
    pub fn ensure_dirs(&self) -> Result<()> {
        fs::create_dir_all(&self.data_dir)?;
        fs::create_dir_all(&self.config_dir)?;
        fs::create_dir_all(&self.backups_dir)?;
        Ok(())
    }
}

/// Résout automatiquement les répertoires de données et de configuration de l'application :
/// 1. Variable d'environnement explicite `LINGUAE_MAGISTER_DATA_DIR` si définie.
/// 2. Mode **Portable** si un fichier `.portable` se trouve à côté de l'exécutable.
/// 3. Mode **DevWorkspace** si `Cargo.toml` + `crates/magister-core` sont détectés dans l'arborescence courante.
/// 4. Mode **InstalledOsData** sinon (`%APPDATA%\LinguaeMagister` sous Windows, `~/.local/share/linguae-magister` sous Linux).
pub fn resolve_app_paths() -> AppStorageLayout {
    if let Ok(custom) = env::var("LINGUAE_MAGISTER_DATA_DIR") {
        let trimmed = custom.trim();
        if !trimmed.is_empty() {
            let dir = PathBuf::from(trimmed);
            return AppStorageLayout::from_os_dirs(dir.clone(), dir);
        }
    }

    if let Ok(exe_path) = env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            if exe_dir.join(".portable").exists() {
                return AppStorageLayout::from_single_root(exe_dir, RuntimeDataMode::Portable);
            }
        }
    }

    if let Some(dev_root) = detect_cargo_workspace_root() {
        return AppStorageLayout::from_single_root(dev_root, RuntimeDataMode::DevWorkspace);
    }

    let (data_dir, config_dir) = resolve_standard_os_dirs();
    AppStorageLayout::from_os_dirs(data_dir, config_dir)
}

fn is_linguae_workspace_root(dir: &Path) -> bool {
    dir.join("Cargo.toml").exists() && dir.join("crates").join("magister-core").exists()
}

fn detect_cargo_workspace_root() -> Option<PathBuf> {
    if let Ok(cwd) = env::current_dir() {
        for anc in cwd.ancestors() {
            if is_linguae_workspace_root(anc) {
                return Some(anc.to_path_buf());
            }
        }
    }
    if let Ok(exe) = env::current_exe() {
        for anc in exe.ancestors().skip(1) {
            if is_linguae_workspace_root(anc) {
                return Some(anc.to_path_buf());
            }
        }
    }
    None
}

/// Calcule les répertoires standards propres au système d'exploitation (`%APPDATA%`, XDG, macOS).
pub fn resolve_standard_os_dirs() -> (PathBuf, PathBuf) {
    resolve_os_dirs_from_env(
        cfg!(target_os = "windows"),
        cfg!(target_os = "macos"),
        env::var_os("APPDATA").map(PathBuf::from),
        env::var_os("USERPROFILE").map(PathBuf::from),
        env::var_os("XDG_DATA_HOME").map(PathBuf::from),
        env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
        env::var_os("HOME").map(PathBuf::from),
    )
}

/// Fonction pure testable unitairement pour le calcul des chemins Windows / Linux XDG / macOS.
pub fn resolve_os_dirs_from_env(
    is_windows: bool,
    is_macos: bool,
    appdata: Option<PathBuf>,
    userprofile: Option<PathBuf>,
    xdg_data_home: Option<PathBuf>,
    xdg_config_home: Option<PathBuf>,
    home: Option<PathBuf>,
) -> (PathBuf, PathBuf) {
    if is_windows {
        let base = appdata
            .filter(|p| !p.as_os_str().is_empty())
            .or_else(|| userprofile.map(|u| u.join("AppData").join("Roaming")))
            .unwrap_or_else(|| PathBuf::from("."));
        let dir = base.join(APP_QUALIFIER_DIR);
        return (dir.clone(), dir);
    }

    if is_macos {
        let base = home
            .map(|h| h.join("Library").join("Application Support"))
            .unwrap_or_else(|| PathBuf::from("."));
        let dir = base.join(APP_QUALIFIER_DIR);
        return (dir.clone(), dir);
    }

    // Linux & Unix (spécification XDG Base Directory)
    let home_dir = home.unwrap_or_else(|| PathBuf::from("."));
    let data_base = xdg_data_home
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| home_dir.join(".local").join("share"));
    let config_base = xdg_config_home
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| home_dir.join(".config"));

    (
        data_base.join(APP_LINUX_SLUG),
        config_base.join(APP_LINUX_SLUG),
    )
}
