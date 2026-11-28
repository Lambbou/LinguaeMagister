# Rapport de Conception : LinguaeMagister

> [!NOTE]
> **Note historique & architecture actuelle** : Les sections 1 à 7 ci-dessous constituent l'étude de conception initiale (`v0.1.0`, prototype Web Next.js). Depuis la **`v0.2.0+`**, Linguae Magister a été intégralement réécrit en **application de bureau native 100 % Rust** (`Iced` GPU + `rusqlite` embarqué) tout en préservant fidèlement la charte humaniste définie ici. Voir la **[Section 8](#8-évolution-majeure-v020--architecture-desktop-native-100--rust)** en fin de document ainsi que [documentation.md](documentation.md) pour l'architecture en production.

Ce document présente l'étude de cas et l'architecture technique de **LinguaeMagister**, une application de lecture immersive destinée aux apprenants de langues anciennes (principalement le grec ancien et le latin). L'objectif de l'application est d'offrir une expérience de lecture fluide, agréable et à forte sensibilité humaniste, tout en intégrant des technologies modernes comme les modèles de langage (LLM) pour l'enrichissement des textes.

---

## 1. Analyse Fonctionnelle & Besoins de l'Utilisateur

L'application doit s'articuler autour de trois piliers fondamentaux :

```mermaid
graph TD
    UI[1. Interface de Lecture] <--> DB[(2. Base de Données)]
    Import[3. Outil d'Import & LLM] --> DB
    Import -.-> UI
```

### (1) L'Interface de Lecture
*   **Interface entièrement en latin :** L'intégralité de l'interface de l'application (boutons, formulaires, menus, messages) sera rédigée en langue latine (ex. : *Legere*, *Importare*, *Generare*, *Configuratio*), renforçant la dimension humaniste et immersive.
*   **Structure à double volet :**
    *   **Bandeau latéral (gauche) :** Liste des textes disponibles indiquant leur titre, leur longueur (nombre de mots/lignes) et si des notes interlinéaires sont présentes (partiellement ou totalement).
    *   **Barre de menu supérieure :** Accès aux fonctionnalités globales (préférences, import de textes, génération) et bouton d'action directe pour activer/désactiver les traductions interlinéaires.
    *   **Zone de lecture principale :** Affiche le texte original sélectionné.
*   **Règle d'interlignage strict :** Que la traduction interlinéaire soit activée ou non, le texte original doit conserver *exactement le même positionnement*. Si la traduction est désactivée, l'espace interlinéaire reste vide sans perturber le rythme visuel ni déplacer le texte d'un pixel.
*   **Différenciation chromatique :** Les notes interlinéaires doivent utiliser une couleur distincte et plus douce que le texte original pour ne pas le surcharger visuellement.
*   **Support des alphabets :** Rendu irréprochable des alphabets latin et grec (notamment le grec polytonique avec tous ses esprits et accents).

### (2) La Base de Données
*   **Format de stockage standardisé :** Représentation structurée des textes permettant de gérer trois états de traduction :
    1.  Traduction interlinéaire totale (chaque mot possède sa glose).
    2.  Traduction interlinéaire partielle (seuls les mots difficiles ou sélectionnés possèdent une glose).
    3.  Aucune traduction (texte brut segmenté).
*   **Persistance locale :** Possibilité d'ajouter des textes (via import direct ou génération LLM) et d'en supprimer.

### (3) L'Outil d'Importation & LLM
*   **Import simple :** Chargement d'un fichier `.txt` brut contenant le texte en langue originale.
*   **Génération par IA (ex. Gemini) :** Formulaire simplifié où l'utilisateur saisit :
    *   Une description textuelle (ex. : *"Une fable d'Ésope simplifiée sur un lion et un rat"*).
    *   La langue d'origine (par défaut **grec ancien**, modifiable).
    *   L'option d'ajouter des gloses interlinéaires et leur langue (par défaut **latin**, modifiable).
*   **Enrichissement a posteriori :** Pour un texte existant dépourvu de gloses, possibilité de demander à l'LLM de générer les notes interlinéaires associées.


---

## 2. Charte Graphique & Vibe Humaniste

Pour susciter l'inspiration et donner une dimension "humaniste" et académique à la lecture, l'interface s'éloigne des designs modernes froids (gris sombres, néons) au profit d'une esthétique inspirée des beaux livres de la Renaissance et des éditions critiques classiques (comme les collections Budé ou Loeb).

### Palette de Couleurs (Inspiration "Papier & Encre")
*   **Fond principal :** `#FCFAF2` (Blanc ivoire / parchemin doux, réduit la fatigue oculaire).
*   **Texte original :** `#2A2421` (Charbon chaud, plus doux que le noir pur).
*   **Traductions interlinéaires :** `#9E472A` (Rouge terre cuite / sanguine, rappelant les rubriques des manuscrits) ou `#2E5A44` (Vert olive antique).
*   **Bandeaux & Menus :** `#F3ECE0` (Sable chaud, délimitant proprement les espaces sans contraste agressif).
*   **Sélections / Highlights :** `#E8DFCD` (Doré doux, pour le survol et la sélection de mots).
*   **Bordures :** `#DFD5C6` (Ligne fine et discrète).

### Typographie
Le choix de la police est crucial pour le rendu du grec polytonique (qui comporte des combinaisons complexes d'accents aigus/graves/circonflexes, d'esprits rudes/doux et de sous-inscriptions d'iota).
*   **Police Principale (Serif Classique) :** **Cardo** (Google Fonts). Conçue spécifiquement pour les hellénistes et latinistes, elle reproduit fidèlement le style des caractères de l'imprimeur de la Renaissance Alde Manuce.
*   **Alternative Serif :** **EB Garamond** (Google Fonts).
*   **Police d'interface (Sans-Serif sobre) :** **Outfit** ou **Inter** (Google Fonts) pour les boutons, menus et métadonnées, garantissant une lisibilité moderne autour du texte classique.

---

## 3. Spécification du Format de Stockage (JSON)

Le format de stockage doit être standardisé pour représenter finement la structure du texte et l'association mot-à-mot (ou groupe de mots). Nous choisissons un format basé sur **JSON**.

### Structure Générale d'un Texte

```json
{
  "id": "urn:magister:text:0192a3b4-7d23-4c9f",
  "title": "Apologie de Socrate (Extrait)",
  "author": "Platon",
  "sourceLanguage": "grc",
  "targetLanguage": "fr",
  "hasInterlinear": true,
  "wordCount": 18,
  "description": "Exorde de l'Apologie de Socrate, où ce dernier s'adresse aux Athéniens sur l'effet des discours de ses accusateurs.",
  "content": [
    {
      "type": "paragraph",
      "sentences": [
        {
          "tokens": [
            { "w": "Ὅτι", "t": "Ce que" },
            { "w": "μὲν", "t": "en vérité" },
            { "w": "ὑμεῖς,", "t": "vous," },
            { "w": "ὦ", "t": "ô" },
            { "w": "ἄνδρες", "t": "hommes" },
            { "w": "Ἀθηναῖοι,", "t": "Athéniens," },
            { "w": "πεπόνθατε", "t": "avez éprouvé" },
            { "w": "ὑπὸ", "t": "par" },
            { "w": "τῶν", "t": "les" },
            { "w": "ἐμῶν", "t": "mes" },
            { "w": "κατηγόρων,", "t": "accusateurs," },
            { "w": "οὐκ", "t": "ne... pas" },
            { "w": "οἶδα·", "t": "je sais ;" }
          ]
        }
      ]
    }
  ]
}
```

### Flexibilité des Niveaux de Traduction
Pour répondre aux trois cas requis par l'analyse fonctionnelle :

1.  **Traduction totale :** Tous les tokens possèdent le champ `"w"` (original) et `"t"` (traduction) avec une valeur textuelle.
2.  **Traduction partielle :** Certains tokens ont `"t": null` (ou le champ est omis).
    ```json
    { "w": "Arma", "t": "Les armes" },
    { "w": "virumque", "t": "et l'homme" },
    { "w": "cano,", "t": null }
    ```
3.  **Aucune traduction :** Tous les tokens ont `"t": null`. L'application affiche uniquement le texte original, mais le système conserve la structure de tokens pour permettre une génération de notes ultérieure.

### Gestion de la Ponctuation et des Groupements de Mots
*   **Ponctuation simple :** Attachée directement au mot (ex. `"ὑμεῖς,"`, `"οἶδα·"`) pour simplifier l'alignement vertical.
*   **Mots composés / Locutions :** Si plusieurs mots d'origine correspondent à une glose unique (ou vice-versa), ils peuvent être stockés soit séparément avec des gloses précises, soit regroupés dans un seul token si nécessaire (ex. `{"w": "inquit", "t": "dit-il"}`).

---

## 4. Choix de l'Architecture & Technologies

Pour réaliser cette application, nous comparons deux architectures majeures :

### Option A : SPA Client Unique (React / Vite + IndexedDB)
Toute l'application s'exécute dans le navigateur.
*   **Avantages :** Zéro déploiement de serveur nécessaire. Facile à distribuer (simple dossier HTML/JS statique). Utilisation d'IndexedDB pour stocker les textes localement.
*   **Inconvénients :** Pour appeler l'API Gemini, l'utilisateur doit renseigner sa propre clé d'API directement dans le navigateur, ce qui pose des questions d'ergonomie et de sécurité. L'importation de fichiers `.txt` locaux est possible via l'API File du navigateur, mais il n'y a pas d'accès direct au disque système.

### Option B : Application Locale Fullstack (Next.js + SQLite) [RECOMMANDÉE]
Une application moderne tournant localement sur la machine de l'utilisateur (ou hébergée sur un serveur privé).
*   **Avantages :**
    *   **Next.js (React + TypeScript)** unifie le frontend et le backend.
    *   Les **API Routes** de Next.js permettent de centraliser et masquer les clés d'API Gemini de façon sécurisée (via des variables d'environnement).
    *   **SQLite** fournit un moteur de base de données relationnelle extrêmement robuste, persistant dans un fichier unique (ex. `database.db`) dans le dossier de l'application. On peut y utiliser la table suivante :
        ```sql
        CREATE TABLE texts (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            author TEXT,
            source_language TEXT NOT NULL,
            target_language TEXT,
            has_interlinear BOOLEAN NOT NULL DEFAULT 0,
            word_count INTEGER,
            content JSON NOT NULL
        );
        ```
    *   Installation et démarrage très simples avec un unique `npm run dev`.

### Synthèse des Choix Techniques
*   **Framework Principal :** Next.js 14+ (App Router).
*   **Base de Données :** SQLite via `better-sqlite3` ou `sqlite3` (intégré directement dans l'environnement Node de Next.js).
*   **Design & Layout :** HTML5 Sémantique & **CSS Standard (Vanilla)**.
    *   L'utilisation de CSS pur via des variables CSS globales (`--bg-color`, `--text-color`, etc.) est idéale pour contrôler finement l'interlignage et le positionnement du texte interlinéaire, tout en évitant les surcharges de frameworks CSS comme Tailwind.
*   **SDK Gemini :** `@google/genai` (SDK officiel Google).

---

## 5. Rendu Visuel & Technique de l'Interlinéaire (CSS)

La contrainte technique clé est d'assurer que **l'interligne reste identique**, que les gloses interlinéaires soient affichées ou non, pour éviter tout sautillement visuel.

### Structure HTML recommandée pour le texte

```html
<article class="reading-pane show-glosses">
  <p class="paragraph">
    <span class="word-group">
      <span class="original-word">Arma</span>
      <span class="gloss-word">les armes</span>
    </span>
    <span class="word-group">
      <span class="original-word">virumque</span>
      <span class="gloss-word">et l'homme</span>
    </span>
    <span class="word-group">
      <span class="original-word">cano,</span>
      <span class="gloss-word">je chante,</span>
    </span>
  </p>
</article>
```

### Implémentation CSS (Le secret de l'interlignage stable)

```css
:root {
  --color-paper: #FCFAF2;
  --color-ink: #2A2421;
  --color-gloss: #9E472A;
  --font-classical: 'Cardo', 'EB Garamond', serif;
  --font-interface: 'Outfit', sans-serif;
  --gloss-height: 1.2em; /* Hauteur fixe de l'interligne de traduction */
}

.reading-pane {
  background-color: var(--color-paper);
  padding: 2rem;
  line-height: 2.8; /* Grand interligne pour accueillir confortablement le texte + glose */
}

.word-group {
  display: inline-flex;
  flex-direction: column;
  align-items: center;
  margin-right: 0.5rem;
  margin-bottom: 0.8rem;
  vertical-align: bottom; /* Aligne le texte original sur une ligne de base uniforme */
}

.original-word {
  font-family: var(--font-classical);
  font-size: 1.3rem;
  color: var(--color-ink);
  line-height: 1.2;
}

.gloss-word {
  font-family: var(--font-interface);
  font-size: 0.85rem;
  color: var(--color-gloss);
  line-height: 1.2;
  height: var(--gloss-height);
  margin-top: 0.3rem;
  
  /* Animation douce lors de l'activation/désactivation */
  transition: opacity 0.3s ease, transform 0.3s ease;
  opacity: 1;
  transform: translateY(0);
}

/* Mode "Texte Original Seul" */
.reading-pane.hide-glosses .gloss-word {
  opacity: 0;
  pointer-events: none;
  /* L'élément conserve sa hauteur (height: var(--gloss-height)) dans le DOM. 
     Le flux HTML ne change pas, l'interligne global reste parfaitement stable. */
}
```

---

## 6. Intégration de l'IA (Gemini API & Structured Outputs)

Pour garantir que l'LLM renvoie des données structurées prêtes à être injectées dans notre base de données JSON sans plantage d'analyseur (parsing error), nous exploiterons la fonctionnalité **Structured Outputs** de l'API Gemini.

### Prompts de Requête LLM

#### A. Génération de texte enrichi à partir d'une description utilisateur
**Prompt système :**
> Vous êtes un professeur de langues anciennes (latin et grec ancien). Votre tâche est de générer un texte correspondant à la demande de l'utilisateur, découpé en paragraphes et en tokens de mots individuels. Pour chaque token, vous devez fournir la forme textuelle exacte ("w") et sa glose de traduction interlinéaire ("t") dans la langue cible spécifiée par l'utilisateur.
> Si l'utilisateur a désactivé les gloses interlinéaires lors de la configuration, laissez le champ "t" à null ou omettez-le.
> Renvoyez impérativement le résultat sous la forme d'un objet JSON valide conforme au schéma fourni.

**Schéma de réponse attendu (JSON Schema) :**
```json
{
  "type": "object",
  "properties": {
    "title": { "type": "string" },
    "author": { "type": "string" },
    "sourceLanguage": { "type": "string" },
    "targetLanguage": { "type": "string" },
    "hasInterlinear": { "type": "boolean" },
    "content": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "type": { "type": "string", "enum": ["paragraph"] },
          "tokens": {
            "type": "array",
            "items": {
              "type": "object",
              "properties": {
                "w": { "type": "string" },
                "t": { "type": "string", "nullable": true }
              },
              "required": ["w"]
            }
          }
        },
        "required": ["type", "tokens"]
      }
    }
  },
  "required": ["title", "author", "sourceLanguage", "targetLanguage", "hasInterlinear", "content"]
}
```

#### B. Génération de gloses interlinéaires pour un texte existant
Lorsqu'un texte est déjà en base de données mais n'a pas de gloses (valeurs `"t"` absentes ou nulles), l'application peut envoyer le texte brut à l'LLM avec l'instruction suivante :
> Traduis mot à mot (ou groupe de mots cohérent) le texte suivant de manière interlinéaire. Conserve la séquence exacte des tokens originaux fournis dans la requête et renvoie-les avec leur traduction correspondante dans le champ "t".

---

## 7. Plan de Validation et Étapes Suivantes

Afin de valider la conception avant le développement complet, nous préconisons :
1.  **Validation typographique :** Création d'une maquette HTML/CSS statique de test avec des textes complexes en grec polytonique (ex: Homère ou Platon avec esprits/accents) et en latin pour s'assurer que les polices *Cardo* et *EB Garamond* se chargent correctement et que l'alignement vertical mot-glose est stable.
2.  **Maquette API Gemini :** Un script de test en Node.js pour valider que Gemini retourne des données conformes au JSON Schema sans erreurs structurelles.
3.  **Validation de la persistance :** Initialisation d'un fichier SQLite local de test pour valider les opérations de lecture/écriture des objets JSON imbriqués.
4.  **Documentation d'installation et d'utilisation :** Rédaction d'un guide complet et très clair reprenant les prérequis (Node.js, clé API Gemini), la procédure d'installation (`npm install`) et de démarrage, ainsi que le manuel d'utilisation de l'interface en latin.

---

## 8. Évolution Majeure (`v0.2.0+`) — Architecture Desktop Native 100 % Rust

Afin d'affranchir l'application de toute dépendance à Node.js, au navigateur et aux modules natifs externes, le projet a fait l'objet d'une réécriture complète en **Rust** structurée en deux crates (`magister-core` et `magister-app`) :

* **Rendu GPU natif & typographie hors-ligne (`Iced 0.13`)** : les polices *Cardo* et *Outfit* ainsi que le sceau vectoriel *Sigillum Aldinum* (`SVG`) sont embarqués directement dans l'exécutable. Le façonnage OpenType (`Shaping::Advanced` via `cosmic-text` / `rustybuzz`) assure un rendu exact du grec polytonique, et l'interlignage zéro *layout shift* est garanti géométriquement par commutation chromatique vers `Color::TRANSPARENT`.
* **Nouveaux ateliers pédagogiques** :
  * **900 exercices grammaticaux** (400 déclinaisons et 500 conjugaisons en 5 langues) pilotés par répétition espacée (**Leitner** à 5 boîtes) et planificateur hebdomadaire (*Ordo Hebdomadalis*).
  * **`Fasti Romani`** : calendrier romain interactif cliquable retraçant l'évolution de l'année romaine de Romulus (10 mois) à Jules César et Auguste (dates **AUC** et équivalent grégorien).
  * **`Ex Imaginibus`** : extraction OCR multimodale et création automatique de l'interligne à partir d'une ou plusieurs photographies de pages (y compris d'ouvrages anciens).
* **Persistance isolée & mises à jour sécurisées** : SQLite compilé statiquement (`rusqlite` `bundled`) avec migrations versionnées (`PRAGMA user_version`), sauvegardes automatiques dans `backups/`, séparation stricte des données utilisateur (`%APPDATA%\LinguaeMagister` sous Windows, `~/.local/share/linguae-magister` sous Linux XDG), installateurs natifs (`Inno Setup` / `install.sh`) et vérificateur de mises à jour GitHub Releases contrôlé par **SHA-256**.

---
*Rapport rédigé et mis à jour par Antigravity pour le projet LinguaeMagister.*

