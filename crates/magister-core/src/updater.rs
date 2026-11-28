//! `updater` — Système de mise à jour assistée via GitHub Releases (Option A).
//!
//! Fonctionnalités :
//! - Comparaison sémantique de versions (`SemVer`),
//! - Interrogation asynchrone de l'API GitHub Releases (`UpdateTransport` abstrait pour tests hors-ligne),
//! - Sélection automatique de l'installateur Windows (`.exe`) ou de l'archive Linux (`.tar.gz`),
//! - Calcul SHA-256 pur Rust (FIPS 180-4, zéro dépendance externe) et vérification stricte via `SHA256SUMS.txt`,
//! - Lancement assisté de l'installateur Windows (`/SILENT`) ou du script Linux (`install.sh --update`)
//!   sans jamais altérer le dossier de données utilisateur (`database.db`).

use std::collections::HashMap;
use std::env;
use std::fmt;
use std::fs;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::Command;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::{MagisterError, Result};

pub const DEFAULT_GITHUB_REPO: &str = "Lambbou/LinguaeMagister";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Plateforme cible pour la sélection de l'artefact de mise à jour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetPlatform {
    WindowsX64,
    LinuxX64,
    MacOs,
    Other,
}

impl TargetPlatform {
    pub fn current() -> Self {
        if cfg!(target_os = "windows") {
            Self::WindowsX64
        } else if cfg!(target_os = "linux") {
            Self::LinuxX64
        } else if cfg!(target_os = "macos") {
            Self::MacOs
        } else {
            Self::Other
        }
    }
}

/// Version sémantique `Majeure.Mineure.Correctif` avec suffixe de pré-version optionnel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub pre_release: Option<String>,
}

impl SemVer {
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim().trim_start_matches(['v', 'V']);
        if trimmed.is_empty() {
            return None;
        }
        // Ignorer d'éventuelles métadonnées `+build`
        let without_build = trimmed.split('+').next().unwrap_or(trimmed);
        let (core, pre) = match without_build.split_once('-') {
            Some((c, p)) => (c, Some(p.to_string())),
            None => (without_build, None),
        };

        let mut parts = core.split('.');
        let major: u32 = parts.next()?.parse().ok()?;
        let minor: u32 = parts.next().unwrap_or("0").parse().ok()?;
        let patch: u32 = parts.next().unwrap_or("0").parse().ok()?;

        Some(Self {
            major,
            minor,
            patch,
            pre_release: pre.filter(|s| !s.is_empty()),
        })
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch)) {
            std::cmp::Ordering::Equal => match (&self.pre_release, &other.pre_release) {
                (None, None) => std::cmp::Ordering::Equal,
                // Une version finale (`None`) est supérieure à une pré-version (`Some("beta.1")`)
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (Some(_), None) => std::cmp::Ordering::Less,
                (Some(a), Some(b)) => a.cmp(b),
            },
            ord => ord,
        }
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(pre) = &self.pre_release {
            write!(f, "{}.{}.{}-{}", self.major, self.minor, self.patch, pre)
        } else {
            write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
        }
    }
}

/// Artefact attaché à une GitHub Release.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
    #[serde(default)]
    pub size: u64,
}

/// Réponse JSON d'une GitHub Release (`/repos/{owner}/{repo}/releases/latest`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GitHubRelease {
    pub tag_name: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub body: String,
    pub html_url: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<ReleaseAsset>,
}

/// Description prête à afficher d'une mise à jour disponible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub title: String,
    pub release_notes: String,
    pub html_url: String,
    pub platform_asset: Option<ReleaseAsset>,
    pub checksum_asset: Option<ReleaseAsset>,
}

/// Paquet téléchargé et contrôlé par empreinte SHA-256.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedUpdatePackage {
    pub version: String,
    pub file_path: PathBuf,
    pub sha256_hex: String,
    pub verified_against_manifest: bool,
}

/// Résultat du lancement de l'installateur ou du script de mise à jour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstallerLaunchOutcome {
    /// L'installateur Windows autonome a été lancé en arrière-plan ; l'application actuelle doit se fermer.
    LaunchedInstallerShouldExit,
    /// Le script Linux `--update` a mis à jour le binaire sur place ; l'utilisateur peut relancer l'application.
    UpdatedInPlaceRestartRecommended(String),
}

pub type BytesFuture<'a> = Pin<Box<dyn Future<Output = Result<(u16, Vec<u8>)>> + Send + 'a>>;

/// Transport HTTP abstrait pour l'interrogation et le téléchargement des mises à jour.
pub trait UpdateTransport: Send + Sync {
    fn get_bytes<'a>(&'a self, url: &'a str) -> BytesFuture<'a>;
}

/// Transport HTTP de production utilisant `reqwest::Client`.
#[derive(Clone)]
pub struct ReqwestUpdateTransport {
    http: reqwest::Client,
}

impl ReqwestUpdateTransport {
    pub fn new() -> Result<Self> {
        let user_agent = format!("LinguaeMagister/{APP_VERSION}");
        let http = reqwest::Client::builder()
            .user_agent(user_agent)
            .timeout(Duration::from_secs(120))
            .build()?;
        Ok(Self { http })
    }
}

impl UpdateTransport for ReqwestUpdateTransport {
    fn get_bytes<'a>(&'a self, url: &'a str) -> BytesFuture<'a> {
        Box::pin(async move {
            let resp = self
                .http
                .get(url)
                .header("Accept", "application/vnd.github+json")
                .send()
                .await?;
            let status = resp.status().as_u16();
            let bytes = resp.bytes().await?.to_vec();
            Ok((status, bytes))
        })
    }
}

/// Client de vérification et de téléchargement sécurisé des mises à jour.
#[derive(Clone)]
pub struct UpdateClient {
    transport: Arc<dyn UpdateTransport>,
    release_api_url: String,
    platform: TargetPlatform,
}

impl UpdateClient {
    pub fn new_default() -> Result<Self> {
        let transport = Arc::new(ReqwestUpdateTransport::new()?);
        let url = resolve_release_api_url();
        Ok(Self {
            transport,
            release_api_url: url,
            platform: TargetPlatform::current(),
        })
    }

    pub fn with_transport(
        release_api_url: impl Into<String>,
        platform: TargetPlatform,
        transport: Arc<dyn UpdateTransport>,
    ) -> Self {
        Self {
            transport,
            release_api_url: release_api_url.into(),
            platform,
        }
    }

    /// Vérifie si une version strictement plus récente que `current_version` est publiée.
    pub async fn check_for_update(&self, current_version: &str) -> Result<Option<UpdateInfo>> {
        let current_sem = SemVer::parse(current_version).ok_or_else(|| {
            MagisterError::Validation(format!("Versio praesens invalida : {current_version}"))
        })?;

        let (status, body) = self.transport.get_bytes(&self.release_api_url).await?;
        if status == 404 {
            // Aucune release publiée sur le dépôt pour le moment
            return Ok(None);
        }
        if !(200..300).contains(&status) {
            return Err(MagisterError::Validation(format!(
                "GitHub Releases HTTP {status}"
            )));
        }

        let release: GitHubRelease = serde_json::from_slice(&body)?;
        if release.draft || release.prerelease {
            return Ok(None);
        }

        let Some(latest_sem) = SemVer::parse(&release.tag_name) else {
            return Ok(None);
        };

        if latest_sem <= current_sem {
            return Ok(None);
        }

        let platform_asset = select_platform_asset(&release.assets, self.platform);
        let checksum_asset = select_checksum_asset(&release.assets, platform_asset.as_ref());
        let title = if release.name.trim().is_empty() {
            format!("Linguae Magister v{latest_sem}")
        } else {
            release.name.trim().to_string()
        };

        Ok(Some(UpdateInfo {
            current_version: current_sem.to_string(),
            latest_version: latest_sem.to_string(),
            title,
            release_notes: release.body.trim().to_string(),
            html_url: release.html_url,
            platform_asset,
            checksum_asset,
        }))
    }

    /// Télécharge l'artefact adapté à l'OS dans `dest_dir` et vérifie son empreinte SHA-256.
    pub async fn download_and_verify(
        &self,
        info: &UpdateInfo,
        dest_dir: &Path,
    ) -> Result<VerifiedUpdatePackage> {
        let asset = info.platform_asset.as_ref().ok_or_else(|| {
            MagisterError::Validation(
                "Nullus fasciculus institutionis pro hoc systemate inventus est.".to_string(),
            )
        })?;

        fs::create_dir_all(dest_dir)?;

        // Nettoyer le nom du fichier pour interdire toute traversée de répertoire (`..` / `/`)
        let safe_name: String = asset
            .name
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            .collect();
        let file_name = if safe_name.is_empty() {
            format!("linguae-magister-update-{}", info.latest_version)
        } else {
            safe_name
        };

        let target_path = dest_dir.join(&file_name);
        let (status, pkg_bytes) = self.transport.get_bytes(&asset.browser_download_url).await?;
        if !(200..300).contains(&status) || pkg_bytes.is_empty() {
            return Err(MagisterError::Validation(format!(
                "Errore depromendi fasciculum institutionis (HTTP {status})."
            )));
        }

        let actual_sha = sha256_hex(&pkg_bytes);
        let mut verified_against_manifest = false;

        if let Some(chk_asset) = &info.checksum_asset {
            let (chk_status, chk_bytes) = self
                .transport
                .get_bytes(&chk_asset.browser_download_url)
                .await?;
            if (200..300).contains(&chk_status) {
                let chk_text = String::from_utf8_lossy(&chk_bytes);
                let map = parse_sha256sums(&chk_text);
                if let Some(expected_sha) = map
                    .get(&asset.name)
                    .or_else(|| map.get(&file_name))
                    .or_else(|| {
                        // Si le fichier `.sha256` ne contient qu'un seul hash brut pour cet artefact
                        if chk_asset.name.starts_with(&asset.name) {
                            extract_single_hex_digest(&chk_text)
                                .as_ref()
                                .and_then(|_| map.get("*single*"))
                        } else {
                            None
                        }
                    })
                {
                    if !expected_sha.eq_ignore_ascii_case(&actual_sha) {
                        let _ = fs::remove_file(&target_path);
                        return Err(MagisterError::ChecksumMismatch {
                            expected: expected_sha.clone(),
                            actual: actual_sha,
                        });
                    }
                    verified_against_manifest = true;
                } else if let Some(single_hex) = extract_single_hex_digest(&chk_text) {
                    if chk_asset.name.starts_with(&asset.name) {
                        if !single_hex.eq_ignore_ascii_case(&actual_sha) {
                            let _ = fs::remove_file(&target_path);
                            return Err(MagisterError::ChecksumMismatch {
                                expected: single_hex,
                                actual: actual_sha,
                            });
                        }
                        verified_against_manifest = true;
                    }
                }
            }
        }

        fs::write(&target_path, &pkg_bytes)?;

        Ok(VerifiedUpdatePackage {
            version: info.latest_version.clone(),
            file_path: target_path,
            sha256_hex: actual_sha,
            verified_against_manifest,
        })
    }
}

fn resolve_release_api_url() -> String {
    if let Ok(explicit_url) = env::var("LINGUAE_MAGISTER_UPDATE_URL") {
        let t = explicit_url.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    let repo = env::var("LINGUAE_MAGISTER_UPDATE_REPO")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_GITHUB_REPO.to_string());
    format!(
        "https://api.github.com/repos/{}/releases/latest",
        repo.trim_matches('/')
    )
}

/// Sélectionne l'artefact correspondant à la plateforme courante parmi les fichiers d'une release.
pub fn select_platform_asset(
    assets: &[ReleaseAsset],
    platform: TargetPlatform,
) -> Option<ReleaseAsset> {
    match platform {
        TargetPlatform::WindowsX64 => assets
            .iter()
            .find(|a| {
                let lower = a.name.to_ascii_lowercase();
                lower.ends_with(".exe") && (lower.contains("setup") || lower.contains("linguae"))
            })
            .or_else(|| {
                assets
                    .iter()
                    .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
            })
            .or_else(|| {
                assets.iter().find(|a| {
                    let lower = a.name.to_ascii_lowercase();
                    lower.ends_with(".msi") || (lower.contains("windows") && lower.ends_with(".zip"))
                })
            })
            .cloned(),
        TargetPlatform::LinuxX64 => assets
            .iter()
            .find(|a| {
                let lower = a.name.to_ascii_lowercase();
                lower.contains("linux") && lower.ends_with(".tar.gz")
            })
            .or_else(|| {
                assets.iter().find(|a| {
                    let lower = a.name.to_ascii_lowercase();
                    lower.ends_with(".appimage") || lower.ends_with(".deb")
                })
            })
            .cloned(),
        TargetPlatform::MacOs => assets
            .iter()
            .find(|a| {
                let lower = a.name.to_ascii_lowercase();
                lower.contains("macos") || lower.contains("darwin") || lower.ends_with(".dmg")
            })
            .cloned(),
        TargetPlatform::Other => None,
    }
}

/// Sélectionne le fichier d'empreintes `SHA256SUMS.txt` (ou `<asset>.sha256`) associé.
pub fn select_checksum_asset(
    assets: &[ReleaseAsset],
    chosen: Option<&ReleaseAsset>,
) -> Option<ReleaseAsset> {
    if let Some(pkg) = chosen {
        let specific = format!("{}.sha256", pkg.name.to_ascii_lowercase());
        if let Some(found) = assets
            .iter()
            .find(|a| a.name.to_ascii_lowercase() == specific)
        {
            return Some(found.clone());
        }
    }
    assets
        .iter()
        .find(|a| {
            let lower = a.name.to_ascii_lowercase();
            lower == "sha256sums.txt" || lower == "sha256sums" || lower.contains("sha256")
        })
        .cloned()
}

/// Analyse un fichier `SHA256SUMS.txt` (format GNU coreutils `<hex>  <nom>` ou `<hex> *<nom>`)
/// et retourne une table `nom_de_fichier -> hex_64_minuscules`.
pub fn parse_sha256sums(contents: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(first) = parts.next() else {
            continue;
        };
        if is_sha256_hex(first) {
            if let Some(rest) = parts.next() {
                let clean_name = rest
                    .trim_start_matches('*')
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or(rest);
                map.insert(clean_name.to_string(), first.to_ascii_lowercase());
            }
        }
    }
    map
}

fn extract_single_hex_digest(contents: &str) -> Option<String> {
    let token = contents.split_whitespace().next()?;
    is_sha256_hex(token).then(|| token.to_ascii_lowercase())
}

fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Lance l'installateur vérifié de manière non destructive pour les données utilisateur :
/// - **Windows (`.exe`)** : lance l'installateur Inno Setup en mode `/SILENT` avec redémarrage automatique.
/// - **Linux (`.tar.gz`)** : extrait l'archive dans un sous-dossier temporaire et exécute `sh ./install.sh --update`.
pub fn launch_update_installer(pkg: &VerifiedUpdatePackage) -> Result<InstallerLaunchOutcome> {
    let name_lower = pkg
        .file_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if cfg!(target_os = "windows") && name_lower.ends_with(".exe") {
        Command::new(&pkg.file_path)
            .args([
                "/SILENT",
                "/CLOSEAPPLICATIONS",
                "/RESTARTAPPLICATIONS",
            ])
            .spawn()?;
        return Ok(InstallerLaunchOutcome::LaunchedInstallerShouldExit);
    }

    if cfg!(target_os = "linux") && name_lower.ends_with(".tar.gz") {
        let parent = pkg
            .file_path
            .parent()
            .unwrap_or_else(|| Path::new("/tmp"));
        let extract_dir = parent.join(format!("extracted-v{}", pkg.version));
        let _ = fs::remove_dir_all(&extract_dir);
        fs::create_dir_all(&extract_dir)?;

        let tar_status = Command::new("tar")
            .arg("-xzf")
            .arg(&pkg.file_path)
            .arg("-C")
            .arg(&extract_dir)
            .status()?;
        if !tar_status.success() {
            return Err(MagisterError::Validation(
                "Extractio archivi .tar.gz defecit.".to_string(),
            ));
        }

        let install_script = find_install_sh(&extract_dir).ok_or_else(|| {
            MagisterError::Validation(
                "Scriptum install.sh non inventum est in archivo.".to_string(),
            )
        })?;
        let script_dir = install_script
            .parent()
            .unwrap_or(&extract_dir);

        let output = Command::new("sh")
            .arg(&install_script)
            .arg("--update")
            .current_dir(script_dir)
            .output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(MagisterError::Validation(format!(
                "install.sh --update defecit : {stderr}"
            )));
        }

        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Ok(InstallerLaunchOutcome::UpdatedInPlaceRestartRecommended(
            stdout,
        ));
    }

    // Fallback universel : ouvrir le dossier contenant l'installateur téléchargé
    if let Some(dir) = pkg.file_path.parent() {
        let _ = open_in_system(&dir.to_string_lossy());
    }
    Ok(InstallerLaunchOutcome::UpdatedInPlaceRestartRecommended(
        pkg.file_path.display().to_string(),
    ))
}

fn find_install_sh(root: &Path) -> Option<PathBuf> {
    let direct = root.join("install.sh");
    if direct.exists() {
        return Some(direct);
    }
    for entry in fs::read_dir(root).ok()?.flatten() {
        let p = entry.path();
        if p.is_dir() && p.join("install.sh").exists() {
            return Some(p.join("install.sh"));
        }
    }
    None
}

/// Ouvre une URL (`https://...`) ou un dossier local via le gestionnaire du système d'exploitation.
pub fn open_in_system(target: &str) -> Result<()> {
    if cfg!(target_os = "windows") {
        Command::new("cmd")
            .args(["/C", "start", "", target])
            .spawn()?;
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(target).spawn()?;
    } else {
        Command::new("xdg-open").arg(target).spawn()?;
    }
    Ok(())
}

// ============================================================================
// Implémentation SHA-256 pure Rust conforme au standard NIST FIPS 180-4
// ============================================================================

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Calcule l'empreinte hexadécimale SHA-256 (64 caractères minuscules) d'un tampon d'octets.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0x00);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 64];
    for chunk in padded.as_chunks::<64>().0 {
        for (slot, word_bytes) in w.iter_mut().take(16).zip(chunk.as_chunks::<4>().0) {
            *slot = u32::from_be_bytes(*word_bytes);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for (&k_i, &w_i) in K256.iter().zip(w.iter()) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k_i)
                .wrapping_add(w_i);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{word:08x}");
    }
    out
}
