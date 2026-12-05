# Rapport d'état — Linguae Magister (5 décembre 2026)

## 1. Vue d'ensemble

**Linguae Magister** est une application de bureau **100 % Rust** pour l'apprentissage immersif des langues : latin, grec ancien (anciens) et allemand, italien, grec moderne (modernes). Elle a été entièrement rédigée en latin humaniste et repose sur deux crates dans un workspace Cargo (`edition 2021`) :

- **`magister-core`** — bibliothèque métier pure, sans aucune dépendance UI ;
- **`magister-app`** — exécutable desktop GPU sous **Iced 0.13** (wgpu, cosmic-text, rustybuzz).

L'état du dépôt est **propre** : aucune modification non commitée, la branche `refactor/rust` a été mergée dans `main` (commit `5dc3d20`).

## 2. La grande transition : Next.js → Rust (novembre 2026)

Le projet a connu une **transformation architecturale fondamentale** en deux phases :

| Phase | Période | Contenu |
|---|---|---|
| **Genèse web** | 26 mai → 8 août 2026 | App Next.js 14 (routes API, SQLite via better-sqlite3, styles, données de conjugaison/déclinaison, système Leitner) |
| **Refactoring Rust** | 28 novembre 2026 | Migration complète : Phase 1 (engine), Phase 2 (client Gemini async), Phase 3 (desktop Iced), Phase 4 (portail Atrium, planner, quiz), branding *Sigillum Aldinum*, **suppression du code Next.js legacy** |
| **Finalisation** | 30 novembre 2026 | Import/export batch `.zip`, migration versionnée SQLite, updater SHA-256, packaging Windows/Linux, *Fasti Romani*, OCR multi-photos Gemini, corrections logo, CI/CD, tests cargo |

**Tags publiés :** `v0.2.0`, `v0.2.1`, `v0.2.2` — tous datés du 30 novembre 2026.

Le passage web → desktop natif a été motivé par : suppression de toute dépendance Node/serveur, SQLite embarqué statique (`rusqlite` bundled), persistance du Leitner en base (auparavant cantonnée au `localStorage`), polices hors-ligne embarquées (*Cardo* et *Outfit*), et une clause de réversibilité Iced → Dioxus Desktop documentée dans `PLAN_REFACTO_RUST.md` (le jalon Go/No-Go typographique a été validé : Iced est conservé).

## 3. Architecture actuelle

```
LinguaeMagister/
├── crates/magister-core/src/     # Moteur métier pur
│   ├── models.rs, error.rs, paths.rs
│   ├── storage/ (mod.rs, sqlite.rs, json_fs.rs)   # DualStorage + fallback JSON
│   ├── leitner.rs                # SRS à 5 boîtes, sélection pondérée
│   ├── exercises.rs              # 900 exercices embarqués (5 langues)
│   ├── gemini.rs                 # Client Gemini multimodal (async, tokio)
│   ├── roman_calendar.rs         # Moteur Fasti Romani (AUC)
│   ├── text_ops.rs, languages.rs # Segmentation, fusion, registre des langues
│   ├── archive.rs                # Import/export .zip
│   ├── updater.rs                # Mise à jour vérifiée SHA-256
│   └── tests/                    # 4 fichiers de tests d'intégration
├── crates/magister-app/src/      # GUI Iced 0.13
│   ├── main.rs, state.rs, theme.rs (Lux/Nox)
│   └── views/ (home, reader, planner, quiz, calendar, header, modals)
├── data/exercises/               # deu, ell, grc, ita, lat
├── data/texts/                  # Textes JSON interlinéaires (Cicéron, Ennius, grec)
├── assets/                      # Cardo, Outfit, logos, Sigillum Aldinum
├── installer/                   # Inno Setup (Windows) + package-linux.sh
└── .github/workflows/release.yml # CI/CD sur tag v*.*.*
```

## 4. Fonctionnalités — état d'implémentation

| Fonctionnalité | État |
|---|---|
| **Atrium** (portail d'accueil) | ✅ Complet — textes, date romaine AUC, progression hebdo, Arca V |
| **Lectio Litterarum** (lecteur interlinéaire) | ✅ Complet — zéro layout shift, masquage des gloses, import brut/JSON/ZIP, fusion (`Fondere Textus`), édition, suppression |
| **IA Gemini** | ✅ Complet — génération de textes, suites stylistiques, gloses par lots résilients (`gemini-2.5-flash`), clé via UI / `.env.local` / variable d'environnement |
| **OCR `Ex Imaginibus`** | ✅ Complet — extraction multimodale depuis photographies d'ouvrages anciens (ligatures, césures) |
| **Fasti Romani** (calendrier romain) | ✅ Complet — curseur d'évolution Romulus (10 mois) → Numa → Jules César → Auguste, nundinales, fêtes, décompte inclusif |
| **Ordo Hebdomadalis** (planificateur 7 jours) | ✅ Complet — sauvegarde instantanée |
| **Ludus Declinationum / Conjugationum** (Leitner) | ✅ Complet — 900 exercices QCM (400 déclinaisons sur 4 langues, 500 conjugaisons sur 5 langues) |
| **Import/export batch `.zip`** | ✅ Complet — avec aperçu et gestion des conflits d'ID |
| **Migrations SQLite versionnées** | ✅ Complet — sauvegardes automatiques, données utilisateur préservées entre versions |
| **Updater `Renovatio Programmatis`** | ✅ Complet — empreinte SHA-256 |
| **Packaging Windows/Linux** | ✅ Complet — Inno Setup + tar.gz XDG, CI/CD GitHub Actions déclenchée par tag |
| **Tests** | ✅ 20 tests unitaires et d'intégration (`cargo test --workspace`) |
| **Mode hors-ligne** | ✅ Tout fonctionne sans clé API Gemini |

## 5. Changements récents (résumé)

Depuis la dernière session de travail que tu connais (version web Next.js) :

1. **Réécriture intégrale en Rust** — plus aucun code Next.js/TypeScript dans le dépôt.
2. **Nouveau branding** : sceau vectoriel *Sigillum Aldinum*, thème double *Lux/Nox* (parchemin clair / cuivre sombre).
3. **Nouvelles fonctionnalités apparues en novembre** : Fasti Romani interactif, OCR par photos, import/export `.zip`, updater auto-vérifié, CI/CD de releases.
4. **Persistance migrée** : le Leitner et les textes vivent désormais dans `%APPDATA%\LinguaeMagister\database.db` (Windows) ou `~/.local/share/linguae-magister/database.db` (Linux), avec fallback JSON.
5. **Versionnage** : trois tags publiés (`v0.2.0` → `v0.2.2`), la version de workspace déclarée dans `Cargo.toml` est `0.2.0`.

## 6. Points d'attention

- `ell` = **grec moderne** (et non grec ancien — le grec ancien est `grc`) ; le registre couvre 7 langues au total avec alias de résolution.
- La branche distante `refactor/rust` est déjà mergée ; elle pourrait être supprimée du remote.
- Documentation disponible : `README.md` (guide utilisateur/développeur), `documentation.md` (référence technique), `PLAN_REFACTO_RUST.md` (feuille de route d'architecture), `rapport_conception.md` (genèse humaniste).