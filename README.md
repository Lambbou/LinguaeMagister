<p align="center">
  <img src="assets/logos/sigillum_aldinum.png" width="128" alt="Sigillum Aldinum — Logo Linguae Magister" />
</p>

# Linguae Magister

*Platforma discendi linguarum antiquarum recentiorumque cum glosis interlinearibus.*

![Aperçu historique de l'interface humaniste](LinguaeMagisterUI.png "Linguae Magister")

**Linguae Magister** est une application de bureau native écrite **100 % en Rust** (rendu GPU via `Iced 0.13`, base SQLite statique embarquée via `rusqlite`) dédiée à l'apprentissage immersif des langues classiques (**latin**, **grec ancien**) et modernes (**allemand**, **italien**, **grec moderne**).

Entièrement rédigée en **latin humaniste** pour favoriser l'immersion, l'application réunit :
* **La lecture interlinéaire à stabilité géométrique absolue** (zéro *layout shift* lors de l'affichage ou du masquage des gloses),
* **L'intelligence artificielle Google Gemini** : génération de textes originaux, suite stylistique, gloses par lots résilients et **extraction OCR multimodale à partir de photographies d'ouvrages anciens**,
* **Les `Fasti Romani`** : calendrier romain interactif cliquable retraçant l'évolution historique de Romulus (10 mois) à Jules César et Auguste (années **AUC** et équivalent grégorien),
* **L'`Ordo Hebdomadalis`** (planificateur d'étude sur 7 jours) et **900 exercices grammaticaux** pilotés par répétition espacée (**système Leitner** à 5 boîtes),
* **Un système de mise à jour assistée (`Renovatio Programmatis`)** vérifié par empreinte **SHA-256** qui préserve intégralement la base de données de l'utilisateur.

---

## 📥 Institutio Usitata (Installation Utilisateur)

### Sous Windows (x86_64)
Téléchargez et exécutez **`LinguaeMagister-Setup-vX.Y.Z-x86_64.exe`** depuis l'onglet [GitHub Releases](https://github.com/Lambbou/LinguaeMagister/releases) :
* Aucune élévation Administrateur n'est requise (installation dans `%LOCALAPPDATA%\Programs\LinguaeMagister\`).
* Vos textes, gloses et progrès Leitner sont conservés séparément dans **`%APPDATA%\LinguaeMagister\database.db`** et ne sont jamais écrasés lors d'une mise à jour.

### Sous Linux (x86_64 — conforme XDG)
Téléchargez et extrayez l'archive `linguae-magister-vX.Y.Z-linux-x86_64.tar.gz`, puis lancez :
```sh
sh ./install.sh              # Installe dans ~/.local/bin + icônes et lanceur .desktop
sh ./install.sh --update     # Met à jour le binaire sans toucher à ~/.local/share/linguae-magister/database.db
sh ./install.sh --uninstall  # Retire l'application en conservant vos données personnelles
sh ./install.sh --purge      # Désinstalle l'application ET supprime les données personnelles
```

---

## 🔑 Configuratio Clavis Gemini (Clé API IA — Optionnelle)

Sans clé API, la lecture du corpus, l'importation texte/JSON, la fusion, le calendrier romain, le planificateur et les 900 exercices Leitner fonctionnent **100 % hors-ligne**.

Pour activer la génération IA, l'ajout automatique de gloses et l'extraction OCR par photos ([Google AI Studio](https://aistudio.google.com)), trois méthodes sont prises en charge :
1. **Directement dans l'interface** : saisissez votre clé dans la fenêtre `Generare Novum` ou `Ex Imaginibus` (en mode installé, elle est automatiquement enregistrée dans votre dossier de configuration utilisateur).
2. **Fichier `.env.local`** :
   * En mode installé Windows : `%APPDATA%\LinguaeMagister\.env.local`
   * En mode installé Linux : `~/.config/linguae-magister/.env.local`
   * En mode développement / portable : `.env.local` à la racine du projet
   ```env
   GEMINI_API_KEY=AIzaSy...
   ```
3. **Variable d'environnement système** : `GEMINI_API_KEY`.

---

## 📖 Usus (Les 6 Espaces de Travail)

La barre supérieure affiche le sceau vectoriel ***Sigillum Aldinum***, les 6 activités en latin, le badge de version / mise à jour (**`vX.Y.Z`** ou **`↑ Nova Versio`**) et le commutateur de thème clair parchemin / sombre cuivre (**`Lux` / `Nox`**).

1. **`Atrium` (Portail d'accueil)** : Vue synthétique affichant le nombre de textes conservés, la date romaine du jour (`a.U.c.`), le taux d'accomplissement hebdomadaire et les exercices maîtrisés (`Arca V`).
2. **`Lectio Litterarum` (Lecteur interlinéaire & Bibliothèque)** :
   * **`Index Textuum` (Bandeau gauche)** : Liste des œuvres, langue source, compteur de mots, badge `INTERLINEARIA`, modification (`✎`), suppression (`×`), ainsi que l'**export (`↑ Exportare (.zip)`)** de tout ou partie de la bibliothèque et l'**import (`↓ Importare (.zip)`)** d'archives `.zip`.
   * **Zone de lecture centrale** : Affiche chaque mot en police **Cardo** au-dessus de sa glose en rouge terre cuite (**Outfit**), avec réglage de corps (`A-` / `A+`).
   * **`Monstrare / Occultare Interlinearia`** : Masque ou révèle instantanément les gloses par transparence chromatique sans déplacer un seul mot d'un pixel.
   * **`+ Importare Textum` & `📷 Ex Imaginibus`** :
     * *Textus Crudus* : collage d'un texte brut segmenté automatiquement.
     * *Fasciculus JSON* : import d'un fichier `.json` structuré.
     * *📦 Archivum ZIP* : import groupé d'une archive `.zip` préalablement exportée, avec aperçu immédiat des textes détectés et choix de remplacement ou conservation des textes déjà présents (même `ID`).
     * *Ex Imaginibus* : sélection d'une ou plusieurs photographies de pages (y compris d'éditions anciennes avec ligatures et césures), choix de la langue source, choix de la langue d'interligne et consignes particulières optionnelles au LLM pour produire un seul texte unifié et glosé en base.
   * **`↑ Exportare Textus (.zip)`** : Sélection en un clic de toute la base (`Eligere Omnes`), du seul texte courant (`Solum Praesentem`) ou d'un sous-ensemble personnalisé de textes pour générer une archive `.zip` contenant les fichiers `.json` complets (texte et gloses interlinéaires).
   * **`✦ Generare Novum` / `Generare sequentia` / `Addere Interlinearia`** : Création d'un texte inédit, prolongation stylistique d'un texte existant, ou génération de gloses par lots résilients via `gemini-2.5-flash`.
   * **`⇄ Fondere Textus`** : Fusion ordonnée de deux ou plusieurs textes en un seul document.
3. **`Ordo Hebdomadalis` (Planificateur sur 7 jours)** : Suivi quotidien (*Dies Lunae* à *Dies Solis*) avec Latin et Grec ancien chaque jour, objectifs éditables et sauvegarde instantanée.
4. **`Fasti Romani` (Calendrier romain interactif)** :
   * **Grande phrase latine centrée** exprimant la date sélectionnée en années **AUC** (*ab Urbe condita*) et équivalent civil (`a.Chr.n.` / `p.Chr.n.`).
   * **Curseur d'évolution historique (`slider`)** : calendrier archaïque à 10 mois de Romulus (304 j.) → calendrier républicain de Numa (12 mois, 355 j.) → réforme solaire de Jules César (*Iulius*, *Sextilis*) → calendrier d'Auguste et actuel (*Augustus*, années bissextiles avec le 24 février *ante diem bis sextum Kalendas Martias*).
   * **Grille cliquable & `Explicatio Diei`** : lettres nundinales (`A`–`H`), fêtes romaines (`★`), accord grammatical des adjectifs de mois et détail du décompte inclusif (*Kalendae*, *Nonae*, *Idus*, *pridie*, *ante diem*).
5. **`Ludus Declinationum` (Jeu Leitner — 400 exercices)** : Sessions QCM de 10 questions pondérées (Latin, Grec ancien, Allemand, Grec moderne) avec indices grammaticaux et explications.
6. **`Ludus Conjugationum` (Jeu Leitner — 500 exercices)** : Sessions QCM Leitner de 10 questions sur 5 langues (Latin, Grec ancien, Allemand, Italien, Grec moderne).

---

## 🛠️ Compilatio & Distributio (Développement & Packaging)

### Prérequis développeur
* **Rust** (`rustup` / `cargo`, édition 2021, 1.85+ recommandé).
* *(Optionnel pour créer l'installateur `.exe` Windows en local)* **Inno Setup 6** (`winget install JRSoftware.InnoSetup`).
* *(Sous Linux pour compiler l'interface graphique)* `pkg-config`, `libxkbcommon-dev`, `libwayland-dev`, `libx11-dev`, `libxcb1-dev`, `libvulkan-dev`.

### Commandes Cargo courantes
```powershell
# Lancer en mode développement (utilise automatiquement ./database.db)
cargo run -p magister-app

# Vérification statique stricte et suite complète de tests (20 tests unitaires & d'intégration)
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Compiler le binaire natif optimisé
cargo build --workspace --release
```

### Générer les installateurs et publier une version
* **Windows** : `pwsh ./installer/windows/build-installer.ps1` → génère `dist/LinguaeMagister-Setup-vX.Y.Z-x86_64.exe`, `dist/LinguaeMagister-vX.Y.Z-windows-x86_64.zip` et `dist/SHA256SUMS.txt`.
* **Linux** : `sh ./installer/linux/package-linux.sh` → génère `dist/linguae-magister-vX.Y.Z-linux-x86_64.tar.gz` (contenant le binaire, `install.sh` et les icônes) et `dist/SHA256SUMS.txt`.
* **Release automatisée CI/CD** (`.github/workflows/release.yml`) : pousser un tag `v*.*.*` (ex. `git tag v0.3.0 && git push origin v0.3.0`) compile les paquets Windows et Linux sur GitHub Actions et publie la *GitHub Release* détectée par l'application.

---

## 🏛️ Architectura (Workspace Cargo)

* **`crates/magister-core`** : Bibliothèque métier pure (zéro dépendance UI) regroupant les modèles `serde`, le registre des 7 langues, le moteur SRS Leitner, les 900 exercices embarqués, le moteur historique `roman_calendar`, la résolution multi-OS `paths`, le client multimodal `GeminiClient`, le gestionnaire de mise à jour `updater` (SHA-256 FIPS 180-4) et `DualStorage` (`rusqlite` `bundled` avec migrations versionnées et sauvegardes automatiques + fallback JSON).
* **`crates/magister-app`** : Exécutable Desktop GPU sous **Iced 0.13** (`wgpu`, `cosmic-text` et `rustybuzz` en mode `Shaping::Advanced`), embarquant les polices libres *Cardo* et *Outfit* ainsi que le sceau vectoriel *Sigillum Aldinum* (`assets/logos/`).
* **Documentation complémentaire** : voir [documentation.md](documentation.md) (référence technique détaillée), [PLAN_REFACTO_RUST.md](PLAN_REFACTO_RUST.md) (feuille de route d'architecture Rust) et [rapport_conception.md](rapport_conception.md) (genèse humaniste et évolutions).
