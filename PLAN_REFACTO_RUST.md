# Plan de Refactoring Complet en Rust — Linguae Magister (`v0.2.0`)

## Décisions Architecturales Validées

- **Abandon complet du mode Web navigateur** : Linguae Magister devient une application de bureau native autonome en Rust (SQLite embarqué, polices locales, zéro serveur Node/HTTP).
- **Framework UI principal : `Iced` (rendu natif 100 % GPU sans WebView)**, avec **architecture réversible vers `Dioxus Desktop`** : toute la logique, l'état métier, la persistance et l'IA sont isolés dans `crates/magister-core`. La Phase 3 commencera par un jalon court de validation typographique (*Cardo*, grec polytonique, flux interlinéaire) sous `Iced` ; si la mise en page s'avère bloquante ou trop coûteuse, seul `crates/magister-app` basculera sur `Dioxus Desktop` sans réécrire une ligne du noyau.
- **Corpus de référence conservé** : `database.db`, `De_Oratore_1.json` et les 3 textes de `data/texts/` (*Cicéron*, *Ennius*, et *Ἡ κόρη καὶ ἡ κίσσα* en grec polytonique) servent de socle de test réel.

---

## 1. Audit de l'Existant (`v0.1.0`) & Périmètre Fonctionnel

L'application `v0.1.0` regroupe **5 modules fonctionnels** à porter intégralement :

| Module (Onglet UI) | Périmètre fonctionnel à porter en Rust |
| :--- | :--- |
| **1. Atrium** (`home`) | Portail d'accueil, cartes d'accès rapide aux outils, synthèse dynamique de la progression hebdomadaire. |
| **2. Lectio Litterarum** (`reader`) | `Index Textuum` latéral, lecture interlinéaire mot-à-mot, import brut/JSON, édition (`Emendare`), suppression (`Delere`), fusion ordonnée (`Fondere Textus`), génération IA (`Generare Novum`), suite de texte IA (`Generare sequentia`), ajout de gloses (`Addere Interlinearia`). |
| **3. Ordo Hebdomadalis** (`planner`) | Planificateur sur 7 jours (Latin & Grec ancien quotidiens + Allemand, Italien, Grec moderne, Révisions), bascule *Fait / À faire* et restauration du plan par défaut. |
| **4. Ludus Declinationum** (`declensions`) | Sessions QCM de 10 questions pondérées par répétition espacée (Leitner 5 boîtes) sur **400 exercices** (`lat`, `grc`, `deu`, `ell`), indices grammaticaux et explications. |
| **5. Ludus Conjugationum** (`conjugations`) | Sessions QCM Leitner de 10 questions sur **500 exercices** (`lat`, `grc`, `deu`, `ita`, `ell`). |

### Améliorations techniques clés du passage en Rust
1. **SQLite statique embarqué (`rusqlite` + `bundled`)** : Plus aucune dépendance à un binaire Node externe (`better-sqlite3`), tout en conservant le double mode **SQLite + Fallback fichiers JSON** et la compatibilité directe avec `database.db`.
2. **Persistance unifiée du système Leitner** : La progression des 900 exercices (auparavant cantonnée au `localStorage` navigateur) est persistée dans SQLite (`table leitner_progress`) et `data/leitner.json`.
3. **Zéro *layout shift* strict** : La hauteur des cellules `[mot original + glose]` reste verrouillée que les gloses soient affichées ou masquées, évitant tout saut visuel des lignes.
4. **Polices humanistes hors-ligne** : Embarquement direct des polices *Cardo* et *Outfit* dans les ressources de l'application.

---

## 2. Stratégie UI Desktop & Clause de Réversibilité (`Iced` -> `Dioxus`)

1. **Isolation stricte du cœur (`crates/magister-core`)** : Aucune dépendance graphique dans `magister-core`. Il expose une API Rust pure et typée (modèles, `DualStorage`, `LeitnerEngine`, `GeminiClient`).
2. **Cible principale : `Iced` (`crates/magister-app`)** :
   - Architecture Elm idiomatique (`AppState`, `Message`, `update`, `view`), rendu GPU `wgpu` et moteur texte `cosmic-text` / `harfbuzz`.
   - Composant dédié `interlinear_flow` assemblant chaque token en colonne `[mot_original, glose_hauteur_fixe]` à l'intérieur d'une rangée à retour automatique (`row(...).wrap()`).
3. **Jalon Go / No-Go en début de Phase 3** :
   - Validation immédiate sur les 3 textes du corpus (notamment les diacritiques combinés de *Ἡ κόρη καὶ ἡ κίσσα* avec la police *Cardo* et la fluidité du *wrapping* interlinéaire sur *De Oratore*).
   - Si le moteur texte ou le *wrapping* de widgets dans `Iced` présente des défauts visuels ou une complexité disproportionnée, bascule propre de `crates/magister-app` sur **`Dioxus Desktop`** sans aucun impact sur les Phases 1 et 2.

---

## 3. Architecture Cible du Workspace Cargo

```text
LinguaeMagister/
├── Cargo.toml                        # Workspace Cargo (v0.2.0)
├── PLAN_REFACTO_RUST.md              # Ce document d'architecture versionné
├── assets/
│   └── fonts/                        # Cardo & Outfit embarquées (Phase 3)
├── crates/
│   ├── magister-core/                # Bibliothèque métier pure (sans dépendance UI)
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs              # MagisterError (thiserror)
│   │       ├── models.rs             # TextDocument, Paragraph, Token, Exercise, DayPlan...
│   │       ├── languages.rs          # Registre des 7 langues + résolution d'alias
│   │       ├── text_ops.rs           # Segmentation texte brut -> tokens, comptage, fusion
│   │       ├── leitner.rs            # Sélection pondérée de 10 questions & stats des 5 boîtes
│   │       ├── exercises.rs          # Chargement et validation des 900 exercices JSON
│   │       ├── gemini.rs             # Client Gemini async (Phase 2)
│   │       └── storage/
│   │           ├── mod.rs            # Trait StorageBackend + DualStorage
│   │           ├── sqlite.rs         # rusqlite (compatible avec database.db existant)
│   │           └── json_fs.rs        # Persistance data/texts/*.json, planner.json, leitner.json
│   └── magister-app/                 # Binaire exécutable Desktop (Phase 3 & 4)
└── data/
    ├── texts/                        # Corpus de référence (Cicéron, Ennius, Grec polytonique)
    └── exercises/                    # 900 exercices extraits en JSON pur
```

---

## 4. Feuille de Route par Phases

### Phase 0 — Sauvegarde Git & Préparation du Dépôt *(Terminée)*
- [x] Tag annoté `v0.1.0` créé sur `main` (`928dde7`).
- [x] Branche `refactor/rust` initialisée, `.gitignore` nettoyé.
- [x] Extraction des **900 exercices** vers `data/exercises/{declensions,conjugations}/*.json`.
- [x] Initialisation du workspace `Cargo.toml` et versionnement du plan dans `PLAN_REFACTO_RUST.md`.

### Phase 1 — Noyau Métier & Persistance Hybride (`magister-core`) *(Terminée)*
- [x] Modèles `serde` rétrocompatibles (`TextDocument`, `TextSummary`, `Paragraph`, `Token`, `WeeklyPlannerState`, `GrammarExercise`).
- [x] Registre des 7 langues (`lat`, `grc`, `deu`, `ita`, `ell`, `fra`, `eng`) et résolution des alias du corpus.
- [x] Opérations textuelles : segmentation de texte brut, détection de ponctuation, comptage, fusion ordonnée.
- [x] Moteur SRS Leitner (boîtes 1..5, pondération probabiliste, sessions de 10 questions) & chargeur validé des 900 exercices.
- [x] Persistance `DualStorage` (`SqliteStorage` via `rusqlite` bundled + `JsonFileStorage` fallback), *seeding* initial (`De_Oratore_1.json`) et scan récursif de `data/` au démarrage.
- [x] Tests unitaires et tests d'intégration complets sur le corpus réel (`cargo test` & `cargo clippy -- -D warnings` au vert).

### Phase 2 — Intégration IA Gemini (`magister-core::gemini`) *(Terminée)*
- [x] Résolution multi-sources de `GEMINI_API_KEY` (env et `.env.local` clé brute ou `KEY=VAL`, masquée dans `Debug` et transmise par en-tête sensible `x-goog-api-key`).
- [x] Client asynchrone `reqwest` vers `gemini-2.5-flash` avec `responseSchema` (création, continuation *Generare sequentia*, et ajout de gloses par lots avec resynchronisation résiliente).

### Phase 3 — Socle Desktop `Iced`, Spike Typographique & Lecteur Interlinéaire (`magister-app`) *(Terminée)*
- [x] Jalon 3.0 validé sous `Iced 0.13` : polices *Cardo* (Regular/Bold/Italic) et *Outfit* embarquées hors-ligne (`assets/fonts/`), façonnage OpenType avancé (`Shaping::Advanced` via `cosmic-text`/`rustybuzz`) pour le grec polytonique, et flux `WrappingRow` zéro *layout shift* (cellules à géométrie verrouillée via `Color::TRANSPARENT`).
- [x] Thème humaniste parchemin (`#FCFAF2`) / encre (`#2B251F`) / sanguine (`#AE4330`) + bascule instantanée mode sombre cuivre (`Lux / Nox`).
- [x] Navigation globale en latin, `Index Textuum` latéral, lecteur complet (+ zoom typographique `A-`/`A+`, *Generare sequentia*, *Addere Interlinearia*) et les 5 modales (*Importare*, *Generare*, *Emendare*, *Fondere*, *Delere*).

### Phase 4 — Portail, Planificateur & Jeux Leitner (`magister-app`) *(Terminée)*
- [x] Vue *Atrium* (portail d'accueil avec compteurs dynamiques de textes, progression hebdomadaire et maîtrise Leitner `Arca V`) et vue *Ordo Hebdomadalis* (grille des 7 jours, bascule *Fait / À faire* et notes personnalisables persistées dans `DualStorage`).
- [x] Arènes QCM *Ludus Declinationum* (400 questions : `lat`, `grc`, `deu`, `ell`) et *Ludus Conjugationum* (500 questions : `lat`, `grc`, `deu`, `ita`, `ell`) avec indices grammaticaux commutables, explications détaillées, écran *Finis Sessionis!* et persistance automatique des 5 boîtes Leitner.

### Phase 5 — Nettoyage Legacy, Documentation & Release `v0.2.0` *(Terminée)*
- [x] Suppression des anciens fichiers Next.js/TypeScript (`src/`, `package.json`, `next.config.mjs`, `tsconfig.json`, `next-env.d.ts`, `scratch/`).
- [x] Configuration Windows sans console parasite (`windows_subsystem = "windows"` en mode `--release`), mise à jour complète de `README.md` et `documentation.md`.
- [x] Build optimisé `cargo build --release`, vérifications `cargo clippy -- -D warnings` / `cargo test --workspace` et création du tag Git `v0.2.0`.

### Phase 6 — Identité Visuelle *Sigillum Aldinum* & Immersion 100 % Latine *(Terminée)*
- [x] Création et archivage des 4 propositions de logos dans `assets/logos/` (*Sigillum Aldinum*, *Volumen Bilingue*, *Columna & Calamus*, *Noctua Minervae*).
- [x] Déclinaison vectorielle simplifiée `sigillum_mini.svg` (rendu net à toute résolution dans la barre supérieure via `iced::widget::svg`) et icône Windows multi-tailles `assets/icon.ico` (`embed-resource`).
- [x] Harmonisation intégrale de l'interface hors contenu pédagogique en latin classique (suppression des mentions françaises résiduelles, glyphes Unicode façonnés via `Shaping::Advanced`).

### Phase 7 — *Fasti Romani* & Extraction OCR Multi-Photos *Ex Imaginibus* *(Terminée)*
- [x] Activité interactive **`Fasti Romani`** (`roman_calendar.rs` & `views/calendar.rs`) accessible depuis l'*Atrium* et le bandeau supérieur : grande phrase latine centrée, curseur d'évolution historique à 4 époques (Romulus 10 mois → Numa 12 mois → Jules César → Auguste), dates **AUC** + équivalent grégorien (`a.Chr.n.` / `p.Chr.n.`), grille cliquable et explication philologique (*Kalendae*, *Nonae*, *Idus*, *pridie*, *ante diem*, *bis sextum*).
- [x] Importation multimodale **`Ex Imaginibus`** dans *Lectio Litterarum* : sélection ordonnée d'une ou plusieurs photographies de pages (y compris d'ouvrages anciens), choix des langues source/gloses, instructions personnalisées au LLM, transcription paléographique Gemini et génération automatique de l'interligne en un document unique.

### Phase 8 — Isolation des Données OS, Migrations SQLite, Mises à jour SHA-256 & Packaging *(Terminée)*
- [x] Séparation automatique des chemins (`paths.rs`) : `%APPDATA%\LinguaeMagister` (Windows) et `~/.local/share/linguae-magister` (Linux XDG) en mode installé, avec maintien automatique des modes *DevWorkspace* et *Portable* (`.portable`).
- [x] Migrations SQLite versionnées (`PRAGMA user_version = 2`), sauvegarde automatique pré-migration dans `backups/`, garde-fou anti-rétrogradation et corpus officiel embarqué idempotent (`seeded_items`).
- [x] Système de mise à jour assistée via GitHub Releases (`updater.rs` + modale `Renovatio Programmatis`) avec vérification d'intégrité **SHA-256 (FIPS 180-4)**.
- [x] Scripts de packaging Windows (`installer/windows/linguae-magister.iss` + `build-installer.ps1`), Linux (`installer/linux/install.sh` + `package-linux.sh`) et workflow CI/CD automatisé (`.github/workflows/release.yml`).
