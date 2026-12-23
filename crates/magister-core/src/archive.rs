//! `archive` — Exportation sélective ou complète et importation d'archives `.zip` de textes JSON.
//!
//! Fonctionnalités :
//! - Écriture d'archives PKZIP standards (compression DEFLATE `flate2` + empreinte CRC-32 `crc32fast`,
//!   encodage de noms UTF-8 EFS) contenant les fichiers `.json` formatés de tous les textes sélectionnés.
//! - Lecture sécurisée d'archives `.zip` via le répertoire central (*Central Directory*), compatible avec
//!   les méthodes *Stored* (`0`) et *Deflate* (`8`), vérification stricte du CRC-32 et protection
//!   contre les bombes de décompression (*zip bombs*) et traversées de chemin.
//! - Aperçu sans effet de bord (`inspect_text_archive`) et importation transactionnelle avec politique
//!   de résolution des doublons (`ArchiveConflictPolicy::Overwrite` ou `SkipExisting`).

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use serde_json::Value;

use crate::error::{MagisterError, Result};
use crate::models::{TextDocument, TextSummary};
use crate::storage::StorageBackend;

const ZIP_LOCAL_FILE_HEADER_SIG: u32 = 0x0403_4b50;
const ZIP_CENTRAL_DIR_HEADER_SIG: u32 = 0x0201_4b50;
const ZIP_END_OF_CENTRAL_DIR_SIG: u32 = 0x0605_4b50;

const ZIP_VERSION_20: u16 = 20;
const ZIP_FLAG_UTF8: u16 = 0x0800;
const ZIP_METHOD_STORED: u16 = 0;
const ZIP_METHOD_DEFLATE: u16 = 8;

/// Taille maximale décompressée autorisée pour un seul fichier JSON d'une archive (64 Mio).
const MAX_SINGLE_ENTRY_BYTES: usize = 64 * 1024 * 1024;
/// Taille maximale cumulée décompressée autorisée pour une archive entière (256 Mio).
const MAX_TOTAL_UNCOMPRESSED_BYTES: usize = 256 * 1024 * 1024;

/// Politique de gestion des textes dont l'identifiant (`id`) est déjà présent dans la base locale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ArchiveConflictPolicy {
    /// Met à jour / remplace les textes existants partageant le même `id`.
    #[default]
    Overwrite,
    /// Conserve intacts les textes déjà présents et n'importe que les nouveaux `id`.
    SkipExisting,
}

/// Bilan d'une exportation vers une archive `.zip`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveExportReport {
    pub archive_path: PathBuf,
    pub exported_count: usize,
    pub exported_ids: Vec<String>,
    pub archive_size_bytes: u64,
}

/// Résultat de l'inspection préalable d'une archive `.zip` (sans écriture en base).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveInspection {
    pub summaries: Vec<TextSummary>,
    /// Association `text_id -> nom du dossier` pour les textes rattachés à un dossier dans l'archive.
    pub folder_by_id: BTreeMap<String, String>,
    /// Liste triée et dédupliquée des noms de dossiers détectés dans l'archive.
    pub detected_folders: Vec<String>,
}

/// Bilan détaillé d'une importation d'archive `.zip` dans un `StorageBackend`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArchiveImportReport {
    pub imported_new: usize,
    pub overwritten: usize,
    pub skipped_existing: usize,
    pub created_folders: usize,
    pub created_folder_names: Vec<String>,
    pub imported_ids: Vec<String>,
}

impl ArchiveImportReport {
    /// Nombre total de textes enregistrés ou mis à jour au cours de l'importation.
    pub fn total_saved(&self) -> usize {
        self.imported_new + self.overwritten
    }
}

/// Garantit que le chemin de destination porte l'extension `.zip`.
pub fn ensure_zip_extension(path: impl AsRef<Path>) -> PathBuf {
    let p = path.as_ref();
    let has_zip_ext = p
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("zip"));
    if has_zip_ext {
        p.to_path_buf()
    } else {
        p.with_extension("zip")
    }
}

/// Exporte tous les textes correspondant à `selected_ids` depuis `storage` dans une archive `.zip`.
pub fn export_texts_to_zip<S: StorageBackend + ?Sized>(
    storage: &S,
    selected_ids: &[String],
    dest_path: impl AsRef<Path>,
) -> Result<ArchiveExportReport> {
    if selected_ids.is_empty() {
        return Err(MagisterError::Validation(
            "Nullus textus ad exportandum selectus est.".to_string(),
        ));
    }

    let mut seen = HashSet::with_capacity(selected_ids.len());
    let mut docs = Vec::with_capacity(selected_ids.len());
    let mut exported_ids = Vec::with_capacity(selected_ids.len());

    for id in selected_ids {
        let trimmed = id.trim();
        if trimmed.is_empty() || !seen.insert(trimmed.to_string()) {
            continue;
        }
        let doc = storage
            .get_text(trimmed)?
            .ok_or_else(|| MagisterError::NotFound(trimmed.to_string()))?;
        exported_ids.push(doc.id.clone());
        docs.push(doc);
    }

    if docs.is_empty() {
        return Err(MagisterError::Validation(
            "Nullus textus validus ad exportandum selectus est.".to_string(),
        ));
    }

    let archive_path = ensure_zip_extension(dest_path);
    if let Some(parent) = archive_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }

    let zip_bytes = export_documents_to_zip_bytes(&docs)?;
    fs::write(&archive_path, &zip_bytes)?;

    Ok(ArchiveExportReport {
        archive_path,
        exported_count: docs.len(),
        exported_ids,
        archive_size_bytes: zip_bytes.len() as u64,
    })
}

/// Exporte l'intégralité de la bibliothèque de textes présente dans `storage` vers une archive `.zip`.
pub fn export_all_texts_to_zip<S: StorageBackend + ?Sized>(
    storage: &S,
    dest_path: impl AsRef<Path>,
) -> Result<ArchiveExportReport> {
    let all_ids: Vec<String> = storage.list_texts()?.into_iter().map(|t| t.id).collect();
    export_texts_to_zip(storage, &all_ids, dest_path)
}

/// Sérialise une tranche de [`TextDocument`] en octets d'une archive `.zip` standard (un `.json` par texte).
pub fn export_documents_to_zip_bytes(docs: &[TextDocument]) -> Result<Vec<u8>> {
    if docs.is_empty() {
        return Err(MagisterError::Validation(
            "Nullus textus ad exportandum datus est.".to_string(),
        ));
    }
    if docs.len() > usize::from(u16::MAX) {
        return Err(MagisterError::Validation(
            "Numerus textuum modum archivi ZIP excedit (max 65535).".to_string(),
        ));
    }

    let mut used_names = HashSet::with_capacity(docs.len());
    let mut entries: Vec<(String, Vec<u8>)> = Vec::with_capacity(docs.len());

    for raw_doc in docs {
        let mut normalized = raw_doc.clone();
        normalized.normalize(None);
        let entry_name = build_entry_filename(&normalized, &mut used_names);
        let json_bytes = serde_json::to_vec_pretty(&normalized)?;
        entries.push((entry_name, json_bytes));
    }

    write_zip_entries(&entries)
}

/// Inspecte une archive `.zip` sur disque et retourne les résumés des textes JSON valides qu'elle contient
/// ainsi que les dossiers détectés (`folder` / `folderName` / `dossier`).
pub fn inspect_text_archive(zip_path: impl AsRef<Path>) -> Result<ArchiveInspection> {
    let zip_bytes = fs::read(zip_path.as_ref())?;
    let docs = parse_documents_from_zip_bytes(&zip_bytes)?;
    let summaries = docs.iter().map(TextDocument::summary).collect();
    let mut folder_by_id = BTreeMap::new();
    let mut folder_set = std::collections::BTreeSet::new();
    for doc in &docs {
        if let Some(name) = doc
            .folder
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            folder_by_id.insert(doc.id.clone(), name.to_string());
            folder_set.insert(name.to_string());
        }
    }
    Ok(ArchiveInspection {
        summaries,
        folder_by_id,
        detected_folders: folder_set.into_iter().collect(),
    })
}

/// Importe dans `storage` tous les textes JSON valides contenus dans l'archive `.zip` située à `zip_path`.
pub fn import_texts_from_zip<S: StorageBackend + ?Sized>(
    storage: &S,
    zip_path: impl AsRef<Path>,
    policy: ArchiveConflictPolicy,
) -> Result<ArchiveImportReport> {
    let zip_bytes = fs::read(zip_path.as_ref())?;
    import_texts_from_zip_bytes(storage, &zip_bytes, policy)
}

/// Importe dans `storage` tous les textes JSON valides contenus dans un tampon mémoire `.zip`.
/// Résout automatiquement les dossiers spécifiés via `"folder"` (création si absent, réutilisation
/// insensible à la casse si existant) et préserve l'ordre relatif des textes importés.
pub fn import_texts_from_zip_bytes<S: StorageBackend + ?Sized>(
    storage: &S,
    zip_bytes: &[u8],
    policy: ArchiveConflictPolicy,
) -> Result<ArchiveImportReport> {
    let mut indexed_docs: Vec<(usize, TextDocument)> = parse_documents_from_zip_bytes(zip_bytes)?
        .into_iter()
        .enumerate()
        .collect();
    indexed_docs.sort_by_key(|(idx, doc)| (doc.sort_order.unwrap_or(i64::MAX), *idx));

    let mut known_folders: HashSet<String> = storage
        .list_folders()?
        .into_iter()
        .map(|f| f.name.trim().to_lowercase())
        .collect();

    let mut imported_new = 0_usize;
    let mut overwritten = 0_usize;
    let mut skipped_existing = 0_usize;
    let mut created_folder_names = Vec::new();
    let mut imported_ids = Vec::new();

    for (_, mut doc) in indexed_docs {
        let already_exists = storage.get_text(&doc.id)?.is_some();
        let should_write = match (already_exists, policy) {
            (true, ArchiveConflictPolicy::SkipExisting) => {
                skipped_existing += 1;
                false
            }
            (true, ArchiveConflictPolicy::Overwrite) => {
                overwritten += 1;
                true
            }
            (false, _) => {
                imported_new += 1;
                true
            }
        };

        if !should_write {
            continue;
        }

        // Laisser le moteur de stockage attribuer un `sort_order` sans collision avec l'existant,
        // tout en conservant l'ordre relatif grâce au tri préalable ci-dessus.
        doc.sort_order = None;

        if let Some(folder_name) = doc
            .folder
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
        {
            let key = folder_name.to_lowercase();
            if known_folders.insert(key) {
                created_folder_names.push(folder_name);
            }
        }

        let saved = storage.import_text_document(&doc)?;
        let _ = storage.mark_seeded_item(&saved.id);
        imported_ids.push(saved.id);
    }

    let created_folders = created_folder_names.len();
    Ok(ArchiveImportReport {
        imported_new,
        overwritten,
        skipped_existing,
        created_folders,
        created_folder_names,
        imported_ids,
    })
}

/// Extrait et valide tous les [`TextDocument`] présents dans une archive `.zip` en mémoire.
pub fn parse_documents_from_zip_bytes(zip_bytes: &[u8]) -> Result<Vec<TextDocument>> {
    let raw_entries = read_zip_entries(zip_bytes)?;
    let mut docs = Vec::new();
    let mut seen_ids = HashSet::new();

    for (entry_path, data) in raw_entries {
        if is_ignored_archive_entry(&entry_path) {
            continue;
        }
        let path_obj = Path::new(&entry_path);
        let is_json = path_obj
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("json"));
        if !is_json {
            continue;
        }

        let val: Value = serde_json::from_slice(&data)?;
        if !val.is_object() || val.get("content").is_none() {
            // Ignorer proprement d'éventuels fichiers JSON annexes (ex. manifest.json, planner.json)
            continue;
        }

        let mut doc: TextDocument = serde_json::from_value(val)?;
        let stem = extract_fallback_id_from_stem(path_obj);
        doc.normalize(stem.as_deref());

        if doc.content.is_empty() {
            return Err(MagisterError::Validation(format!(
                "Fasciculus JSON '{entry_path}' in archivo ZIP vacuus est (deest 'content')."
            )));
        }

        // Si le même ID apparaît plusieurs fois dans l'archive, remplacer l'occurrence précédente en mémoire
        if seen_ids.insert(doc.id.clone()) {
            docs.push(doc);
        } else if let Some(existing) = docs.iter_mut().find(|d| d.id == doc.id) {
            *existing = doc;
        }
    }

    if docs.is_empty() {
        return Err(MagisterError::Validation(
            "Nullus textus JSON validus in archivo ZIP inventus est.".to_string(),
        ));
    }

    Ok(docs)
}

fn is_ignored_archive_entry(entry_path: &str) -> bool {
    let normalized = entry_path.replace('\\', "/");
    if normalized.ends_with('/') || normalized.starts_with("__MACOSX/") {
        return true;
    }
    let path = Path::new(&normalized);
    for comp in path.components() {
        if let Component::Normal(os) = comp {
            if let Some(s) = os.to_str() {
                if s == "__MACOSX" || s == "exercises" || s.starts_with('.') {
                    return true;
                }
            }
        }
    }
    false
}

fn extract_fallback_id_from_stem(path: &Path) -> Option<String> {
    let stem = path.file_stem()?.to_str()?.trim();
    if stem.is_empty() {
        return None;
    }
    // Si le nom du fichier a été généré sous la forme `<slug>__<id>.json`, extraire `<id>` en priorité
    if let Some((_, right)) = stem.rsplit_once("__") {
        if !right.trim().is_empty() {
            return Some(right.trim().to_string());
        }
    }
    Some(stem.to_string())
}

fn build_entry_filename(doc: &TextDocument, used_names: &mut HashSet<String>) -> String {
    let safe_id = sanitize_id(&doc.id);
    let slug = ascii_slug(&doc.title, 40);

    let file_base = if slug.is_empty() || safe_id.to_ascii_lowercase().contains(&slug) {
        safe_id
    } else {
        format!("{slug}__{safe_id}")
    };

    let folder_prefix = doc
        .folder
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|name| {
            let f_slug = ascii_slug(name, 40);
            if f_slug.is_empty() {
                sanitize_id(name)
            } else {
                f_slug
            }
        });

    let base = match folder_prefix {
        Some(dir) => format!("{dir}/{file_base}"),
        None => file_base,
    };

    let mut candidate = format!("{base}.json");
    let mut counter = 2_usize;
    while !used_names.insert(candidate.to_ascii_lowercase()) {
        candidate = format!("{base}_{counter}.json");
        counter += 1;
    }
    candidate
}

fn sanitize_id(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "textus".to_string()
    } else {
        trimmed.to_string()
    }
}

fn ascii_slug(title: &str, max_len: usize) -> String {
    let mut out = String::new();
    let mut prev_dash = true;

    for ch in title.chars() {
        let mapped: Option<&str> = match ch {
            'a'..='z' | '0'..='9' => None,
            'A'..='Z' => None,
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'À' | 'Á' | 'Â' | 'Ä' | 'Ā' => {
                Some("a")
            }
            'æ' | 'Æ' => Some("ae"),
            'ç' | 'Ç' => Some("c"),
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ĕ' | 'È' | 'É' | 'Ê' | 'Ë' | 'Ē' => Some("e"),
            'ì' | 'í' | 'î' | 'ï' | 'ī' | 'ĭ' | 'Ì' | 'Í' | 'Î' | 'Ï' | 'Ī' => Some("i"),
            'ñ' | 'Ñ' => Some("n"),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ō' | 'ŏ' | 'Ò' | 'Ó' | 'Ô' | 'Ö' | 'Ō' => {
                Some("o")
            }
            'œ' | 'Œ' => Some("oe"),
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ŭ' | 'Ù' | 'Ú' | 'Û' | 'Ü' | 'Ū' => Some("u"),
            'ý' | 'ÿ' | 'ȳ' | 'Ý' => Some("y"),
            'ß' => Some("ss"),
            _ => Some("-"),
        };

        match mapped {
            None => {
                out.push(ch.to_ascii_lowercase());
                prev_dash = false;
            }
            Some("-") => {
                if !prev_dash && !out.is_empty() {
                    out.push('-');
                    prev_dash = true;
                }
            }
            Some(letters) => {
                out.push_str(letters);
                prev_dash = false;
            }
        }

        if out.len() >= max_len {
            break;
        }
    }

    out.trim_matches('-').to_string()
}

// ============================================================================
// Implémentation PKZIP pure Rust (DEFLATE + Stored + CRC-32)
// ============================================================================

struct ZipCentralRecord {
    name_bytes: Vec<u8>,
    crc32: u32,
    compressed_size: u32,
    uncompressed_size: u32,
    local_header_offset: u32,
    dos_time: u16,
    dos_date: u16,
}

fn current_dos_datetime() -> (u16, u16) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if secs == 0 {
        // 1980-01-01 00:00:00
        return (0, (1 << 5) | 1);
    }

    let days = (secs / 86_400) as i64;
    let rem_secs = (secs % 86_400) as u32;
    let hour = (rem_secs / 3600) as u16;
    let minute = ((rem_secs % 3600) / 60) as u16;
    let second_div2 = ((rem_secs % 60) / 2) as u16;

    // Algorithme civil de Howard Hinnant (jours depuis 1970-01-01 -> année/mois/jour UTC)
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u32;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + i64::from(m <= 2)).clamp(1980, 2107) as u16;

    let dos_time = ((hour & 0x1F) << 11) | ((minute & 0x3F) << 5) | (second_div2 & 0x1F);
    let dos_date = (((year - 1980) & 0x7F) << 9) | (((m as u16) & 0x0F) << 5) | ((d as u16) & 0x1F);
    (dos_time, dos_date)
}

fn write_zip_entries(entries: &[(String, Vec<u8>)]) -> Result<Vec<u8>> {
    let (dos_time, dos_date) = current_dos_datetime();
    let mut out = Vec::new();
    let mut records = Vec::with_capacity(entries.len());

    for (raw_name, uncompressed) in entries {
        let clean_name = raw_name.replace('\\', "/").trim_start_matches('/').to_string();
        let name_bytes = clean_name.into_bytes();
        if name_bytes.is_empty() || name_bytes.len() > usize::from(u16::MAX) {
            return Err(MagisterError::Validation(
                "Nomen fasciculi in archivo ZIP invalidum est.".to_string(),
            ));
        }
        if uncompressed.len() > u32::MAX as usize {
            return Err(MagisterError::Validation(
                "Magnitudo fasciculi modum ZIP 32-bit excedit.".to_string(),
            ));
        }

        let crc32 = crc32fast::hash(uncompressed);
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(uncompressed)?;
        let compressed = encoder.finish()?;

        if out.len() > u32::MAX as usize {
            return Err(MagisterError::Validation(
                "Magnitudo archivi ZIP modum 32-bit excedit.".to_string(),
            ));
        }
        let local_header_offset = out.len() as u32;
        let compressed_size = compressed.len() as u32;
        let uncompressed_size = uncompressed.len() as u32;
        let name_len = name_bytes.len() as u16;

        // Local File Header (30 octets + nom)
        out.extend_from_slice(&ZIP_LOCAL_FILE_HEADER_SIG.to_le_bytes());
        out.extend_from_slice(&ZIP_VERSION_20.to_le_bytes());
        out.extend_from_slice(&ZIP_FLAG_UTF8.to_le_bytes());
        out.extend_from_slice(&ZIP_METHOD_DEFLATE.to_le_bytes());
        out.extend_from_slice(&dos_time.to_le_bytes());
        out.extend_from_slice(&dos_date.to_le_bytes());
        out.extend_from_slice(&crc32.to_le_bytes());
        out.extend_from_slice(&compressed_size.to_le_bytes());
        out.extend_from_slice(&uncompressed_size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra field length
        out.extend_from_slice(&name_bytes);
        out.extend_from_slice(&compressed);

        records.push(ZipCentralRecord {
            name_bytes,
            crc32,
            compressed_size,
            uncompressed_size,
            local_header_offset,
            dos_time,
            dos_date,
        });
    }

    if out.len() > u32::MAX as usize {
        return Err(MagisterError::Validation(
            "Magnitudo archivi ZIP modum 32-bit excedit.".to_string(),
        ));
    }
    let central_dir_offset = out.len() as u32;

    for rec in &records {
        let name_len = rec.name_bytes.len() as u16;
        // Central Directory File Header (46 octets + nom)
        out.extend_from_slice(&ZIP_CENTRAL_DIR_HEADER_SIG.to_le_bytes());
        out.extend_from_slice(&ZIP_VERSION_20.to_le_bytes()); // version made by
        out.extend_from_slice(&ZIP_VERSION_20.to_le_bytes()); // version needed
        out.extend_from_slice(&ZIP_FLAG_UTF8.to_le_bytes());
        out.extend_from_slice(&ZIP_METHOD_DEFLATE.to_le_bytes());
        out.extend_from_slice(&rec.dos_time.to_le_bytes());
        out.extend_from_slice(&rec.dos_date.to_le_bytes());
        out.extend_from_slice(&rec.crc32.to_le_bytes());
        out.extend_from_slice(&rec.compressed_size.to_le_bytes());
        out.extend_from_slice(&rec.uncompressed_size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra field length
        out.extend_from_slice(&0u16.to_le_bytes()); // file comment length
        out.extend_from_slice(&0u16.to_le_bytes()); // disk number start
        out.extend_from_slice(&0u16.to_le_bytes()); // internal file attributes
        out.extend_from_slice(&0u32.to_le_bytes()); // external file attributes
        out.extend_from_slice(&rec.local_header_offset.to_le_bytes());
        out.extend_from_slice(&rec.name_bytes);
    }

    let central_dir_size = (out.len() as u32).saturating_sub(central_dir_offset);
    let total_entries = records.len() as u16;

    // End of Central Directory Record (22 octets)
    out.extend_from_slice(&ZIP_END_OF_CENTRAL_DIR_SIG.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // number of this disk
    out.extend_from_slice(&0u16.to_le_bytes()); // disk with central dir
    out.extend_from_slice(&total_entries.to_le_bytes());
    out.extend_from_slice(&total_entries.to_le_bytes());
    out.extend_from_slice(&central_dir_size.to_le_bytes());
    out.extend_from_slice(&central_dir_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // archive comment length

    Ok(out)
}

fn read_u16_le(buf: &[u8], offset: usize) -> Result<u16> {
    let slice = buf.get(offset..offset + 2).ok_or_else(|| {
        MagisterError::Validation("Archivum ZIP truncatum aut corruptum est.".to_string())
    })?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(buf: &[u8], offset: usize) -> Result<u32> {
    let slice = buf.get(offset..offset + 4).ok_or_else(|| {
        MagisterError::Validation("Archivum ZIP truncatum aut corruptum est.".to_string())
    })?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn find_eocd_offset(buf: &[u8]) -> Result<usize> {
    if buf.len() < 22 {
        return Err(MagisterError::Validation(
            "Fasciculus non est archivum ZIP validum (nimis brevis).".to_string(),
        ));
    }
    let min_offset = buf.len().saturating_sub(22 + usize::from(u16::MAX));
    let mut pos = buf.len() - 22;
    loop {
        if read_u32_le(buf, pos)? == ZIP_END_OF_CENTRAL_DIR_SIG {
            let comment_len = usize::from(read_u16_le(buf, pos + 20)?);
            if pos + 22 + comment_len == buf.len() {
                return Ok(pos);
            }
        }
        if pos == min_offset {
            break;
        }
        pos -= 1;
    }
    Err(MagisterError::Validation(
        "Fasciculus non est archivum ZIP validum (index centralis deest).".to_string(),
    ))
}

fn read_zip_entries(buf: &[u8]) -> Result<Vec<(String, Vec<u8>)>> {
    let eocd_pos = find_eocd_offset(buf)?;
    let disk_num = read_u16_le(buf, eocd_pos + 4)?;
    let cd_disk = read_u16_le(buf, eocd_pos + 6)?;
    if disk_num != 0 || cd_disk != 0 {
        return Err(MagisterError::Validation(
            "Archiva ZIP in plures discos divisa non sustinentur.".to_string(),
        ));
    }

    let total_entries = usize::from(read_u16_le(buf, eocd_pos + 10)?);
    let cd_size = read_u32_le(buf, eocd_pos + 12)? as usize;
    let cd_offset = read_u32_le(buf, eocd_pos + 16)? as usize;

    if cd_offset.checked_add(cd_size).is_none_or(|end| end > eocd_pos) {
        return Err(MagisterError::Validation(
            "Archivum ZIP corruptum est (limites indicis centralis invalidi).".to_string(),
        ));
    }

    let mut out = Vec::with_capacity(total_entries);
    let mut cumulative_uncompressed = 0_usize;
    let mut cursor = cd_offset;

    for _ in 0..total_entries {
        if read_u32_le(buf, cursor)? != ZIP_CENTRAL_DIR_HEADER_SIG {
            return Err(MagisterError::Validation(
                "Archivum ZIP corruptum est (signum capitis centralis invalidum).".to_string(),
            ));
        }

        let flags = read_u16_le(buf, cursor + 8)?;
        if (flags & 0x0001) != 0 {
            return Err(MagisterError::Validation(
                "Archivum ZIP clave secreta (encrypted) protectum legi non potest.".to_string(),
            ));
        }

        let method = read_u16_le(buf, cursor + 10)?;
        let expected_crc = read_u32_le(buf, cursor + 16)?;
        let compressed_size = read_u32_le(buf, cursor + 20)? as usize;
        let uncompressed_size = read_u32_le(buf, cursor + 24)? as usize;
        let name_len = usize::from(read_u16_le(buf, cursor + 28)?);
        let extra_len = usize::from(read_u16_le(buf, cursor + 30)?);
        let comment_len = usize::from(read_u16_le(buf, cursor + 32)?);
        let local_header_offset = read_u32_le(buf, cursor + 42)? as usize;

        let name_start = cursor + 46;
        let name_end = name_start.checked_add(name_len).ok_or_else(|| {
            MagisterError::Validation("Archivum ZIP corruptum est.".to_string())
        })?;
        let next_cursor = name_end
            .checked_add(extra_len)
            .and_then(|v| v.checked_add(comment_len))
            .ok_or_else(|| MagisterError::Validation("Archivum ZIP corruptum est.".to_string()))?;
        if next_cursor > cd_offset + cd_size {
            return Err(MagisterError::Validation(
                "Archivum ZIP truncatum est in indice centrali.".to_string(),
            ));
        }

        let entry_name = String::from_utf8_lossy(&buf[name_start..name_end]).into_owned();
        cursor = next_cursor;

        // Défense en profondeur contre tout composant `..`
        let normalized_name = entry_name.replace('\\', "/");
        if Path::new(&normalized_name)
            .components()
            .any(|c| matches!(c, Component::ParentDir))
        {
            return Err(MagisterError::Validation(format!(
                "Via fasciculi illicita in archivo ZIP : '{entry_name}'"
            )));
        }

        // Ignorer les répertoires
        if normalized_name.ends_with('/') {
            continue;
        }

        if uncompressed_size > MAX_SINGLE_ENTRY_BYTES {
            return Err(MagisterError::Validation(format!(
                "Fasciculus '{entry_name}' nimis magnus est (> 64 MiB)."
            )));
        }
        cumulative_uncompressed = cumulative_uncompressed
            .checked_add(uncompressed_size)
            .filter(|&tot| tot <= MAX_TOTAL_UNCOMPRESSED_BYTES)
            .ok_or_else(|| {
                MagisterError::Validation(
                    "Magnitudo totalis archivi ZIP limitem securitatis (256 MiB) excedit."
                        .to_string(),
                )
            })?;

        // Lecture de l'en-tête local pour connaître la longueur exacte du champ extra local
        if read_u32_le(buf, local_header_offset)? != ZIP_LOCAL_FILE_HEADER_SIG {
            return Err(MagisterError::Validation(
                "Archivum ZIP corruptum est (signum capitis localis invalidum).".to_string(),
            ));
        }
        let local_name_len = usize::from(read_u16_le(buf, local_header_offset + 26)?);
        let local_extra_len = usize::from(read_u16_le(buf, local_header_offset + 28)?);
        let data_start = local_header_offset
            .checked_add(30)
            .and_then(|v| v.checked_add(local_name_len))
            .and_then(|v| v.checked_add(local_extra_len))
            .ok_or_else(|| MagisterError::Validation("Archivum ZIP corruptum est.".to_string()))?;
        let data_end = data_start
            .checked_add(compressed_size)
            .filter(|&end| end <= buf.len())
            .ok_or_else(|| {
                MagisterError::Validation(
                    "Archivum ZIP truncatum est in datis compressis.".to_string(),
                )
            })?;

        let compressed_slice = &buf[data_start..data_end];
        let decompressed = match method {
            ZIP_METHOD_STORED => {
                if compressed_slice.len() != uncompressed_size {
                    return Err(MagisterError::Validation(format!(
                        "Magnitudo fasciculi '{entry_name}' in archivo ZIP non congruit."
                    )));
                }
                compressed_slice.to_vec()
            }
            ZIP_METHOD_DEFLATE => {
                let decoder = DeflateDecoder::new(compressed_slice);
                let mut limited = decoder.take((MAX_SINGLE_ENTRY_BYTES as u64) + 1);
                let mut decoded = Vec::with_capacity(uncompressed_size.min(1024 * 1024));
                limited.read_to_end(&mut decoded)?;
                if decoded.len() > MAX_SINGLE_ENTRY_BYTES {
                    return Err(MagisterError::Validation(format!(
                        "Fasciculus '{entry_name}' limitem decompressionis (64 MiB) excedit."
                    )));
                }
                if decoded.len() != uncompressed_size {
                    return Err(MagisterError::Validation(format!(
                        "Magnitudo decompressa fasciculi '{entry_name}' non congruit."
                    )));
                }
                decoded
            }
            other => {
                return Err(MagisterError::Validation(format!(
                    "Modus compressionis ZIP ({other}) non sustinetur pro '{entry_name}'."
                )));
            }
        };

        let actual_crc = crc32fast::hash(&decompressed);
        if actual_crc != expected_crc {
            return Err(MagisterError::Validation(format!(
                "Signum integritatis CRC-32 non congruit pro '{entry_name}'."
            )));
        }

        out.push((normalized_name, decompressed));
    }

    Ok(out)
}
