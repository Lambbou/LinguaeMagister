use std::collections::HashSet;

use crate::error::{MagisterError, Result};
use crate::models::{Difficulty, GrammarExercise};

const DECL_LAT: &str = include_str!("../../../data/exercises/declensions/lat.json");
const DECL_GRC: &str = include_str!("../../../data/exercises/declensions/grc.json");
const DECL_DEU: &str = include_str!("../../../data/exercises/declensions/deu.json");
const DECL_ELL: &str = include_str!("../../../data/exercises/declensions/ell.json");

const CONJ_LAT: &str = include_str!("../../../data/exercises/conjugations/lat.json");
const CONJ_GRC: &str = include_str!("../../../data/exercises/conjugations/grc.json");
const CONJ_DEU: &str = include_str!("../../../data/exercises/conjugations/deu.json");
const CONJ_ITA: &str = include_str!("../../../data/exercises/conjugations/ita.json");
const CONJ_ELL: &str = include_str!("../../../data/exercises/conjugations/ell.json");

/// Banque complète des exercices grammaticaux (400 déclinaisons + 500 conjugaisons)
/// embarquée statiquement dans le binaire pour un fonctionnement instantané et 100 % hors-ligne.
#[derive(Debug, Clone)]
pub struct ExerciseBank {
    declensions: Vec<GrammarExercise>,
    conjugations: Vec<GrammarExercise>,
}

impl ExerciseBank {
    /// Charge les 900 exercices embarqués dans le binaire.
    pub fn load_embedded() -> Result<Self> {
        let mut declensions = Vec::with_capacity(400);
        for raw in [DECL_LAT, DECL_GRC, DECL_DEU, DECL_ELL] {
            let parsed: Vec<GrammarExercise> = serde_json::from_str(raw)?;
            declensions.extend(parsed);
        }

        let mut conjugations = Vec::with_capacity(500);
        for raw in [CONJ_LAT, CONJ_GRC, CONJ_DEU, CONJ_ITA, CONJ_ELL] {
            let parsed: Vec<GrammarExercise> = serde_json::from_str(raw)?;
            conjugations.extend(parsed);
        }

        Ok(Self {
            declensions,
            conjugations,
        })
    }

    pub fn all_declensions(&self) -> &[GrammarExercise] {
        &self.declensions
    }

    pub fn all_conjugations(&self) -> &[GrammarExercise] {
        &self.conjugations
    }

    /// Filtre les exercices de déclinaisons par code langue (`lat`, `grc`, `deu`, `ell`) et difficulté optionnelle.
    pub fn declensions_for(
        &self,
        language_code: Option<&str>,
        difficulty: Option<Difficulty>,
    ) -> Vec<GrammarExercise> {
        self.declensions
            .iter()
            .filter(|ex| {
                language_code.is_none_or(|code| ex.language_code.eq_ignore_ascii_case(code))
                    && difficulty.is_none_or(|diff| ex.difficulty == diff)
            })
            .cloned()
            .collect()
    }

    /// Filtre les exercices de conjugaisons par code langue (`lat`, `grc`, `deu`, `ita`, `ell`) et difficulté optionnelle.
    pub fn conjugations_for(
        &self,
        language_code: Option<&str>,
        difficulty: Option<Difficulty>,
    ) -> Vec<GrammarExercise> {
        self.conjugations
            .iter()
            .filter(|ex| {
                language_code.is_none_or(|code| ex.language_code.eq_ignore_ascii_case(code))
                    && difficulty.is_none_or(|diff| ex.difficulty == diff)
            })
            .cloned()
            .collect()
    }

    /// Valide l'intégrité structurelle de tous les exercices (portage des règles de `validate-games.js`).
    pub fn validate(&self) -> Result<()> {
        let mut seen_ids = HashSet::with_capacity(self.declensions.len() + self.conjugations.len());

        for ex in self.declensions.iter().chain(self.conjugations.iter()) {
            if ex.id.trim().is_empty() {
                return Err(MagisterError::Validation(
                    "Exercice avec identifiant vide détecté.".to_string(),
                ));
            }
            if !seen_ids.insert(ex.id.as_str()) {
                return Err(MagisterError::Validation(format!(
                    "Identifiant d'exercice dupliqué : {}",
                    ex.id
                )));
            }
            if ex.options.len() != 4 {
                return Err(MagisterError::Validation(format!(
                    "L'exercice {} possède {} options au lieu de 4.",
                    ex.id,
                    ex.options.len()
                )));
            }
            if ex.options.iter().any(|opt| opt.trim().is_empty()) {
                return Err(MagisterError::Validation(format!(
                    "L'exercice {} possède une option vide.",
                    ex.id
                )));
            }
            if ex.correct_index >= ex.options.len() {
                return Err(MagisterError::Validation(format!(
                    "L'exercice {} a un correctIndex hors bornes ({}).",
                    ex.id, ex.correct_index
                )));
            }
            if !ex.sentence.contains("____") {
                return Err(MagisterError::Validation(format!(
                    "La phrase de l'exercice {} ne contient pas le trou '____'.",
                    ex.id
                )));
            }
            if ex.explanation.trim().is_empty()
                || ex.sentence_translation.trim().is_empty()
                || ex.grammatical_target.trim().is_empty()
                || ex.target_lemma.trim().is_empty()
                || ex.language_code.trim().is_empty()
            {
                return Err(MagisterError::Validation(format!(
                    "Métadonnées grammaticales incomplètes pour l'exercice {}.",
                    ex.id
                )));
            }
        }

        Ok(())
    }
}
