<p align="center">
  <img src="assets/logos/sigillum_aldinum.png" width="128" alt="Sigillum Aldinum — Logo Linguae Magister" />
</p>

# Linguae Magister (`v0.2.0`)

*Platforma discendi linguarum antiquarum recentiorumque cum glosis interlinearibus.*

![Interface historique de Linguae Magister](LinguaeMagisterUI.png "Linguae Magister")

**Linguae Magister** est une application de bureau native écrite **100 % en Rust** (rendu GPU via `Iced`, base SQLite statique embarquée via `rusqlite`) dédiée à l'apprentissage immersif des langues classiques (latin, grec ancien) et modernes (allemand, italien, grec moderne).

Son cœur repose sur la **lecture interlinéaire à stabilité géométrique absolue** (zéro *layout shift*), complétée par l'intelligence artificielle **Google Gemini** (génération, gloses, et extraction OCR depuis photographies d'ouvrages anciens), un **calendrier romain interactif (`Fasti Romani`)**, un **planificateur hebdomadaire** et **900 exercices grammaticaux** pilotés par répétition espacée (**système Leitner**).

---

## 🚀 Praerequisita & Configura (Prérequis et Configuration)

### 1. Prérequis
* **Rust** (`rustup` / `cargo` édition 2021, version 1.80+ recommandée).
* *(Optionnel)* **Clé API Google Gemini** ([Google AI Studio](https://aistudio.google.com)) pour les fonctions de génération et de traduction interlinéaire automatique. Sans clé API, la lecture, l'importation, la fusion, le planificateur et les 900 exercices Leitner fonctionnent **100 % hors-ligne**.

### 2. Configuration de l'API Gemini
Créez un fichier `.env.local` à la racine du dépôt (ou définissez la variable d'environnement `GEMINI_API_KEY`) :

```env
GEMINI_API_KEY=AIzaSy...
```

*Note : L'application accepte aussi un fichier `.env.local` contenant directement la clé brute, ou la saisie temporaire de la clé dans la fenêtre `Generare Novum`.*

---

## 🛠️ Institutio (Compilation et Lancement)

1. Placez-vous dans le répertoire du projet :
   ```powershell
   cd LinguaeMagister
   ```
2. Lancez l'application en mode développement :
   ```powershell
   cargo run -p magister-app
   ```
3. Pour compiler et lancer l'exécutable natif optimisé (sans fenêtre console sous Windows) :
   ```powershell
   cargo build --release
   .\target\release\linguae-magister.exe
   ```
4. Pour exécuter la suite complète de tests unitaires et d'intégration :
   ```powershell
   cargo test --workspace
   ```

---

## 📦 Distributio & Renovatio (Installateurs & Mises à jour sans perte de données)

### Séparation stricte des données utilisateur
En mode installé, l'exécutable et la base de données sont strictement isolés afin qu'aucune mise à jour ne puisse écraser vos textes, gloses ou progrès Leitner :
* **Windows** : exécutable dans `%LOCALAPPDATA%\Programs\LinguaeMagister\` • données préservées dans **`%APPDATA%\LinguaeMagister\database.db`** (avec sauvegardes automatiques dans `backups/` avant toute migration de schéma).
* **Linux (XDG)** : exécutable dans `~/.local/bin/linguae-magister` • données préservées dans **`~/.local/share/linguae-magister/database.db`** et configuration dans `~/.config/linguae-magister/`.
* **Mode Développement / Portable** : si `Cargo.toml` ou un fichier `.portable` est présent à côté du binaire, le dossier local est utilisé.

### Générer les paquets d'installation
* **Windows (`Inno Setup 6` + archive `.zip` + `SHA256SUMS.txt`)** :
  ```powershell
  pwsh ./installer/windows/build-installer.ps1
  ```
* **Linux (`install.sh` + archive `.tar.gz` + `SHA256SUMS.txt`)** :
  ```sh
  sh ./installer/linux/package-linux.sh
  # Installation ou mise à jour locale sans toucher à database.db :
  sh ./installer/linux/install.sh
  sh ./installer/linux/install.sh --update
  ```
* **GitHub Actions (`.github/workflows/release.yml`)** : pousser un tag `v*.*.*` compile automatiquement les binaires Windows et Linux, fabrique l'installateur `.exe` et l'archive `.tar.gz`, génère `SHA256SUMS.txt` et publie la *GitHub Release* détectée par le bouton **`Renovatio Programmatis`** intégré à l'application.

---

## 📖 Usus (Les 6 Espaces de Travail)

La barre de navigation supérieure est rédigée en **latin** afin de préserver l'immersion humaniste, et propose un commutateur instantané entre le thème parchemin clair (**`Lux`**) et le thème cuivre sombre (**`Nox`**).

1. **`Atrium` (Portail d'accueil)** : Vue synthétique affichant le nombre de textes conservés, la date romaine du jour, le pourcentage d'accomplissement de la semaine et le nombre d'exercices maîtrisés (`Arca V`) en déclinaisons et conjugaisons.
2. **`Lectio Litterarum` (Lecteur interlinéaire & Bibliothèque)** :
   * **`Index Textuum` (Bandeau gauche)** : Liste des œuvres, langue source, compteur de mots, badge `INTERLINEARIA`, modification (`✎`) et suppression (`×`).
   * **Zone de lecture centrale** : Affiche chaque mot en police **Cardo** au-dessus de sa glose en rouge terre cuite (**Outfit**), avec réglage de corps (`A-` / `A+`).
   * **`Monstrare / Occultare Interlinearia`** : Masque ou révèle instantanément les gloses par transparence chromatique en conservant strictement les boîtes englobantes (aucun saut vertical ni décalage horizontal).
   * **`Importare Textum` & `📷 Ex Imaginibus`** : Importation d'un texte brut, d'un fichier `.json` natif, ou **extraction OCR + gloses interlinéaires à partir d'une ou plusieurs photographies de pages** (y compris d'ouvrages anciens, fusionnées en un seul texte avec instructions personnalisées optionnelles au LLM).
   * **`Generare Novum` / `Generare sequentia` / `Addere Interlinearia`** : Création d'un texte inédit, prolongation stylistique d'un texte existant, ou génération de gloses par lots résilients via `gemini-2.5-flash`.
   * **`Fondere Textus`** : Fusion ordonnée de deux ou plusieurs textes en un seul document.
3. **`Fasti Romani` (Calendrier romain interactif)** :
   * **Grande phrase latine centrée** exprimant la date romaine sélectionnée en années **AUC** (*ab Urbe condita*) et équivalent grégorien/julien (`a.Chr.n.` / `p.Chr.n.`).
   * **Curseur d'évolution historique** permettant de naviguer entre le calendrier archaïque à 10 mois de Romulus (304 j.), le calendrier républicain de Numa (12 mois, 355 j.), la réforme solaire de Jules César (*Iulius*) et le parachèvement d'Auguste (*Augustus*, années bissextiles avec *ante diem bis sextum Kalendas Martias*).
   * **Grille cliquable des jours** avec lettres nundinales (`A`–`H`), fêtes romaines (`★`) et explication philologique complète du décompte inclusif (*Kalendae*, *Nonae*, *Idus*, *pridie*, *ante diem*).
4. **`Ordo Hebdomadalis` (Planificateur sur 7 jours)** : Suivi quotidien (*Dies Lunae* à *Dies Solis*) avec Latin et Grec ancien chaque jour, objectifs éditables et sauvegarde automatique.
5. **`Ludus Declinationum` (Jeu Leitner — 400 exercices)** : Sessions QCM de 10 questions pondérées (Latin, Grec ancien, Allemand, Grec moderne) avec indices grammaticaux commutables et explications détaillées.
6. **`Ludus Conjugationum` (Jeu Leitner — 500 exercices)** : Sessions QCM Leitner de 10 questions sur 5 langues (Latin, Grec ancien, Allemand, Italien, Grec moderne).

---

## 🏛️ Architectura (Architecture Workspace Cargo)

* **`crates/magister-core`** : Noyau métier pur (sans dépendance graphique) regroupant les modèles `serde`, le registre linguistique, le moteur SRS Leitner, les 900 exercices embarqués, le client asynchrone `GeminiClient` (`reqwest`, en-tête sensible `x-goog-api-key`, découpage par lots) et le moteur de persistance hybride `DualStorage` (`rusqlite` `bundled` + fallback JSON dans `data/`).
* **`crates/magister-app`** : Interface graphique native rendue sur GPU via **Iced 0.13** (`wgpu`, `cosmic-text` et `rustybuzz` en mode `Shaping::Advanced` pour un rendu irréprochable du grec polytonique), embarquant directement les polices libres *Cardo* et *Outfit* dans l'exécutable.
