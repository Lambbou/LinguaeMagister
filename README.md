# Linguae Magister

*Lectio litterarum antiquarum cum glosis interlinearibus.*

![Interface principale de Linguae Magister](LinguaeMagisterUI.png "Linguae Magister")

**Linguae Magister** est une application web moderne (Next.js / SQLite) conçue pour les apprenants de langues anciennes (grec ancien et latin). Elle permet de lire des textes littéraires avec des traductions interlinéaires mot-à-mot dynamiques, d'importer de nouveaux textes et d'utiliser l'intelligence artificielle (Gemini 2.5) pour générer des textes ou des gloses d'apprentissage.

---

## 🚀 Praerequisita & Configura (Prérequis et Configuration)

### 1. Prérequis
*   **Node.js** v18.0 ou supérieur.
*   **NPM** ou **Yarn** ou **PNPM**.
*   **Clé API Gemini** (Google AI Studio) pour la génération de textes et de gloses.

### 2. Configuration de l'API Gemini
Créez un fichier `.env.local` à la racine du projet (ou utilisez celui déjà présent) et insérez votre clé API Gemini :
```env
GEMINI_API_KEY=AIzaSy...
```
*Note : L'application lit également la clé directement si le fichier contient uniquement la clé brute.*

---

## 🛠️ Institutio (Installation)

1.  Placez-vous dans le répertoire du projet :
    ```bash
    cd LinguaeMagister
    ```
2.  Installez les dépendances npm. Cette commande installera également automatiquement `better-sqlite3` pour la base de données SQLite et `@google/genai` :
    ```bash
    npm install
    ```
3.  Lancez le serveur de développement local :
    ```bash
    npm run dev
    ```
4.  Ouvrez votre navigateur à l'adresse suivante : [http://localhost:3000](http://localhost:3000).

---

## 📖 Usus (Mode d'Emploi)

L'interface de l'application est entièrement rédigée en **langue latine** pour une immersion totale dans les langues classiques.

### 1. Interface de Lecture
*   **Index Textuum (Bandeau gauche) :** Affiche la liste des textes disponibles, l'auteur, la langue originale et un indicateur `Interlinearia` si les gloses sont chargées.
*   **Zone de lecture (Centre) :** Affiche le texte sélectionné. Chaque mot est disposé au-dessus de sa glose en rouge brique (terracotta).
*   **Monstrare/Occultare Interlinearia (Menu supérieur) :** Permet d'activer ou de désactiver instantanément l'affichage des gloses interlinéaires. Grâce à notre technique CSS de calage vertical, le texte original reste parfaitement stable sans aucun saut de ligne lors du masquage.

### 2. Importation de Textes (Importare Textum)
Cliquez sur le bouton **`Importare Textum`** dans le menu supérieur pour importer vos propres textes :
*   Entrez le **Titulus** (titre) et l'**Auctor** (auteur).
*   Sélectionnez la langue originale (Grec ou Latin) et la langue cible des gloses.
*   Copiez-collez le texte brut. L'application segmentera automatiquement le texte en paragraphes et en tokens de mots pour le rendu de lecture.

### 3. Génération IA (Generare Novum)
Cliquez sur le bouton **`Generare Novum`** pour utiliser l'API Gemini :
*   Décrivez le texte souhaité (ex. *Une fable d'Ésope avec un renard et un raisin*).
*   Choisissez la langue originale et la langue des gloses.
*   Cochez **`Interlinearia confestim addere`** pour que Gemini génère immédiatement la traduction mot-à-mot de chaque terme sous forme de schéma JSON structuré.

### 4. Ajout de Gloses à un Texte (Addere Interlinearia)
Si vous importez un texte brut sans traduction, ouvrez le texte et cliquez sur le bouton **`Addere Interlinearia`** dans le menu supérieur. L'application enverra les mots à Gemini pour générer et insérer automatiquement les gloses interlinéaires correspondantes.

---

## 🏛️ Architectura (Architecture Technique)

*   **Next.js 14 (App Router) & TypeScript :** Structure moderne assurant un rendu rapide et une gestion propre des composants de lecture.
*   **Double Mode Stockage (SQLite & JSON Fallback) :** 
    *   Si le module natif `better-sqlite3` est installé (via `npm install`), l'application l'utilise pour stocker les textes de manière persistante dans `database.db`.
    *   Si le projet s'exécute dans un environnement restreint (sans compilation de binaires natifs), l'application bascule automatiquement sur un système de fichiers JSON ultra-léger stocké dans le dossier `data/texts/` sans aucune interruption.
*   **Baseline Alignment CSS (Garniture interlinéaire) :** Utilisation d'un conteneur `inline-flex` avec `flex-direction: column` et un interlignage dynamique afin que l'activation des gloses ne provoque aucun décalage visuel désagréable.
*   **REST Gemini Client :** Appels directs à l'API Gemini par requêtes HTTP natives `fetch` (sans dépendance obligatoire au SDK) garantissant une compatibilité optimale.
