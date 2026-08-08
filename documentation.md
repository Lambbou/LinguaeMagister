# Documentation du Projet — Linguae Magister

## Table des Matières

- [1. Présentation](#1-présentation)
  - [Fonctionnalités principales](#fonctionnalités-principales)
  - [Public cible](#public-cible)
- [2. Installation & Configuration](#2-installation--configuration)
  - [Prérequis](#prérequis)
  - [Installation](#installation)
  - [Configuration de la clé API Gemini](#configuration-de-la-clé-api-gemini)
- [3. Structure du Projet](#3-structure-du-projet)
- [4. Architecture Technique](#4-architecture-technique)
  - [Frontend](#1-frontend)
  - [Backend — API Routes](#2-backend--api-routes)
  - [Base de données](#3-base-de-données)
  - [Intelligence Artificielle (Gemini)](#4-intelligence-artificielle-gemini)
- [5. Format de Stockage des Textes](#5-format-de-stockage-des-textes)
- [6. Flux de Données](#6-flux-de-données)
- [7. Interface Utilisateur](#7-interface-utilisateur)
- [8. API Reference](#8-api-reference)

---

## 1. Présentation

**Linguae Magister** est une application web de lecture immersive destinée aux apprenants de langues anciennes (grec ancien et latin). Elle permet de lire des textes littéraires classiques avec des traductions interlinéaires mot-à-mot, générées automatiquement par l'intelligence artificielle.

### Fonctionnalités principales

| Fonctionnalité | Description |
|----------------|-------------|
| **Bibliothèque de textes** | Liste latérale des textes stockés, avec métadonnées (titre, auteur, langue) et indicateur `Interlinearia` |
| **Lecture avec gloses** | Affichage du texte original avec sa traduction sous chaque mot (option afficher/masquer sans décalage visuel) |
| **Importation** | Coller du texte brut ou importer un fichier JSON structuré, segmentation automatique en paragraphes/tokens |
| **Génération IA (Gemini)** | Décrire un sujet et Gemini génère un texte dans la langue d'origine avec gloses optionnelles |
| **Enrichissement a posteriori** | Ajouter des gloses à un texte existant sans traduction via Gemini |
| **Fusion de textes** | Combiner plusieurs textes en un seul |
| **Édition / Suppression** | Modifier le titre ou l'auteur d'un texte, ou le supprimer |

### Public cible

- Étudiants de grec ancien et latin
- Enseignants de langues classiques
- Tout chercheur souhaitant travailler avec des textes interlinéaires

---

## 2. Installation & Configuration

### Prérequis

- **Node.js** v18 ou supérieur
- **npm**, **yarn** ou **pnpm**
- Une clé API Gemini (obtenue via [Google AI Studio](https://aistudio.google.com))

### Installation

```bash
# Se placer dans le répertoire du projet
cd LinguaeMagister

# Installer les dépendances
npm install

# Lancer le serveur de développement
npm run dev
```

Ouvrir ensuite le navigateur à l'adresse **http://localhost:3000**.

### Configuration de la clé API Gemini

Créer un fichier `.env.local` à la racine du projet avec votre clé API :

```env
GEMINI_API_KEY=AIzaSy...votre_cle_api
```

L'application accepte également le format suivant (clé brute) :

```
AIzaSy...votre_cle_api
```

---

## 3. Structure du Projet

```
LinguaeMagister/
├── src/
│   ├── app/
│   │   ├── layout.tsx          # Layout racine (html lang="la")
│   │   ├── globals.css         # Styles globaux / variables CSS
│   │   ├── page.tsx            # Composant principal (interface utilisateur
│   │   │                         et logique frontend)
│   │   └── api/
│   │       ├── generate/route.ts     # POST — Générer un texte via Gemini
│   │       ├── gloss/route.ts        # POST — Ajouter des gloses à un texte
│   │       ├── texts/route.ts        # GET — Lister tous les textes
│   │       │         POST — Importer un nouveau texte
│   │       │         POST /merge     # Fuser plusieurs textes
│   │       └── texts/[id]/route.ts  # GET — Obtenir un texte par ID
│   │         PATCH — Mettre à jour titre/auteur
│   │         DELETE — Supprimer un texte
│   ├── lib/
│   │   ├── db.ts           # Couche de données (SQLite / JSON fallback)
│   │   └── gemini.ts       # Fonctions d'appel Gemini API
├── data/
│   └── texts/              # Fallback JSON (si SQLite indisponible)
├── database.db             # Base SQLite (crée au démarrage)
├── De_Oratore_1.json       # Texte seed initial
├── package.json
├── .env.local              # Clé API Gemini
└── README.md               # Documentation d'usage utilisateur
```

---

## 4. Architecture Technique

### 4.1 Frontend

Le frontend est un **seul composant React** (`src/app/page.tsx`) qui gère l'intégralité de l'interface :

- **États** : gestion via `useState` et `useEffect` (pas de Redux, Zustand n'est pas utilisé dans le code final)
- **Données** : appels `fetch` directs vers les API Routes Next.js
- **Modales** : importation, génération IA, édition, fusion — toutes inline dans `page.tsx`
- **Icônes** : bibliothèque `lucide-react`

```
┌─────────────────────────────────────────────┐
│              Top Bar (menu)                  │
│  Importer   Generare   Fondere   Glosses     │
├──────────┬──────────────────────────────────┤
│ Side     │            Reading               │
│ bar      │            Pane                  │
│          │                                  │
│ — Textus │    Arma virumque primo ...       │
│           │    Les armes homme  first ...   │
│ — Alia   │    ...                           │
└──────────┴──────────────────────────────────┘
```

### 4.2 Backend — API Routes

Les API Routes Next.js servent de pont entre le frontend et la base de données (ou Gemini) :

| Route | Méthode | Description |
|-------|---------|-------------|
| `/api/texts` | GET | Retourne la liste de tous les textes (métadonnées uniquement) |
| `/api/texts` | POST | Crée un nouveau texte (import brut ou JSON structuré) |
| `/api/texts/merge` | POST | Fusionne plusieurs textes en un seul |
| `/api/texts/[id]` | GET | Retourne les détails complets d'un texte par son ID |
| `/api/texts/[id]` | PATCH | Met à jour le titre et/ou l'auteur d'un texte |
| `/api/texts/[id]` | DELETE | Supprime un texte par son ID |
| `/api/generate` | POST | Génère un nouveau texte via Gemini (avec ou sans gloses) |
| `/api/gloss` | POST | Ajoute des gloses à un texte existant via Gemini |

### 4.3 Base de données

La couche `db.ts` implémente une **double stratégie de persistence** :

1. **SQLite** (`better-sqlite3`) — Mode principal
   - Fichier `database.db` à la racine
   - Table `texts` avec colonnes : `id`, `title`, `author`, `sourceLanguage`, `targetLanguage`, `hasInterlinear`, `wordCount`, `content`
2. **Fallback JSON** — Mode alternatif
   - Si `better-sqlite3` ne peut pas être chargé (binaire natif indisponible), bascule automatique sur des fichiers `.json` dans le dossier `data/texts/`

```
┌─────────────尝试 SQLite ───────────┐
│                                     │
│  Réussi ? ←——— Non ←—— Seed auto   │
│    ↓                                │
│  SQLite (database.db)              │
│                                     │
│  JSON files (data/texts/*.json)    │
└─────────────────────────────────────┘
```

Opérations disponibles : `getAllTexts()`, `getTextById()`, `saveText()`, `deleteText()`

### 4.4 Intelligence Artificielle (Gemini)

La bibliothèque `gemini.ts` contient deux fonctions exportées qui appellent l'API Gemini REST directement via `fetch` :

| Fonction | Description |
|----------|-------------|
| `generateTextFromLLM()` | Génère un texte complet avec métadonnées, paragraphe et tokens (structure JSON validée par Schema) |
| `generateGlossesForTokens()` | Traduit mot-à-mot une liste de tokens existants |

Utilise le modèle **gemini-2.5-flash** avec des **JSON Schema** pour garantir un retour structuré valide.

---

## 5. Format de Stockage des Textes

Chaque texte est stocké sous la forme d'un objet JSON sérialisé :

```json
{
  "id": "urn:magister:text:0192a3b4-7d23-4c9f",
  "title": "Apologie de Socrate (Extrait)",
  "author": "Platon",
  "sourceLanguage": "greek",
  "targetLanguage": "latin",
  "hasInterlinear": true,
  "wordCount": 18,
  "content": [
    {
      "type": "paragraph",
      "tokens": [
        { "w": "Ὅτι", "t": "Ce que" },
        { "w": "μὲν", "t": "en vérité" },
        { "w": "ὑμεῖς,", "t": "vous," },
        { "w": "οὐκ", "t": null }
      ]
    }
  ]
}
```

### Champs principaux

| Champ | Type | Description |
|-------|------|-------------|
| `id` | string | Identifiant unique (UUID) |
| `title` | string | Titre du texte |
| `author` | string | Nom de l'auteur |
| `sourceLanguage` | string | Code langue source (`greek`, `latin`) |
| `targetLanguage` | string | Code langue cible (`latin`, `french`, `english`) |
| `hasInterlinear` | boolean | Indique s'il y a des gloses partielles ou totales |
| `wordCount` | number | Nombre total de tokens |
| `content` | json | Tableau structurée de paragraphes et tokens |

### Structure d'un token

| Champ | Type | Description |
|-------|------|-------------|
| `w` | string | Mot original (y compris ponctuation) |
| `t` | string \|\| null | Tradulation interlinéaire (peut être `null`) |

### Trois états de traduction possibles

1. **Traduction totale** : tous les tokens ont un `"t"` non null
2. **Traduction partielle** : certains tokens ont `"t": null`
3. **Aucune traduction** : tous les tokens ont `"t": null` — la structure reste cependant en place pour permettre une génération de glose ultérieure

---

## 6. Flux de Données

```
Utilisateur (interface latine)
         │
         ├─→ Sidebar liste textes ───────────┐
         │                                     │
         ├─→ Sélection texte par ID            │──── GET /api/texts/:id ──── db.getTextById()
         │                                     │
         ├─→ Importer brute (raw text)        │──── POST /api/texts ──── parseRawTextToTokens()
         │                                     │                   ──── db.saveText()
         ├─→ Importer JSON                    │
         │                                     │
         ├─→ Générer avec IA                  │──── POST /api/generate  ── generateTextFromLLM() (Gemini)
         │                                     │                 ──── db.saveText()
         │                                     │
         ├─→ Ajouter gloses à un texte        │──── POST /api/gloss     ── generateGlossesForTokens() (Gemini)
         │                                     │                 ──── db.saveText()
         │                                     │
         ├─→ Fusionner textes                 │──── POST /api/texts/merge ── combinaison de contenus
         │                                     │                 ──── db.saveText()
         │                                     │
         └─→ Éditer / Supprimer       ┐──── PATCH or DELETE /api/texts/:id — db.updateText() / db.deleteText()

```

---

## 7. Interface Utilisateur

### Palette de couleurs ("Papier & Encre")

| Élément | Couleur | Valeur |
|---------|---------|--------|
| Fond principal | Blanc ivoire / parchemin doux | `#FCFAF2` |
| Texte original | Charbon chaud | `#2A2421` |
| Traductions interlinéaires | Rouge terre cuite / sanguine | `#9E472A` |
| Bandeaux & Menus | Sable chaud | `#F3ECE0` |
| Sélections / Highlights | Doré doux | `#E8DFCD` |
| Bordures | Ligne fine et discrète | `#DFD5C6` |

### Technologie d'interlignage stable

Les gloses interlinéaires se masquent par **opacity + pointer-events**, **en conservant leur espace DOM** :

```css
/* Gloses visibles */
.gloss-word { opacity: 1; }

/* Gloses masquées — l'espace reste reservé, aucun décalage visuel */
.hide-glosses .gloss-word {
  opacity: 0;
  pointer-events: none;
  /* height conservé en DOM → l'interligne global ne change pas */
}
```

### Typographie

- **Texte classique** : `Cardo` (conçue pour hellénistes et latinistes, style Renaissance)
- **Interface** : `Outfit` ou `Inter` (sans-serif sobre)

---

## 8. API Reference

### GET `/api/texts`

Retourne la liste de tous les textes stockés.

**Réponse :**
```json
{
  "success": true,
  "texts": [
    {
      "id": "...",
      "title": "De Oratore I",
      "author": "Cicero",
      "sourceLanguage": "Latin",
      "targetLanguage": "French",
      "hasInterlinear": true,
      "wordCount": 1250
    }
  ]
}
```

### POST `/api/texts`

Crée un nouveau texte. Deux modes au choix :

**Mode brut (rawText)** :
```json
{
  "title": "Nouveau Textus",
  "author": "Inconnu",
  "sourceLanguage": "greek",
  "targetLanguage": "latin",
  "rawText": "Ἐν ἀρχῇ ἦν ὁ λόγος...\n\n..."
}
```

**Mode JSON structuré** (format natif Linguae Magister) :
```json
{
  "id": "...",
  "title": "Nouveau Textus",
  "author": "Inconnu",
  "sourceLanguage": "greek",
  "targetLanguage": "latin",
  "hasInterlinear": true,
  "content": [
    { "type": "paragraph", "tokens": [
      { "w": "Ἐν", "t": "Dans" },
      { "w": "ἀρχῇ", "t": "le commencement" }
    ]}
  ]
}
```

### POST `/api/texts/merge`

Fusionne plusieurs textes en un seul.

**Requête :**
```json
{
  "ids": ["uuid-1", "uuid-2", "uuid-3"],
  "title": "Opera Combinata",
  "author": "Authores Varii"
}
```

### GET `/api/texts/[id]`

Retourne les détails complets d'un texte.

**Réponse :**
```json
{
  "success": true,
  "text": { ... /* tous les champs du format de stockage */ }
}
```

### PATCH `/api/texts/[id]`

Met à jour le titre et/ou l'auteur d'un texte.

**Requête :**
```json
{
  "title": "Nouveau titre",
  "author": "Nouvel auteur"
}
```

### DELETE `/api/texts/[id]`

Supprime un texte par son ID.

### POST `/api/generate`

Génère un nouveau texte via l'API Gemini avec ou sans gloses interlinéaires.

**Requête :**
```json
{
  "prompt": "Une fable de Phèdre sur le lion et la souris",
  "sourceLanguage": "Latin",
  "targetLanguage": "French",
  "withInterlinear": true
}
```

### POST `/api/gloss`

Ajoute des gloses interlinéaires à un texte existant via l'API Gemini.

**Requête :**
```json
{
  "id": "uuid-du-texte",
  "targetLanguage": "french"
}
```

---

*Dernière mise à jour : 2026-06-27*
