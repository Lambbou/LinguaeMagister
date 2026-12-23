use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

use magister_core::languages::{source_languages, target_languages, LanguageInfo};
use magister_core::leitner::{
    compute_box_stats, select_round_questions, update_question_box, LeitnerBoxStats, LeitnerState,
};
use magister_core::roman_calendar::{
    civil_to_auc_year, months_for_era, resolve_today_date, CalendarEra, CivilDate,
};
use magister_core::{ExerciseBank, ExerciseKind, GrammarExercise, TextFolder, TextSummary};

/// Les 6 espaces de travail de Linguae Magister.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveTab {
    #[default]
    Home,
    Reader,
    Planner,
    RomanCalendar,
    Declensions,
    Conjugations,
}

/// État interactif de l'activité `Fasti Romani` (Calendrier Romain).
#[derive(Debug, Clone)]
pub struct RomanCalendarState {
    pub era: CalendarEra,
    pub auc_year: u32,
    pub month_index: usize,
    pub selected_day: u8,
}

impl RomanCalendarState {
    /// Initialise le calendrier romain sur une date civile précise (en ère moderne `AugustanModern`).
    pub fn for_date(date: CivilDate) -> Self {
        let auc_year = civil_to_auc_year(date.year, true);
        let month_index = usize::from(date.month.clamp(1, 12) - 1);
        let months = months_for_era(CalendarEra::AugustanModern, auc_year);
        let max_day = months.get(month_index).map(|m| m.days).unwrap_or(31);
        Self {
            era: CalendarEra::AugustanModern,
            auc_year,
            month_index,
            selected_day: date.day.clamp(1, max_day),
        }
    }
}

impl Default for RomanCalendarState {
    fn default() -> Self {
        Self::for_date(resolve_today_date())
    }
}

impl RomanCalendarState {
    /// Change l'époque historique via le curseur tout en préservant intelligemment le mois correspondant
    /// (y compris *Quintilis <-> Iulius* et *Sextilis <-> Augustus*) et en ajustant le numéro du jour.
    pub fn set_era(&mut self, new_era: CalendarEra) {
        if self.era == new_era {
            return;
        }
        let old_months = months_for_era(self.era, self.auc_year);
        let prev_name = old_months
            .get(self.month_index)
            .map(|m| m.name_nominative)
            .unwrap_or("Martius");

        self.era = new_era;
        self.auc_year = new_era.default_auc_year();

        let new_months = months_for_era(self.era, self.auc_year);
        let mapped_idx = new_months
            .iter()
            .position(|m| {
                m.name_nominative == prev_name
                    || matches!(
                        (prev_name, m.name_nominative),
                        ("Quintilis", "Iulius")
                            | ("Iulius", "Quintilis")
                            | ("Sextilis", "Augustus")
                            | ("Augustus", "Sextilis")
                    )
            })
            .unwrap_or(0);

        self.month_index = mapped_idx;
        let max_day = new_months
            .get(self.month_index)
            .map(|m| m.days)
            .unwrap_or(1);
        self.selected_day = self.selected_day.clamp(1, max_day);
    }

    pub fn set_month(&mut self, idx: usize) {
        let months = months_for_era(self.era, self.auc_year);
        if idx < months.len() {
            self.month_index = idx;
            self.selected_day = self.selected_day.clamp(1, months[idx].days);
        }
    }

    pub fn adjust_year(&mut self, delta: i32) {
        let next = (self.auc_year as i64 + i64::from(delta)).clamp(1, 4999) as u32;
        self.auc_year = next;
        let months = months_for_era(self.era, self.auc_year);
        if let Some(m) = months.get(self.month_index) {
            self.selected_day = self.selected_day.clamp(1, m.days);
        }
    }

    pub fn jump_to_hodie(&mut self) {
        *self = Self::default();
    }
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

/// Option de dossier affichée dans les listes déroulantes (`pick_list`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderChoice {
    pub id: Option<String>,
    pub label: String,
}

impl FolderChoice {
    pub fn root() -> Self {
        Self {
            id: None,
            label: "— Sine scrinio (Radix) —".to_string(),
        }
    }

    pub fn list(folders: &[TextFolder]) -> Vec<Self> {
        let mut choices = Vec::with_capacity(folders.len() + 1);
        choices.push(Self::root());
        for f in folders {
            choices.push(Self {
                id: Some(f.id.clone()),
                label: f.name.clone(),
            });
        }
        choices
    }

    pub fn find_or_root(list: &[Self], folder_id: Option<&str>) -> Self {
        if let Some(fid) = folder_id {
            if let Some(found) = list.iter().find(|c| c.id.as_deref() == Some(fid)) {
                return found.clone();
            }
        }
        Self::root()
    }
}

impl fmt::Display for FolderChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.label)
    }
}

/// Élément actuellement saisi par le curseur pour un drag-and-drop dans `Index Textuum`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DragItem {
    Text(String),
    Folder(String),
}

/// Destination logique calculée lors d'un survol de drag-and-drop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DropTarget {
    TopLevelAt(usize),
    IntoFolderAt { folder_id: String, slot: usize },
    IntoFolderEnd(String),
    MergeFolderInto(String),
}

/// Zone d'interface survolée (permet de n'effacer la cible qu'en quittant la zone active).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HoverZone {
    TopSlot(usize),
    TopTextCard(String),
    FolderHeader(String),
    FolderEmpty(String),
    FolderSlot(String, usize),
    FolderTextCard(String, String),
    SidebarBottom,
}

/// État temps réel d'une opération de drag-and-drop dans la barre latérale.
#[derive(Debug, Clone, PartialEq)]
pub struct DragState {
    pub item: DragItem,
    pub origin: Option<iced::Point>,
    pub cursor: Option<iced::Point>,
    pub active: bool,
    pub hover_zone: Option<HoverZone>,
    pub hovered_target: Option<DropTarget>,
}

impl DragState {
    pub fn pending(item: DragItem) -> Self {
        Self {
            item,
            origin: None,
            cursor: None,
            active: false,
            hover_zone: None,
            hovered_target: None,
        }
    }
}

/// Sous-mode de la modale *Importare Textum*.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImportMode {
    #[default]
    RawText,
    JsonFile,
    ZipArchive,
    PhotoOcr,
}

/// Fenêtre modale active superposée à l'espace de travail.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum ActiveModal {
    None,
    Import {
        mode: ImportMode,
        title: String,
        author: String,
        source_lang: LanguageChoice,
        target_lang: LanguageChoice,
        folder_choice: FolderChoice,
        selected_json_path: Option<PathBuf>,
        json_detected_folder: Option<String>,
        json_detected_title: Option<String>,
        selected_zip_path: Option<PathBuf>,
        zip_preview: Vec<TextSummary>,
        zip_folder_by_id: BTreeMap<String, String>,
        zip_detected_folders: Vec<String>,
        overwrite_existing: bool,
        selected_image_paths: Vec<PathBuf>,
        api_key_override: String,
        error: Option<String>,
    },
    Export {
        selected_ids: Vec<String>,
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
        folder_choice: FolderChoice,
    },
    CreateFolder {
        name: String,
        selected_text_ids: Vec<String>,
        error: Option<String>,
    },
    EditFolder {
        folder_id: String,
        name: String,
        error: Option<String>,
    },
    ConfirmDeleteFolder {
        folder_id: String,
        name: String,
        text_count: usize,
    },
    MergeFolders {
        selected_folder_ids: Vec<String>,
        use_first_name: bool,
        custom_name: String,
        error: Option<String>,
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
    /// Modale *Renovatio Programmatis* (vérification GitHub Releases, téléchargement SHA-256 et lancement assisté).
    Update {
        checking: bool,
        downloading: bool,
        status_note: Option<String>,
        error: Option<String>,
    },
}
