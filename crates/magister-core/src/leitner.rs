use std::collections::HashMap;

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::models::GrammarExercise;

/// État de progression Leitner : associe `exercise_id -> boîte (1..=5)`.
pub type LeitnerState = HashMap<String, u8>;

/// Distribution d'un ensemble d'exercices à travers les 5 boîtes de Leitner.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeitnerBoxStats {
    pub box1: usize,
    pub box2: usize,
    pub box3: usize,
    pub box4: usize,
    pub box5: usize,
}

impl LeitnerBoxStats {
    pub fn total(&self) -> usize {
        self.box1 + self.box2 + self.box3 + self.box4 + self.box5
    }
}

/// Retourne la boîte actuelle d'un exercice (par défaut Boîte 1).
pub fn get_question_box(state: &LeitnerState, exercise_id: &str) -> u8 {
    state.get(exercise_id).copied().unwrap_or(1).clamp(1, 5)
}

/// Calcule la nouvelle boîte Leitner (1..=5) après une réponse.
/// Une bonne réponse promeut l'exercice (+1 jusqu'à 5) ; une erreur le renvoie en Boîte 1.
pub fn next_leitner_box(current_box: u8, is_correct: bool) -> u8 {
    if is_correct {
        (current_box.clamp(1, 5) + 1).min(5)
    } else {
        1
    }
}

/// Met à jour en place la boîte Leitner d'un exercice et retourne la nouvelle boîte.
pub fn update_question_box(state: &mut LeitnerState, exercise_id: &str, is_correct: bool) -> u8 {
    let current = get_question_box(state, exercise_id);
    let updated = next_leitner_box(current, is_correct);
    state.insert(exercise_id.to_string(), updated);
    updated
}

/// Poids de tirage probabiliste associé à une boîte Leitner :
/// Boîte 1 -> poids 5, Boîte 2 -> poids 4, ..., Boîte 5 -> poids 1.
pub fn leitner_weight(box_num: u8) -> u32 {
    u32::from(6_u8.saturating_sub(box_num.clamp(1, 5)).max(1))
}

/// Calcule la répartition des exercices d'une langue dans les 5 boîtes Leitner.
pub fn compute_box_stats(exercises: &[GrammarExercise], state: &LeitnerState) -> LeitnerBoxStats {
    let mut stats = LeitnerBoxStats::default();
    for ex in exercises {
        match get_question_box(state, &ex.id) {
            1 => stats.box1 += 1,
            2 => stats.box2 += 1,
            3 => stats.box3 += 1,
            4 => stats.box4 += 1,
            _ => stats.box5 += 1,
        }
    }
    stats
}

/// Sélectionne `count` exercices (sans remise) par tirage aléatoire pondéré selon leurs boîtes Leitner,
/// en utilisant un générateur aléatoire explicite (facilite les tests déterministes).
pub fn select_round_questions_with_rng<R: Rng + ?Sized>(
    exercises: &[GrammarExercise],
    count: usize,
    state: &LeitnerState,
    rng: &mut R,
) -> Vec<GrammarExercise> {
    if exercises.is_empty() || count == 0 {
        return Vec::new();
    }
    if exercises.len() <= count {
        return exercises.to_vec();
    }

    let mut pool: Vec<(usize, u32)> = exercises
        .iter()
        .enumerate()
        .map(|(idx, ex)| {
            let box_num = get_question_box(state, &ex.id);
            (idx, leitner_weight(box_num))
        })
        .collect();

    let mut selected = Vec::with_capacity(count);

    while selected.len() < count && !pool.is_empty() {
        let total_weight: u32 = pool.iter().map(|(_, w)| *w).sum();
        let mut roll = rng.gen_range(0..total_weight);

        let mut chosen_pool_idx = 0;
        for (i, (_, weight)) in pool.iter().enumerate() {
            if roll < *weight {
                chosen_pool_idx = i;
                break;
            }
            roll -= *weight;
        }

        let (exercise_idx, _) = pool.remove(chosen_pool_idx);
        selected.push(exercises[exercise_idx].clone());
    }

    selected
}

/// Sélectionne une ronde de `count` exercices (par ex. 10) avec le générateur aléatoire courant du thread.
pub fn select_round_questions(
    exercises: &[GrammarExercise],
    count: usize,
    state: &LeitnerState,
) -> Vec<GrammarExercise> {
    let mut rng = rand::thread_rng();
    select_round_questions_with_rng(exercises, count, state, &mut rng)
}
