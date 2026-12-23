# Documentation Technique — Linguae Magister (Rust Native Desktop)

## Table des Matières

1. [Présentation Générale](#1-présentation-générale)
2. [Arborescence Complète du Projet](#2-arborescence-complète-du-projet)
3. [Noyau Métier (`magister-core`)](#3-noyau-métier-magister-core)
   - [3.1 Modèles & Rétrocompatibilité JSON](#31-modèles--rétrocompatibilité-json)
   - [3.2 Isolation des Chemins OS (`paths.rs`)](#32-isolation-des-chemins-os-pathsrs)
   - [3.3 Persistance Hybride, Migrations SQLite & Sauvegardes (`storage/`)](#33-persistance-hybride-migrations-sqlite--sauvegardes-storage)
   - [3.4 Système Leitner & Banque de 900 Exercices (`leitner.rs`, `exercises.rs`)](#34-système-leitner--banque-de-900-exercices-leitnerrs-exercisesrs)
   - [3.5 Moteur des Fastes Romains (`roman_calendar.rs`)](#35-moteur-des-fastes-romains-roman_calendarrs)
   - [3.6 Intégration IA Gemini & OCR Multimodal (`gemini.rs`)](#36-intégration-ia-gemini--ocr-multimodal-geminirs)
   - [3.7 Mises à Jour Assistées & SHA-256 (`updater.rs`)](#37-mises-à-jour-assistées--sha-256-updaterrs)
4. [Application Desktop GPU (`magister-app`)](#4-application-desktop-gpu-magister-app)
   - [4.1 Identité Visuelle Humaniste, Polices & Vectoriel SVG](#41-identité-visuelle-humaniste-polices--vectoriel-svg)
   - [4.2 Algorithme d'Interlignage Zéro Layout-Shift](#42-algorithme-dinterlignage-zéro-layout-shift)
   - [4.3 Architecture Réactive Elm (`State` / `Message` / `Task`)](#43-architecture-réactive-elm-state--message--task)
5. [Packaging, Installateurs & Pipeline CI/CD](#5-packaging-installateurs--pipeline-cicd)
6. [Format des Données JSON](#6-format-des-données-json)
7. [Commandes de Développement & Suite de Tests](#7-commandes-de-développement--suite-de-tests)

---

## 1. Présentation Générale

**Linguae Magister** est une plateforme d'étude des langues anciennes et modernes distribuée sous la forme d'un **exécutable de bureau natif autonome** écrit intégralement en Rust. Initialement prototypée sous Next.js (`v0.1.0`), l'application a été entièrement réécrite afin d'éliminer toute dépendance à Node.js, au navigateur ou à des modules C externes, tout en offrant un rendu GPU fluide à 60 FPS, une interface 100 % en latin humaniste et un fonctionnement hors-ligne complet.

---

## 2. Arborescence Complète du Projet

```text
LinguaeMagister/
├── Cargo.toml                        # Définition du workspace Cargo
├── .gitattributes                    # Normalisation LF (.sh) / CRLF (.ps1, .iss)
├── .github/workflows/
│   └── release.yml                   # Pipeline CI/CD (Clippy, tests, installateurs Win/Linux, Release)
├── README.md                         # Guide utilisateur et démarrage rapide
├── documentation.md                  # Présente référence technique détaillée
├── PLAN_REFACTO_RUST.md              # Journal d'architecture et feuille de route (Phases 0 à 8)
├── rapport_conception.md             # Étude de cas humaniste initiale et synthèse d'évolution
├── De_Oratore_1.json                 # Texte de référence (embarqué aussi dans le binaire)
├── database.db                       # Base SQLite locale utilisée en mode développement
├── assets/
│   ├── icon.ico                      # Icône multi-résolution Windows (16/32/48/256 px)
│   ├── fonts/                        # Polices OFL embarquées (Cardo Regular/Bold/Italic, Outfit)
│   └── logos/                        # Sceau officiel Sigillum Aldinum (PNG + SVG) & 3 variantes sauvegardées
├── installer/
│   ├── windows/
│   │   ├── linguae-magister.iss      # Script d'installation Inno Setup 6 (espace utilisateur)
│   │   └── build-installer.ps1       # Générateur Windows (.exe, .zip et SHA256SUMS.txt)
│   └── linux/
│       ├── install.sh                # Installateur / updater conforme XDG (~/.local/bin)
│       └── package-linux.sh          # Générateur d'archive Linux (.tar.gz et SHA256SUMS.txt)
├── crates/
│   ├── magister-core/                # Bibliothèque métier pure (100 % indépendante de l'UI)
│   │   ├── src/
│   │   │   ├── lib.rs
│   │   │   ├── archive.rs            # Export sélectif/complet et import d'archives .zip de textes JSON
│   │   │   ├── error.rs              # MagisterError unifié (messages latins)
│   │   │   ├── models.rs             # TextDocument, Paragraph, Token, WeeklyPlannerState, GrammarExercise
│   │   │   ├── languages.rs          # Catalogue des 7 langues (lat, grc, deu, ita, ell, fra, eng)
│   │   │   ├── text_ops.rs           # Segmentation texte brut -> tokens, ponctuation, fusion
│   │   │   ├── leitner.rs            # Répétition espacée à 5 boîtes & tirage pondéré sans remise
│   │   │   ├── exercises.rs          # Chargement statique et validation des 900 exercices JSON
│   │   │   ├── roman_calendar.rs     # Moteur historique & philologique des Fasti Romani (4 époques, AUC)
│   │   │   ├── paths.rs              # Isolation des répertoires OS (%APPDATA%, XDG, Portable, Dev)
│   │   │   ├── updater.rs            # Mises à jour GitHub Releases + SHA-256 FIPS 180-4 + lancement assisté
│   │   │   ├── gemini.rs             # Client asynchrone Gemini (génération, gloses par lots & Vision OCR)
│   │   │   └── storage/
│   │   │       ├── mod.rs            # Trait StorageBackend, corpus embarqué & orchestrateur DualStorage
│   │   │       ├── sqlite.rs         # Backend rusqlite bundled + migrations PRAGMA user_version + backups
│   │   │       └── json_fs.rs        # Backend de secours sur fichiers JSON
│   │   └── tests/
│   │       ├── archive_export_import.rs # Tests export partiel/complet, import .zip, CRC-32 & conflits
│   │       ├── integration_corpus.rs # Tests corpus, DualStorage, Leitner et Fasti Romani
│   │       ├── gemini_client.rs      # Tests génération, gloses par lots et import OCR multi-images
│   │       └── packaging_and_updates.rs # Tests chemins OS, migrations/backups SQLite et SHA-256 updater
│   └── magister-app/                 # Exécutable Desktop GPU (Iced 0.13)
│       ├── build.rs                  # Intégration de l'icône Windows via embed-resource
│       └── src/
│           ├── main.rs               # Point d'entrée, état global MagisterApp, tâches Tokio & tests UI
│           ├── state.rs              # ActiveTab, RomanCalendarState, QuizSession, ActiveModal
│           ├── theme.rs              # Palettes Parchemin (Lux) & Cuivre (Nox), styles de widgets
│           └── views/
│               ├── header.rs         # Bandeau global en latin + SVG Sigillum + badge version/update
│               ├── home.rs           # Portail Atrium (5 cartes d'activité)
│               ├── reader.rs         # Lectio Litterarum & flux interlinéaire
│               ├── calendar.rs       # Fasti Romani (phrase latine, slider historique, grille cliquable)
│               ├── modals.rs         # 6 modales superposées (Import/OCR, Generate, Edit, Merge, Delete, Update)
│               ├── planner.rs        # Ordo Hebdomadalis sur 7 jours
│               └── quiz.rs           # Arène QCM partagée (Déclinaisons & Conjugaisons)
└── data/
    ├── texts/                        # Corpus JSON de référence (embarqué à la compilation)
    └── exercises/                    # 900 exercices grammaticaux au format JSON pur
```

---

## 3. Noyau Métier (`magister-core`)

### 3.1 Modèles & Rétrocompatibilité JSON
Le désérialiseur personnalisé de `TextDocument` accepte indifféremment un champ `content` encodé sous forme de tableau JSON (`[{"type": "paragraph", ...}]`, format des fichiers `.json`) ou sous forme de chaîne JSON sérialisée (format de la colonne `TEXT` dans SQLite). `TextDocument::normalize` garantit un `id` valide (UUID v4 si absent), recalcule `word_count` (hors ponctuation pure) et détermine `has_interlinear`.

### 3.2 Isolation des Chemins OS (`paths.rs`)
Afin qu'un installateur ou une mise à jour ne puisse jamais écraser les données de l'utilisateur, `resolve_app_paths()` détermine automatiquement le mode d'exécution (`RuntimeDataMode`) :
1. **Variable explicite** `LINGUAE_MAGISTER_DATA_DIR` si définie.
2. **Mode Portable (`Portable`)** si un fichier marqueur `.portable` jouxte l'exécutable.
3. **Mode Développement (`DevWorkspace`)** si `Cargo.toml` et `crates/magister-core` sont détectés dans l'arborescence courante (`./database.db`).
4. **Mode Installé (`InstalledOsData`)** sinon :
   - **Windows** : `%APPDATA%\LinguaeMagister\` (`database.db`, `backups/`, `updates/`, `.env.local`).
   - **Linux / Unix (XDG)** : données dans `$XDG_DATA_HOME/linguae-magister` (`~/.local/share/linguae-magister`) et configuration dans `$XDG_CONFIG_HOME/linguae-magister` (`~/.config/linguae-magister`).
   - **macOS** : `~/Library/Application Support/LinguaeMagister`.

### 3.3 Persistance Hybride, Migrations SQLite & Sauvegardes (`storage/`)
`DualStorage` implémente le trait `StorageBackend` (`Send + Sync`) :
1. **Schéma SQLite versionné (`CURRENT_SCHEMA_VERSION = 3`)** via `PRAGMA user_version` :
   - **Version 1** : tables `texts`, `planner`, `leitner_progress`.
   - **Version 2** : tables `seeded_items (item_id PRIMARY KEY, seeded_at)` et `app_metadata (key PRIMARY KEY, value)` + index `idx_texts_source_lang`.
   - **Version 3** : table `folders (id, name, sortOrder)` (*Scrinia*), colonnes `texts.folderId` et `texts.sortOrder` + index `idx_texts_folder_order` et `idx_folders_order`.
2. **Sauvegarde automatique pré-migration** : lorsqu'une base existante d'une version antérieure (`user_version < CURRENT_SCHEMA_VERSION`) est ouverte, `SqliteStorage` copie d'abord le fichier vers `backups/database_v{old}_to_v{new}_{timestamp}.db` (en conservant automatiquement les 5 dernières sauvegardes) avant d'exécuter les migrations dans des transactions atomiques.
3. **Protection anti-rétrogradation** : si `user_version > CURRENT_SCHEMA_VERSION`, `SqliteStorage` lève `MagisterError::DatabaseNewerThanApp` sans modifier un seul octet du fichier.
4. **Corpus officiel embarqué & idempotent (`EMBEDDED_CORPUS` + `seeded_items`)** : les 3 textes de référence (*Cicéron*, *Ennius*, *Ἡ κόρη καὶ ἡ κίσσα*) sont compilés dans le binaire. Au premier lancement sur un poste vierge, ils sont insérés et marqués dans `seeded_items`. Si l'utilisateur supprime ensuite l'un de ces textes, une mise à jour ultérieure ne le réinsérera jamais, tandis que tout *nouveau* texte officiel ajouté dans une future version sera importé automatiquement.
5. **Mode secours (`JsonFileStorage`)** : bascule transparente sur fichiers JSON (`texts/*.json`, `planner.json`, `leitner.json`, `seeded_items.json`) si SQLite ne peut pas être ouvert.
6. **Export et import d'archives `.zip` (`archive.rs`)** :
   - **Export sélectif ou complet** (`export_texts_to_zip`, `export_all_texts_to_zip`) : génère une archive PKZIP standard (compression DEFLATE via `flate2` + somme de contrôle `crc32fast` + drapeau UTF-8) contenant un fichier `.json` formaté pour chaque texte sélectionné.
   - **Aperçu et import sécurisé** (`inspect_text_archive`, `import_texts_from_zip`) : lecture via le répertoire central (*Central Directory*) compatible *Stored* (`0`) et *Deflate* (`8`), vérification stricte du CRC-32, protection contre les *zip bombs* et traversées de chemin, avec politique au choix en cas d'identifiant déjà présent (`ArchiveConflictPolicy::Overwrite` ou `SkipExisting`).

### 3.4 Système Leitner & Banque de 900 Exercices (`leitner.rs`, `exercises.rs`)
Les 9 fichiers JSON de `data/exercises/` (400 déclinaisons et 500 conjugaisons) sont intégrés à la compilation via `include_str!` et validés structurellement :
- Chaque exercice occupe une boîte de `1` à `5` (défaut : `1`), avec un poids de tirage `poids = 6 - boîte` (`Arca I` = 5, `Arca V` = 1).
- Une bonne réponse promeut l'exercice (`min(boîte + 1, 5)`) ; une erreur le ramène en `Arca I`.

### 3.5 Moteur des Fastes Romains (`roman_calendar.rs`)
Modélise l'évolution historique et philologique du calendrier romain à travers 4 époques (`CalendarEra`) :
1. **`ArchaicRomulean`** : 10 mois (304 jours, de *Martius* à *December*).
2. **`RepublicanNuma`** : 12 mois pré-juliens (355 jours, mois pairs ramenés à 29 jours, *Februarius* à 28 jours).
3. **`JulianCaesar`** : réforme solaire de 709 `a.U.c.` (45 `a.Chr.n.`), 365/366 jours, *Quintilis* → *Iulius*, maintien de *Sextilis*.
4. **`AugustanModern`** : réforme de 746 `a.U.c.` (8 `a.Chr.n.`), *Sextilis* → *Augustus*, règle grégorienne à partir de 1582 `p.Chr.n.`.

Calcule pour chaque jour :
- Les **accords morphologiques exacts** des adjectifs de mois (1re/2e déclinaison `-as / -is` pour *Ianuarius, Februarius, Martius, Maius, Iunius, Iulius, Augustus* contre 3e déclinaison `-es / -ibus` pour *Aprilis, Quintilis, Sextilis, September, October, November, December*),
- Le **décompte inclusif romain** (*Kalendae*, *Nonae* le 7/5, *Idus* le 15/13, *pridie*, *ante diem <ordinal>*), ainsi que le véritable jour intercalaire bissextile du 24 février (*ante diem bis sextum Kalendas Martias*),
- Les lettres nundinales (`A`..`H`), les fêtes romaines notables et la conversion bidirectionnelle **AUC varronien (`1 a.U.c. = 753 a.Chr.n.`, sans an zéro) ↔ calendrier civil**.

### 3.6 Intégration IA Gemini & OCR Multimodal (`gemini.rs`)
`GeminiClient` interroge `gemini-2.5-flash` avec `responseMimeType: "application/json"` et `responseSchema` strict :
- **Sécurité** : clé transmise via l'en-tête HTTP `x-goog-api-key` marqué `sensitive` dans `reqwest` et masquée (`[REDACTED]`) dans `Debug`.
- **Découpage par lots & alignement résilient** : `generate_glosses_for_document` segmente les longs textes par lots (~180 tokens) et `align_glosses_to_tokens` applique une fenêtre glissante de 4 tokens afin d'absorber toute ponctuation isolée omise par le LLM sans décaler l'interligne.
- **Importation OCR multi-photos (`import_text_from_images`)** : pipeline en deux étapes :
  1. Envoi multimodal Base64 (`inlineData` PNG/JPEG/WebP) de toutes les photographies dans l'ordre avec un prompt paléographique dédié aux éditions anciennes (fusion des mots coupés en fin de ligne ou de page, normalisation des `ſ` longs et ligatures de la Renaissance, préservation du grec polytonique, retrait des titres courants/folios, application des instructions personnalisées de l'utilisateur).
  2. Génération automatique des gloses interlinéaires sur le document unifié.

### 3.7 Mises à Jour Assistées & SHA-256 (`updater.rs`)
Implémente la stratégie **Option A** sans dépendance cryptographique externe :
- Comparateur sémantique `SemVer` (`0.2.0 < 0.2.1 < 0.3.0-rc.1 < 0.3.0`).
- Implémentation pure Rust de **SHA-256 conforme au standard NIST FIPS 180-4** (`sha256_hex`), validée sur les vecteurs officiels NIST.
- Sélection automatique de l'installateur Windows (`.exe`) ou de l'archive Linux (`.tar.gz`), téléchargement de `SHA256SUMS.txt` et vérification stricte avant lancement : en cas de divergence (`ChecksumMismatch`), le fichier téléchargé est immédiatement détruit.
- Exécution non destructive : lancement de l'installateur Inno Setup en mode `/SILENT /CLOSEAPPLICATIONS /RESTARTAPPLICATIONS` sous Windows, ou extraction et appel de `sh ./install.sh --update` sous Linux.

---

## 4. Application Desktop GPU (`magister-app`)

### 4.1 Identité Visuelle Humaniste, Polices & Vectoriel SVG
- **Sceau officiel *Sigillum Aldinum*** : rendu en **SVG vectoriel pur** (`sigillum_mini.svg` via `iced::widget::svg`) dans le bandeau supérieur pour une netteté parfaite à toute échelle DPI, et intégré en multi-résolution dans l'exécutable Windows (`assets/icon.ico` via `embed-resource`). Les 4 propositions artistiques (*Sigillum Aldinum*, *Volumen Bilingue*, *Columna & Calamus*, *Noctua Minervae*) sont conservées dans `assets/logos/`.
- **Typographie** : polices **Cardo** (`Regular`, `Bold`, `Italic`) et **Outfit** embarquées via `include_bytes!`. Tous les widgets `text` utilisent `text::Shaping::Advanced` (`cosmic-text` + `rustybuzz`) pour un positionnement exact des diacritiques grecs combinés et des symboles typographiques (`×`, `↑`, `↓`, `★`).

### 4.2 Algorithme d'Interlignage Zéro Layout-Shift
Chaque paragraphe est rendu par un `row(cells).spacing(10).wrap()`, où chaque `Token` forme une colonne `[mot_original, glose]`. Lorsque `show_interlinear = false`, le widget `text` de la glose conserve sa chaîne, sa police et ses dimensions exactes mais reçoit `Color::TRANSPARENT` : les coordonnées `(x, y)` de chaque mot de la page demeurent identiques au pixel près.

### 4.3 Architecture Réactive Elm (`State` / `Message` / `Task`)
Toutes les entrées/sorties bloquantes ou réseau (dialogues natifs `rfd::AsyncFileDialog`, génération/OCR Gemini, interrogation GitHub Releases et téléchargement SHA-256) s'exécutent de façon asynchrone sur `tokio` via `iced::Task::perform`.

---

## 5. Packaging, Installateurs & Pipeline CI/CD

1. **Installateur Windows (`installer/windows/linguae-magister.iss` & `build-installer.ps1`)** :
   - Basé sur **Inno Setup 6** avec `AppId` constant et `PrivilegesRequired=lowest` (`%LOCALAPPDATA%\Programs\LinguaeMagister`).
   - Ne touche jamais à `%APPDATA%\LinguaeMagister\database.db` lors d'une installation ou mise à jour, et conserve les données personnelles par défaut lors d'une désinstallation (sauf confirmation explicite de l'utilisateur).
2. **Script Linux (`installer/linux/install.sh` & `package-linux.sh`)** :
   - Installe atomiquement (`cp` + `mv -f`) le binaire dans `~/.local/bin/linguae-magister`, les icônes dans `~/.local/share/icons/hicolor/` et le lanceur `.desktop` dans `~/.local/share/applications/`.
   - Supporte `--update`, `--uninstall` (conserve `~/.local/share/linguae-magister`) et `--purge`.
3. **GitHub Actions (`.github/workflows/release.yml`)** :
   - Déclenché sur tout tag `v*.*.*` (ou manuellement via `workflow_dispatch`).
   - Exécute `cargo clippy -- -D warnings` + `cargo test --workspace`, construit les artefacts Windows et Linux, fusionne `SHA256SUMS.txt` et publie automatiquement la *GitHub Release*.

---

## 6. Format des Données JSON

Exemple de fichier texte JSON compatible avec *Importare Textum* (le champ `folder` est optionnel ; ses alias `folderName` et `dossier` sont également acceptés) :

```json
{
  "id": "870d7ffe-84fa-4129-bcb8-66bf8d5e61a6",
  "title": "Ἡ κόρη καὶ ἡ κίσσα",
  "author": "Gemini Rhetor",
  "sourceLanguage": "grc",
  "targetLanguage": "lat",
  "hasInterlinear": true,
  "folder": "Fabulae Graecae",
  "wordCount": 2,
  "content": [
    {
      "type": "paragraph",
      "tokens": [
        { "w": "Ἦν", "t": "erat" },
        { "w": "κόρη.", "t": "puella." }
      ]
    }
  ]
}
```

Lors de l'importation d'un JSON contenant `"folder"` (ou via le scan automatique de `data/texts`), `StorageBackend::import_text_document` :
- **réutilise** automatiquement le dossier existant si un dossier du même nom existe déjà (comparaison insensible à la casse Unicode après suppression des espaces superflus),
- **crée** automatiquement un nouveau dossier portant ce nom sinon.

---

## 7. Commandes de Développement & Suite de Tests

```powershell
# Vérification statique stricte (aucun avertissement toléré)
cargo clippy --workspace --all-targets -- -D warnings

# Exécution des 20 tests unitaires et d'intégration :
# - 3 tests UI & ressources embarquées (magister-app)
# - 5 tests client Gemini & OCR multimodal (gemini_client)
# - 7 tests corpus, DualStorage, Leitner & Fasti Romani (integration_corpus)
# - 5 tests chemins OS, migrations/backups SQLite & SHA-256 updater (packaging_and_updates)
cargo test --workspace

# Compilation de distribution optimisée
cargo build --workspace --release
```
