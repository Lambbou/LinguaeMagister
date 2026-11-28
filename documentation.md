# Documentation Technique — Linguae Magister (`v0.2.0` Rust Native)

## Table des Matières

1. [Présentation Générale](#1-présentation-générale)
2. [Architecture du Workspace Cargo](#2-architecture-du-workspace-cargo)
3. [Noyau Métier (`magister-core`)](#3-noyau-métier-magister-core)
   - [Modèles & Rétrocompatibilité JSON](#31-modèles--rétrocompatibilité-json)
   - [Persistance Hybride (`DualStorage`)](#32-persistance-hybride-dualstorage)
   - [Système Leitner & Banque de 900 Exercices](#33-système-leitner--banque-de-900-exercices)
   - [Intégration IA Google Gemini](#34-intégration-ia-google-gemini)
4. [Application Desktop GPU (`magister-app`)](#4-application-desktop-gpu-magister-app)
   - [Typographie Humaniste & Grec Polytonique](#41-typographie-humaniste--grec-polytonique)
   - [Algorithme d'Interlignage Zéro Layout-Shift](#42-algorithme-dinterlignage-zéro-layout-shift)
   - [Architecture Réactive Elm (`State` / `Message` / `Task`)](#43-architecture-réactive-elm-state--message--task)
5. [Format des Données](#5-format-des-données)
6. [Commandes de Développement & Tests](#6-commandes-de-développement--tests)

---

## 1. Présentation Générale

**Linguae Magister** est une plateforme d'étude des langues anciennes et modernes fonctionnant sous la forme d'un **exécutable de bureau natif autonome** écrit intégralement en Rust. Initialement prototypée sous Next.js (`v0.1.0`), l'application a été entièrement réécrite en `v0.2.0` afin d'éliminer toute dépendance à Node.js, au navigateur ou à des modules natifs externes, tout en offrant un rendu GPU fluide et un fonctionnement hors-ligne complet.

---

## 2. Architecture du Workspace Cargo

```text
LinguaeMagister/
├── Cargo.toml                        # Définition du workspace Cargo (v0.2.0)
├── PLAN_REFACTO_RUST.md              # Journal d'architecture du refactoring Rust
├── De_Oratore_1.json                 # Texte de référence utilisé pour le seeding initial
├── database.db                       # Base SQLite locale (créée/migrée automatiquement)
├── assets/
│   └── fonts/                        # Polices OFL embarquées (Cardo Regular/Bold/Italic, Outfit)
├── crates/
│   ├── magister-core/                # Bibliothèque métier pure (100 % indépendante de l'UI)
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs              # MagisterError unifié (thiserror)
│   │       ├── models.rs             # TextDocument, Paragraph, Token, WeeklyPlannerState, GrammarExercise
│   │       ├── languages.rs          # Catalogue des 7 langues (lat, grc, deu, ita, ell, fra, eng)
│   │       ├── text_ops.rs           # Segmentation texte brut -> tokens, ponctuation, fusion
│   │       ├── leitner.rs            # Répétition espacée à 5 boîtes & tirage pondéré sans remise
│   │       ├── exercises.rs          # Chargement statique et validation des 900 exercices JSON
│   │       ├── paths.rs              # Résolution OS (%APPDATA%, XDG Linux, Portable, DevWorkspace)
│   │       ├── roman_calendar.rs     # Moteur historique & philologique des Fasti Romani (4 époques, AUC)
│   │       ├── updater.rs            # Mises à jour GitHub Releases + SHA-256 FIPS 180-4 + installateur
│   │       ├── gemini.rs             # Client asynchrone Gemini (génération, gloses par lots & Vision OCR)
│   │       └── storage/
│   │           ├── mod.rs            # Trait StorageBackend & orchestrateur DualStorage
│   │           ├── sqlite.rs         # Backend principal rusqlite (feature bundled)
│   │           └── json_fs.rs        # Backend de secours sur fichiers JSON
│   └── magister-app/                 # Exécutable Desktop GPU (Iced 0.13)
│       └── src/
│           ├── main.rs               # Point d'entrée, état global MagisterApp, tâches Tokio
│           ├── state.rs              # ActiveTab, RomanCalendarState, QuizSession, ActiveModal
│           ├── theme.rs              # Palettes Parchemin (Lux) & Cuivre (Nox), styles de widgets
│           └── views/
│               ├── header.rs         # Barre de navigation globale en latin
│               ├── home.rs           # Portail Atrium
│               ├── reader.rs         # Lectio Litterarum & flux interlinéaire
│               ├── calendar.rs       # Fasti Romani (phrase latine, slider historique, grille cliquable)
│               ├── modals.rs         # Modales superposées (dont import OCR multi-photos Ex Imaginibus)
│               ├── planner.rs        # Ordo Hebdomadalis sur 7 jours
│               └── quiz.rs           # Arène QCM partagée (Déclinaisons & Conjugaisons)
└── data/
    ├── texts/                        # Corpus JSON synchronisé au démarrage
    └── exercises/                    # 900 exercices grammaticaux au format JSON pur
```

---

## 3. Noyau Métier (`magister-core`)

### 3.1 Modèles & Rétrocompatibilité JSON
Le désérialiseur personnalisé de `TextDocument` accepte indifféremment un champ `content` encodé sous forme de tableau JSON (`[{"type": "paragraph", ...}]`, format des fichiers `.json`) ou sous forme de chaîne JSON sérialisée (format de la colonne `TEXT` dans `database.db`). La méthode `TextDocument::normalize` garantit l'unicité de l'`id` (UUID v4), recalcule `word_count` et détecte automatiquement la présence de gloses (`has_interlinear`).

### 3.2 Persistance Hybride (`DualStorage`)
`DualStorage` implémente le trait `StorageBackend` (`Send + Sync`) :
1. **Mode principal (`SqliteStorage`)** : Utilise `rusqlite` compilé avec la fonctionnalité `bundled` (amalgamation C SQLite intégrée au binaire). Gère trois tables :
   - `texts (id, title, author, sourceLanguage, targetLanguage, hasInterlinear, wordCount, content)`
   - `planner (key, data)`
   - `leitner_progress (exercise_id, box)`
2. **Mode secours (`JsonFileStorage`)** : Si le fichier SQLite ne peut pas être ouvert ou écrit, toutes les opérations basculent automatiquement sur `data/texts/*.json`, `data/planner.json` et `data/leitner.json`.
3. **Amorçage (`bootstrap`)** : Au lancement, si la base est vide, `De_Oratore_1.json` est importé automatiquement, puis un scan récursif de `data/` importe tout nouveau fichier texte `.json` ajouté par l'utilisateur (tout en ignorant `data/exercises/`).

### 3.3 Système Leitner & Banque de 900 Exercices
Les 9 fichiers JSON de `data/exercises/` (400 déclinaisons et 500 conjugaisons) sont intégrés à la compilation via `include_str!`.
Lors d'une session de 10 questions :
- Chaque exercice possède une boîte de `1` à `5` (par défaut `1`).
- Poids de tirage probabiliste : `poids = 6 - boîte` (`Boîte 1` = poids 5, `Boîte 5` = poids 1).
- Une bonne réponse promeut l'exercice (`min(boîte + 1, 5)`) ; une erreur le ramène immédiatement en `Boîte 1`.

### 3.4 Intégration IA Google Gemini
`GeminiClient` appelle le modèle `gemini-2.5-flash` avec `responseMimeType: "application/json"` et un `responseSchema` strict :
- **Sécurité** : La clé API est transmise via l'en-tête HTTP `x-goog-api-key` marqué `sensitive` dans `reqwest` (elle n'apparaît jamais dans les URLs ni dans les traces `Debug`).
- **Découpage par lots & alignement résilient** : Lors de l'ajout de gloses sur un texte long (`generate_glosses_for_document`), les paragraphes sont regroupés par lots d'environ 180 tokens, et `align_glosses_to_tokens` utilise une fenêtre de resynchronisation de 4 tokens afin d'éviter tout décalage si un signe de ponctuation isolé est omis par le LLM.

---

## 4. Application Desktop GPU (`magister-app`)

### 4.1 Typographie Humaniste & Grec Polytonique
Les polices **Cardo** (`Regular`, `Bold`, `Italic`) et **Outfit** sont chargées directement en mémoire via `include_bytes!`. Tous les composants `text` activent `text::Shaping::Advanced`, sollicitant `cosmic-text` et `rustybuzz` pour positionner avec exactitude les combinaisons d'esprits, d'accents circonflexes et d'iotas souscrits du grec ancien.

### 4.2 Algorithme d'Interlignage Zéro Layout-Shift
Chaque paragraphe est rendu par un conteneur `row(cells).spacing(10).wrap()`, où chaque `Token` constitue une colonne `[mot_original, glose]`. Lorsque l'utilisateur masque les traductions interlinéaires (`show_interlinear = false`), le widget `text` de la glose conserve exactement sa chaîne, sa police et ses dimensions mais reçoit la couleur `Color::TRANSPARENT`. Ainsi, les coordonnées `(x, y)` de chaque mot de la page demeurent rigoureusement identiques au pixel près.

### 4.3 Architecture Réactive Elm (`State` / `Message` / `Task`)
Les opérations longues (sélection de fichier natif `rfd::AsyncFileDialog`, génération Gemini, continuation et gloses) sont exécutées sur le runtime asynchrone `tokio` via `iced::Task::perform`, gardant l'interface graphique fluide à 60 FPS.

---

## 5. Format des Données

Exemple de fichier texte JSON compatible avec *Importare Textum* et le dossier `data/texts/` :

```json
{
  "id": "870d7ffe-84fa-4129-bcb8-66bf8d5e61a6",
  "title": "Ἡ κόρη καὶ ἡ κίσσα",
  "author": "Gemini Rhetor",
  "sourceLanguage": "grc",
  "targetLanguage": "lat",
  "hasInterlinear": true,
  "wordCount": 10,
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

---

## 6. Commandes de Développement & Tests

```powershell
# Vérification statique stricte (aucun avertissement toléré)
cargo clippy --workspace --all-targets -- -D warnings

# Exécution des tests unitaires et d'intégration (magister-core + magister-app)
cargo test --workspace

# Compilation de distribution optimisée
cargo build --workspace --release
```
