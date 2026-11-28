use std::fmt;
use std::path::PathBuf;

use magister_core::languages::{source_languages, target_languages, LanguageInfo};
use magister_core::leitner::{
    compute_box_stats, select_round_questions, update_question_box, LeitnerBoxStats, LeitnerState,
};
use magister_core::{ExerciseBank, ExerciseKind, GrammarExercise};

/// Les 5 espaces de travail de Linguae Magister.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveTab {
    #[default]
    Home,
    Reader,
    Planner,
    Declensions,
    Conjugations,
}

/// Option de langue affichée dans les listes déroulantes (`pick_list`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanguageChoice {
    pub code: &'static str,
    pub label: &'static str,
}

impl LanguageChoice {
    pub fn from_info(info: &'static LanguageInfo) -> Self {
        Self {
            code: info.code,
            label: info.name_latin,
        }
    }

    pub fn sources() -> Vec<Self> {
        source_languages().map(Self::from_info).collect()
    }

    pub fn targets() -> Vec<Self> {
        target_languages().map(Self::from_info).collect()
    }

    pub fn find_or_default(list: &[Self], code: &str) -> Self {
        list.iter()
            .copied()
            .find(|c| c.code.eq_ignore_ascii_case(code))
            .or_else(|| list.first().copied())
            .unwrap_or(Self {
                code: "lat",
                label: "Lingua Latina",
            })
    }
}

impl fmt::Display for LanguageChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.label, self.code)
    }
}

/// Session interactive de 10 questions QCM pilotée par l'algorithme de répétition espacée Leitner.
#[derive(Debug, Clone)]
pub struct QuizSession {
    pub kind: ExerciseKind,
    pub language_code: String,
    pub round_questions: Vec<GrammarExercise>,
    pub current_index: usize,
    pub selected_option: Option<usize>,
    pub last_promoted_box: Option<u8>,
    pub score: u32,
    pub show_result: bool,
    pub show_hint: bool,
    pub game_over: bool,
    pub box_stats: LeitnerBoxStats,
}

impl QuizSession {
    /// Démarre une nouvelle ronde de 10 questions pondérées pour une langue et un type d'exercice donnés.
    pub fn start_round(
        kind: ExerciseKind,
        language_code: &str,
        bank: &ExerciseBank,
        leitner_state: &LeitnerState,
    ) -> Self {
        let pool = Self::pool_for(kind, language_code, bank);
        let round_questions = select_round_questions(&pool, 10, leitner_state);
        let box_stats = compute_box_stats(&pool, leitner_state);

        Self {
            kind,
            language_code: language_code.to_string(),
            round_questions,
            current_index: 0,
            selected_option: None,
            last_promoted_box: None,
            score: 0,
            show_result: false,
            show_hint: false,
            game_over: false,
            box_stats,
        }
    }

    fn pool_for(
        kind: ExerciseKind,
        language_code: &str,
        bank: &ExerciseBank,
    ) -> Vec<GrammarExercise> {
        match kind {
            ExerciseKind::Declension => bank.declensions_for(Some(language_code), None),
            ExerciseKind::Conjugation => bank.conjugations_for(Some(language_code), None),
        }
    }

    pub fn current_question(&self) -> Option<&GrammarExercise> {
        if self.game_over {
            None
        } else {
            self.round_questions.get(self.current_index)
        }
    }

    /// Enregistre le choix QCM de l'utilisateur, met à jour la boîte Leitner et retourne `(exercise_id, new_box)`
    /// pour persistance immédiate dans `DualStorage`.
    pub fn submit_answer(
        &mut self,
        option_idx: usize,
        bank: &ExerciseBank,
        leitner_state: &mut LeitnerState,
    ) -> Option<(String, u8)> {
        if self.show_result || self.game_over {
            return None;
        }
        let current = self.round_questions.get(self.current_index)?;
        if option_idx >= current.options.len() {
            return None;
        }

        let is_correct = option_idx == current.correct_index;
        let ex_id = current.id.clone();

        self.selected_option = Some(option_idx);
        self.show_result = true;
        if is_correct {
            self.score += 10;
        }

        let new_box = update_question_box(leitner_state, &ex_id, is_correct);
        self.last_promoted_box = Some(new_box);

        let pool = Self::pool_for(self.kind, &self.language_code, bank);
        self.box_stats = compute_box_stats(&pool, leitner_state);

        Some((ex_id, new_box))
    }

    /// Passe à la question suivante ou clôture la session au bout des 10 questions.
    pub fn advance(&mut self) {
        self.show_result = false;
        self.selected_option = None;
        self.last_promoted_box = None;
        self.show_hint = false;

        if self.current_index + 1 >= self.round_questions.len() || self.current_index + 1 >= 10 {
            self.game_over = true;
        } else {
            self.current_index += 1;
        }
    }

    pub fn refresh_stats(&mut self, bank: &ExerciseBank, leitner_state: &LeitnerState) {
        let pool = Self::pool_for(self.kind, &self.language_code, bank);
        self.box_stats = compute_box_stats(&pool, leitner_state);
    }
}

/// Sous-mode de la modale *Importare Textum*.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImportMode {
    #[default]
    RawText,
    JsonFile,
}

/// Fenêtre modale active superposée à l'espace de travail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveModal {
    None,
    Import {
        mode: ImportMode,
        title: String,
        author: String,
        source_lang: LanguageChoice,
        target_lang: LanguageChoice,
        selected_json_path: Option<PathBuf>,
        error: Option<String>,
    },
    Generate {
        source_lang: LanguageChoice,
        target_lang: LanguageChoice,
        with_interlinear: bool,
        api_key_override: String,
        error: Option<String>,
    },
    EditMeta {
        text_id: String,
        title: String,
        author: String,
    },
    Merge {
        selected_ids: Vec<String>,
        use_first_meta: bool,
        custom_title: String,
        custom_author: String,
        error: Option<String>,
    },
    ConfirmDelete {
        text_id: String,
        title: String,
    },
}
