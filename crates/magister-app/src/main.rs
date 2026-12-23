#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod state;
mod theme;
mod views;

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use iced::event;
use iced::keyboard;
use iced::mouse;
use iced::widget::{column, stack, text_editor};
use iced::{Element, Length, Point, Size, Subscription, Task, Theme};

use magister_core::gemini::{
    resolve_gemini_api_key, GeminiClient, GenerateTextRequest, ImagePayload, OcrImportRequest,
};
use magister_core::leitner::{compute_box_stats, LeitnerState};
use magister_core::roman_calendar::{
    build_month_days, resolve_today_date, to_roman_numeral, CalendarEra, SeasonalTheme,
};
use magister_core::text_ops::{adjusted_insert_index, create_document_from_raw, merge_documents};
use magister_core::{
    build_library_tree, export_texts_to_zip, import_texts_from_zip, inspect_text_archive,
    launch_update_installer, open_in_system, resolve_app_paths, AppStorageLayout,
    ArchiveConflictPolicy, ArchiveExportReport, DayId, DualStorage, ExerciseBank, ExerciseKind,
    InstallerLaunchOutcome, LibraryEntryId, RuntimeDataMode, StorageBackend, TextDocument,
    TextFolder, TextSummary, TopLevelEntry, UpdateClient, UpdateInfo, WeeklyPlannerState,
    APP_VERSION,
};

use crate::state::{
    ActiveModal, ActiveTab, DragItem, DragState, DropTarget, FolderChoice, HoverZone, ImportMode,
    LanguageChoice, QuizSession, RomanCalendarState,
};
use crate::theme::{
    ThemeMode, FONT_CARDO_BOLD_BYTES, FONT_CARDO_ITALIC_BYTES, FONT_CARDO_REGULAR_BYTES,
    FONT_OUTFIT_BYTES, LOGO_SIGILLUM_WINDOW_PNG_BYTES, SANS_REGULAR,
};
use crate::views::calendar::view_roman_calendar;
use crate::views::header::view_global_header;
use crate::views::home::{view_home, HomeViewProps};
use crate::views::modals::{view_active_modal, ModalViewProps};
use crate::views::planner::view_planner;
use crate::views::quiz::view_quiz;
use crate::views::reader::{view_reader, ReaderViewProps};
use crate::views::seasonal::{
    view_seasonal_bottom_border, view_seasonal_greeting_banner, view_seasonal_top_border,
};

fn main() -> iced::Result {
    let window_icon = iced::window::icon::from_file_data(LOGO_SIGILLUM_WINDOW_PNG_BYTES, None).ok();

    #[cfg_attr(not(target_os = "linux"), allow(unused_mut))]
    let mut window_settings = iced::window::Settings {
        size: Size::new(1380.0, 880.0),
        icon: window_icon,
        ..iced::window::Settings::default()
    };

    #[cfg(target_os = "linux")]
    {
        // Associe la fenêtre Wayland (`app_id`) et X11 (`WM_CLASS`) au lanceur `linguae-magister.desktop`
        // pour afficher l'icône de l'application dans le dock et le sélecteur de fenêtres.
        window_settings.platform_specific.application_id = "linguae-magister".to_string();
    }

    iced::application(
        "Linguae Magister — Schola Linguarum",
        MagisterApp::update,
        MagisterApp::view,
    )
    .theme(MagisterApp::theme)
    .subscription(MagisterApp::subscription)
    .font(FONT_CARDO_REGULAR_BYTES)
    .font(FONT_CARDO_BOLD_BYTES)
    .font(FONT_CARDO_ITALIC_BYTES)
    .font(FONT_OUTFIT_BYTES)
    .default_font(SANS_REGULAR)
    .window(window_settings)
    .run_with(MagisterApp::boot)
}

#[derive(Debug, Clone)]
pub enum Message {
    // Navigation & apparence
    SwitchTab(ActiveTab),
    ToggleTheme,
    ToggleSeasonalBanner,
    ToggleInterlinear,
    AdjustFontSize(f32),
    DismissError,
    DismissNotice,

    // Bibliothèque & lecture
    SelectText(String),
    ToggleFolderExpanded(String),

    // Drag-and-drop dans l'Index Textuum
    DragPointerDown(DragItem),
    DragCursorMoved(Point),
    DragHoverZone {
        zone: HoverZone,
        target: DropTarget,
    },
    DragLeaveZone(HoverZone),
    DragReleased,
    DragCancelled,

    // Gestion des modales
    CloseModal,
    OpenImportModal,
    OpenArchiveImportModal,
    OpenPhotoImportModal,
    OpenExportModal,
    OpenGenerateModal,
    OpenEditModal(String),
    OpenCreateFolderModal,
    OpenEditFolderModal(String),
    OpenDeleteFolderConfirm(String, String, usize),
    OpenMergeFoldersModal,
    OpenMergeModal,
    OpenDeleteConfirm(String, String),

    // Formulaire Importare Textum (Brut, JSON, Archive ZIP & Multi-Photos OCR)
    SetImportMode(ImportMode),
    ImportTitleChanged(String),
    ImportAuthorChanged(String),
    ImportSourceLangChanged(LanguageChoice),
    ImportTargetLangChanged(LanguageChoice),
    ImportFolderChoiceChanged(FolderChoice),
    ImportRawEditorAction(text_editor::Action),
    PickImportJsonFile,
    ImportJsonFilePicked(Option<PathBuf>),
    PickImportZipFile,
    ImportZipFilePicked(Option<PathBuf>),
    ImportZipOverwriteToggled(bool),
    PickImportPhotoFiles,
    ImportPhotoFilesPicked(Vec<PathBuf>),
    MoveOcrImageUp(usize),
    MoveOcrImageDown(usize),
    RemoveOcrImage(usize),
    OcrInstructionsEditorAction(text_editor::Action),
    SubmitImport,

    // Formulaire Exportare Textus (.zip)
    ToggleExportSelection(String, bool),
    ToggleExportFolder(String, bool),
    SelectAllExportTexts,
    ClearExportSelection,
    SelectOnlyCurrentExportText,
    SubmitExport,
    ExportDestinationPicked(Option<PathBuf>),
    ExportCompleted(Result<ArchiveExportReport, String>),

    // Formulaire Generare Novum (Gemini)
    GeneratePromptEditorAction(text_editor::Action),
    GenerateSourceLangChanged(LanguageChoice),
    GenerateTargetLangChanged(LanguageChoice),
    GenerateWithInterlinearToggled(bool),
    GenerateApiKeyChanged(String),
    SubmitGenerate,

    // Actions IA sur le texte courant
    RequestGlossCurrentText,
    RequestContinueCurrentText,
    AiDocumentCompleted(Result<TextDocument, String>),

    // Formulaire Emendare Textum
    EditTitleChanged(String),
    EditAuthorChanged(String),
    EditFolderChoiceChanged(FolderChoice),
    SubmitEditMeta,

    // Formulaires Scrinia (Créer, Renommer, Supprimer, Fusionner)
    CreateFolderNameChanged(String),
    ToggleCreateFolderText(String, bool),
    SubmitCreateFolder,
    EditFolderNameChanged(String),
    SubmitEditFolder,
    ConfirmDeleteFolder,
    ToggleMergeFolderSelection(String, bool),
    MoveMergeFolderUp(usize),
    MoveMergeFolderDown(usize),
    MergeFoldersUseFirstNameToggled(bool),
    MergeFoldersCustomNameChanged(String),
    SubmitMergeFolders,

    // Formulaire Fondere Textus
    ToggleMergeSelection(String, bool),
    MoveMergeItemUp(usize),
    MoveMergeItemDown(usize),
    MergeUseFirstMetaToggled(bool),
    MergeTitleChanged(String),
    MergeAuthorChanged(String),
    SubmitMerge,

    // Suppression
    ConfirmDeleteText,

    // Ordo Hebdomadalis (Planner)
    TogglePlannerDay(DayId),
    UpdatePlannerNote(DayId, String),
    ResetPlannerDefault,

    // Fasti Romani (Calendrier Romain)
    ChangeCalendarEra(CalendarEra),
    SelectCalendarMonth(usize),
    SelectCalendarDay(u8),
    AdjustCalendarYear(i32),
    JumpCalendarHodie,

    // Ludi Leitner (Déclinaisons & Conjugaisons)
    SelectQuizLanguage(ExerciseKind, String),
    AnswerQuiz(ExerciseKind, usize),
    NextQuizQuestion(ExerciseKind),
    ToggleQuizHint(ExerciseKind),
    RestartQuiz(ExerciseKind),

    // Renovatio Programmatis (Mises à jour assistées GitHub Releases)
    OpenUpdateModal,
    CheckForUpdatesNow,
    UpdateCheckCompleted {
        silent: bool,
        result: Result<Option<UpdateInfo>, String>,
    },
    StartAssistedUpdate,
    AssistedUpdateCompleted(Result<InstallerLaunchOutcome, String>),
    OpenReleaseWebPage,
    OpenUserDataDir,
}

pub struct MagisterApp {
    storage: Arc<DualStorage>,
    storage_layout: AppStorageLayout,
    exercise_bank: ExerciseBank,
    active_tab: ActiveTab,
    theme_mode: ThemeMode,

    // Lecteur interlinéaire
    folders: Vec<TextFolder>,
    expanded_folders: HashSet<String>,
    drag_state: Option<DragState>,
    texts: Vec<TextSummary>,
    selected_text: Option<TextDocument>,
    show_interlinear: bool,
    reading_font_size: f32,

    // Planificateur, Fasti Romani & Leitner SRS
    planner: WeeklyPlannerState,
    roman_calendar: RomanCalendarState,
    seasonal_theme: SeasonalTheme,
    show_seasonal_banner: bool,
    leitner_state: LeitnerState,
    declension_quiz: QuizSession,
    conjugation_quiz: QuizSession,

    // Modales & éditeurs
    modal: ActiveModal,
    raw_import_editor: text_editor::Content,
    ocr_instructions_editor: text_editor::Content,
    generate_prompt_editor: text_editor::Content,

    // Statut asynchrone & mises à jour
    is_busy: bool,
    busy_label: Option<String>,
    status_error: Option<String>,
    status_notice: Option<String>,
    session_api_key: Option<String>,
    available_update: Option<UpdateInfo>,
}

fn spawn_update_check_task(silent: bool) -> Task<Message> {
    Task::perform(
        async move {
            let client = UpdateClient::new_default().map_err(|e| e.to_string())?;
            client
                .check_for_update(APP_VERSION)
                .await
                .map_err(|e| e.to_string())
        },
        move |result| Message::UpdateCheckCompleted { silent, result },
    )
}

impl MagisterApp {
    fn boot() -> (Self, Task<Message>) {
        let layout = resolve_app_paths();
        let (app, _) = Self::boot_with_layout(layout, true);
        // Vérification silencieuse au démarrage en tâche de fond (aucune erreur affichée hors-ligne)
        (app, spawn_update_check_task(true))
    }

    #[cfg(test)]
    fn boot_in_dir(workspace_dir: PathBuf) -> (Self, Task<Message>) {
        let layout = AppStorageLayout::from_single_root(workspace_dir, RuntimeDataMode::DevWorkspace);
        Self::boot_with_layout(layout, false)
    }

    fn boot_with_layout(
        storage_layout: AppStorageLayout,
        include_embedded_corpus: bool,
    ) -> (Self, Task<Message>) {
        let storage_res = DualStorage::open_layout(&storage_layout);
        let (storage, startup_err) = match storage_res {
            Ok(s) => (Arc::new(s), None),
            Err(e) => {
                // Par ex. DatabaseNewerThanApp : basculer sur un dossier JSON temporaire en lecture sûre
                // tout en affichant immédiatement l'alerte à l'utilisateur sans toucher à database.db !
                let safe_fallback_dir = storage_layout.data_dir.join("safe_readonly_fallback");
                let fallback = DualStorage::open_with_backups(
                    storage_layout.data_dir.join("not_a_db_dir"),
                    &safe_fallback_dir,
                    None,
                )
                .expect("initialisation du fallback JSON de secours");
                let _ = std::fs::create_dir_all(storage_layout.data_dir.join("not_a_db_dir"));
                (Arc::new(fallback), Some(e.to_string()))
            }
        };

        if startup_err.is_none() {
            if include_embedded_corpus {
                let _ = storage.bootstrap_layout(&storage_layout);
            } else {
                let _ = storage.bootstrap(
                    storage_layout.legacy_seed_file.as_deref(),
                    storage_layout.scan_texts_dir.as_deref(),
                );
            }
        }

        let exercise_bank =
            ExerciseBank::load_embedded().expect("chargement des 900 exercices embarqués");

        let folders = storage.list_folders().unwrap_or_default();
        let texts = storage.list_texts().unwrap_or_default();
        let selected_text = texts
            .first()
            .and_then(|first| storage.get_text(&first.id).ok().flatten());

        let planner = storage.get_planner().unwrap_or_default();
        let leitner_state = storage.get_leitner_state().unwrap_or_default();

        let declension_quiz = QuizSession::start_round(
            ExerciseKind::Declension,
            "lat",
            &exercise_bank,
            &leitner_state,
        );
        let conjugation_quiz = QuizSession::start_round(
            ExerciseKind::Conjugation,
            "lat",
            &exercise_bank,
            &leitner_state,
        );

        let today = resolve_today_date();
        let app = Self {
            storage,
            storage_layout,
            exercise_bank,
            active_tab: ActiveTab::Home,
            theme_mode: ThemeMode::ParchmentLight,
            folders,
            expanded_folders: HashSet::new(),
            drag_state: None,
            texts,
            selected_text,
            show_interlinear: true,
            reading_font_size: 22.0,
            planner,
            roman_calendar: RomanCalendarState::for_date(today),
            seasonal_theme: SeasonalTheme::for_date(today),
            show_seasonal_banner: true,
            leitner_state,
            declension_quiz,
            conjugation_quiz,
            modal: ActiveModal::None,
            raw_import_editor: text_editor::Content::new(),
            ocr_instructions_editor: text_editor::Content::new(),
            generate_prompt_editor: text_editor::Content::new(),
            is_busy: false,
            busy_label: None,
            status_error: startup_err,
            status_notice: None,
            session_api_key: None,
            available_update: None,
        };

        (app, Task::none())
    }

    fn theme(&self) -> Theme {
        self.theme_mode.iced_theme()
    }

    fn subscription(&self) -> Subscription<Message> {
        if self.drag_state.is_some() {
            event::listen_with(|evt, _status, _window| match evt {
                iced::Event::Mouse(mouse::Event::CursorMoved { position }) => {
                    Some(Message::DragCursorMoved(position))
                }
                iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    Some(Message::DragReleased)
                }
                iced::Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                }) => Some(Message::DragCancelled),
                _ => None,
            })
        } else {
            Subscription::none()
        }
    }

    fn has_configured_api_key(&self) -> bool {
        self.session_api_key
            .as_deref()
            .is_some_and(|k| !k.trim().is_empty())
            || resolve_gemini_api_key(Some(&self.storage_layout.config_dir)).is_some()
    }

    fn persist_api_key_if_installed(&self, key: &str) {
        if self.storage_layout.mode == RuntimeDataMode::InstalledOsData {
            let env_file = self.storage_layout.config_dir.join(".env.local");
            if !env_file.exists() {
                let _ = std::fs::create_dir_all(&self.storage_layout.config_dir);
                let _ = std::fs::write(&env_file, format!("GEMINI_API_KEY={}\n", key.trim()));
            }
        }
    }

    fn build_gemini_client(&self) -> Result<GeminiClient, String> {
        if let Some(override_key) = self
            .session_api_key
            .as_deref()
            .map(str::trim)
            .filter(|k| !k.is_empty())
        {
            self.persist_api_key_if_installed(override_key);
            GeminiClient::with_api_key(override_key).map_err(|e| e.to_string())
        } else {
            GeminiClient::from_env_or_dir(Some(&self.storage_layout.config_dir))
                .map_err(|e| e.to_string())
        }
    }

    fn open_import_with_mode(&mut self, mode: ImportMode) {
        let sources = LanguageChoice::sources();
        let targets = LanguageChoice::targets();
        self.raw_import_editor = text_editor::Content::new();
        self.ocr_instructions_editor = text_editor::Content::new();
        self.modal = ActiveModal::Import {
            mode,
            title: String::new(),
            author: String::new(),
            source_lang: LanguageChoice::find_or_default(&sources, "lat"),
            target_lang: LanguageChoice::find_or_default(&targets, "fra"),
            folder_choice: FolderChoice::root(),
            selected_json_path: None,
            json_detected_folder: None,
            json_detected_title: None,
            selected_zip_path: None,
            zip_preview: Vec::new(),
            zip_folder_by_id: BTreeMap::new(),
            zip_detected_folders: Vec::new(),
            overwrite_existing: true,
            selected_image_paths: Vec::new(),
            api_key_override: self.session_api_key.clone().unwrap_or_default(),
            error: None,
        };
    }

    fn reload_library_selecting(&mut self, select_id: Option<&str>) {
        match self.storage.list_folders() {
            Ok(list) => self.folders = list,
            Err(e) => self.status_error = Some(e.to_string()),
        }
        match self.storage.list_texts() {
            Ok(list) => {
                self.texts = list;
                let target_id = select_id
                    .map(ToOwned::to_owned)
                    .or_else(|| self.selected_text.as_ref().map(|d| d.id.clone()))
                    .or_else(|| self.texts.first().map(|t| t.id.clone()));

                self.selected_text =
                    target_id.and_then(|id| self.storage.get_text(&id).ok().flatten());
            }
            Err(e) => {
                self.status_error = Some(e.to_string());
            }
        }
    }

    fn top_level_entry_ids(&self) -> Vec<LibraryEntryId> {
        build_library_tree(&self.folders, &self.texts)
            .into_iter()
            .map(|e| match e {
                TopLevelEntry::Folder { folder, .. } => LibraryEntryId::Folder(folder.id.clone()),
                TopLevelEntry::Text(t) => LibraryEntryId::Text(t.id.clone()),
            })
            .collect()
    }

    fn folder_text_ids(&self, folder_id: &str) -> Vec<String> {
        let mut children: Vec<&TextSummary> = self
            .texts
            .iter()
            .filter(|t| t.folder_id.as_deref() == Some(folder_id))
            .collect();
        children.sort_by(|a, b| (a.sort_order, a.id.as_str()).cmp(&(b.sort_order, b.id.as_str())));
        children.into_iter().map(|t| t.id.clone()).collect()
    }

    fn apply_drop(&mut self, item: DragItem, target: DropTarget) {
        let res: Result<(), String> = match (item, target) {
            (DragItem::Text(tid), DropTarget::TopLevelAt(slot)) => {
                let current_folder = self
                    .texts
                    .iter()
                    .find(|t| t.id == tid)
                    .and_then(|t| t.folder_id.clone());
                let is_root = current_folder
                    .as_deref()
                    .is_none_or(|fid| !self.folders.iter().any(|f| f.id == fid));

                if is_root {
                    let mut top_ids = self.top_level_entry_ids();
                    let needle = LibraryEntryId::Text(tid.clone());
                    if let Some(old_idx) = top_ids.iter().position(|e| e == &needle) {
                        if let Some(new_idx) =
                            adjusted_insert_index(old_idx, slot, top_ids.len())
                        {
                            let moved = top_ids.remove(old_idx);
                            top_ids.insert(new_idx, moved);
                            self.storage
                                .reorder_top_level(&top_ids)
                                .map_err(|e| e.to_string())
                        } else {
                            Ok(())
                        }
                    } else {
                        Ok(())
                    }
                } else {
                    self.storage
                        .move_text_to_folder(&tid, None, Some(slot))
                        .map_err(|e| e.to_string())
                }
            }
            (DragItem::Text(tid), DropTarget::IntoFolderAt { folder_id, slot }) => {
                let current_folder = self
                    .texts
                    .iter()
                    .find(|t| t.id == tid)
                    .and_then(|t| t.folder_id.clone());

                let op = if current_folder.as_deref() == Some(folder_id.as_str()) {
                    let mut ids = self.folder_text_ids(&folder_id);
                    if let Some(old_idx) = ids.iter().position(|id| id == &tid) {
                        if let Some(new_idx) = adjusted_insert_index(old_idx, slot, ids.len()) {
                            let moved = ids.remove(old_idx);
                            ids.insert(new_idx, moved);
                            self.storage
                                .reorder_folder_texts(&folder_id, &ids)
                                .map_err(|e| e.to_string())
                        } else {
                            Ok(())
                        }
                    } else {
                        Ok(())
                    }
                } else {
                    self.storage
                        .move_text_to_folder(&tid, Some(&folder_id), Some(slot))
                        .map_err(|e| e.to_string())
                };
                if op.is_ok() {
                    self.expanded_folders.insert(folder_id);
                }
                op
            }
            (DragItem::Text(tid), DropTarget::IntoFolderEnd(folder_id)) => {
                let current_folder = self
                    .texts
                    .iter()
                    .find(|t| t.id == tid)
                    .and_then(|t| t.folder_id.clone());
                let op = if current_folder.as_deref() == Some(folder_id.as_str()) {
                    Ok(())
                } else {
                    self.storage
                        .move_text_to_folder(&tid, Some(&folder_id), None)
                        .map_err(|e| e.to_string())
                };
                if op.is_ok() {
                    self.expanded_folders.insert(folder_id);
                }
                op
            }
            (DragItem::Folder(fid), DropTarget::TopLevelAt(slot)) => {
                let mut top_ids = self.top_level_entry_ids();
                let needle = LibraryEntryId::Folder(fid);
                if let Some(old_idx) = top_ids.iter().position(|e| e == &needle) {
                    if let Some(new_idx) = adjusted_insert_index(old_idx, slot, top_ids.len()) {
                        let moved = top_ids.remove(old_idx);
                        top_ids.insert(new_idx, moved);
                        self.storage
                            .reorder_top_level(&top_ids)
                            .map_err(|e| e.to_string())
                    } else {
                        Ok(())
                    }
                } else {
                    Ok(())
                }
            }
            (DragItem::Folder(fid), DropTarget::MergeFolderInto(target_fid)) => {
                if fid == target_fid {
                    Ok(())
                } else {
                    let op = self
                        .storage
                        .merge_folders(&[target_fid.clone(), fid], None)
                        .map_err(|e| e.to_string());
                    if op.is_ok() {
                        self.expanded_folders.insert(target_fid);
                    }
                    op.map(|_| ())
                }
            }
            (DragItem::Text(_), DropTarget::MergeFolderInto(_))
            | (DragItem::Folder(_), DropTarget::IntoFolderAt { .. })
            | (DragItem::Folder(_), DropTarget::IntoFolderEnd(_)) => Ok(()),
        };

        if let Err(err) = res {
            self.status_error = Some(err);
        } else {
            self.status_error = None;
        }
        self.reload_library_selecting(None);
    }

    fn is_valid_drop_target(&self, item: &DragItem, target: &DropTarget) -> bool {
        match (item, target) {
            (DragItem::Folder(fid), DropTarget::MergeFolderInto(tfid)) => fid != tfid,
            (DragItem::Folder(_), DropTarget::IntoFolderAt { .. })
            | (DragItem::Folder(_), DropTarget::IntoFolderEnd(_))
            | (DragItem::Text(_), DropTarget::MergeFolderInto(_)) => false,
            (DragItem::Folder(fid), DropTarget::TopLevelAt(slot)) => {
                let top_ids = self.top_level_entry_ids();
                let needle = LibraryEntryId::Folder(fid.clone());
                top_ids
                    .iter()
                    .position(|e| e == &needle)
                    .and_then(|old_idx| adjusted_insert_index(old_idx, *slot, top_ids.len()))
                    .is_some()
            }
            (DragItem::Text(tid), DropTarget::TopLevelAt(slot)) => {
                let current_folder = self
                    .texts
                    .iter()
                    .find(|t| t.id == *tid)
                    .and_then(|t| t.folder_id.as_deref());
                let is_root = current_folder
                    .is_none_or(|fid| !self.folders.iter().any(|f| f.id == fid));
                if !is_root {
                    return true;
                }
                let top_ids = self.top_level_entry_ids();
                let needle = LibraryEntryId::Text(tid.clone());
                top_ids
                    .iter()
                    .position(|e| e == &needle)
                    .and_then(|old_idx| adjusted_insert_index(old_idx, *slot, top_ids.len()))
                    .is_some()
            }
            (DragItem::Text(tid), DropTarget::IntoFolderAt { folder_id, slot }) => {
                let current_folder = self
                    .texts
                    .iter()
                    .find(|t| t.id == *tid)
                    .and_then(|t| t.folder_id.as_deref());
                if current_folder != Some(folder_id.as_str()) {
                    return true;
                }
                let ids = self.folder_text_ids(folder_id);
                ids.iter()
                    .position(|id| id == tid)
                    .and_then(|old_idx| adjusted_insert_index(old_idx, *slot, ids.len()))
                    .is_some()
            }
            (DragItem::Text(tid), DropTarget::IntoFolderEnd(folder_id)) => self
                .texts
                .iter()
                .find(|t| t.id == *tid)
                .is_some_and(|t| t.folder_id.as_deref() != Some(folder_id.as_str())),
        }
    }

    fn quiz_mut(&mut self, kind: ExerciseKind) -> &mut QuizSession {
        match kind {
            ExerciseKind::Declension => &mut self.declension_quiz,
            ExerciseKind::Conjugation => &mut self.conjugation_quiz,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SwitchTab(tab) => {
                self.drag_state = None;
                self.active_tab = tab;
                Task::none()
            }
            Message::ToggleTheme => {
                self.theme_mode = self.theme_mode.toggle();
                Task::none()
            }
            Message::ToggleSeasonalBanner => {
                self.show_seasonal_banner = !self.show_seasonal_banner;
                Task::none()
            }
            Message::ToggleInterlinear => {
                self.show_interlinear = !self.show_interlinear;
                Task::none()
            }
            Message::AdjustFontSize(delta) => {
                self.reading_font_size = (self.reading_font_size + delta).clamp(16.0, 36.0);
                Task::none()
            }
            Message::DismissError => {
                self.status_error = None;
                Task::none()
            }
            Message::DismissNotice => {
                self.status_notice = None;
                Task::none()
            }
            Message::SelectText(id) => {
                match self.storage.get_text(&id) {
                    Ok(Some(doc)) => {
                        self.selected_text = Some(doc);
                        self.status_error = None;
                    }
                    Ok(None) => {
                        self.status_error = Some(format!("Textus non inventus est ({id})"));
                    }
                    Err(e) => {
                        self.status_error = Some(e.to_string());
                    }
                }
                Task::none()
            }
            Message::ToggleFolderExpanded(fid) => {
                if !self.expanded_folders.remove(&fid) {
                    self.expanded_folders.insert(fid);
                }
                Task::none()
            }

            // --- Drag-and-Drop Handlers ---
            Message::DragPointerDown(item) => {
                self.drag_state = Some(DragState::pending(item));
                Task::none()
            }
            Message::DragCursorMoved(pos) => {
                if let Some(ds) = &mut self.drag_state {
                    let origin = *ds.origin.get_or_insert(pos);
                    ds.cursor = Some(pos);
                    if !ds.active {
                        let dx = pos.x - origin.x;
                        let dy = pos.y - origin.y;
                        if (dx * dx + dy * dy).sqrt() >= 5.0 {
                            ds.active = true;
                        }
                    }
                }
                Task::none()
            }
            Message::DragHoverZone { zone, target } => {
                let maybe_item = self
                    .drag_state
                    .as_ref()
                    .filter(|d| d.active)
                    .map(|d| d.item.clone());
                if let Some(item) = maybe_item {
                    let valid = self.is_valid_drop_target(&item, &target);
                    if let Some(ds) = &mut self.drag_state {
                        ds.hover_zone = Some(zone);
                        ds.hovered_target = valid.then_some(target);
                    }
                }
                Task::none()
            }
            Message::DragLeaveZone(zone) => {
                if let Some(ds) = &mut self.drag_state {
                    if ds.hover_zone.as_ref() == Some(&zone) {
                        ds.hover_zone = None;
                        ds.hovered_target = None;
                    }
                }
                Task::none()
            }
            Message::DragReleased => {
                let Some(drag) = self.drag_state.take() else {
                    return Task::none();
                };
                if !drag.active {
                    match drag.item {
                        DragItem::Text(id) => return self.update(Message::SelectText(id)),
                        DragItem::Folder(fid) => {
                            return self.update(Message::ToggleFolderExpanded(fid))
                        }
                    }
                }
                if let Some(target) = drag.hovered_target {
                    self.apply_drop(drag.item, target);
                }
                Task::none()
            }
            Message::DragCancelled => {
                self.drag_state = None;
                Task::none()
            }

            Message::CloseModal => {
                self.modal = ActiveModal::None;
                Task::none()
            }
            Message::OpenImportModal => {
                self.drag_state = None;
                self.open_import_with_mode(ImportMode::RawText);
                Task::none()
            }
            Message::OpenArchiveImportModal => {
                self.open_import_with_mode(ImportMode::ZipArchive);
                Task::none()
            }
            Message::OpenPhotoImportModal => {
                self.drag_state = None;
                self.open_import_with_mode(ImportMode::PhotoOcr);
                Task::none()
            }
            Message::OpenExportModal => {
                let all_ids: Vec<String> = self.texts.iter().map(|t| t.id.clone()).collect();
                self.modal = ActiveModal::Export {
                    selected_ids: all_ids,
                    error: None,
                };
                Task::none()
            }
            Message::OpenGenerateModal => {
                self.drag_state = None;
                let sources = LanguageChoice::sources();
                let targets = LanguageChoice::targets();
                self.generate_prompt_editor = text_editor::Content::new();
                self.modal = ActiveModal::Generate {
                    source_lang: LanguageChoice::find_or_default(&sources, "grc"),
                    target_lang: LanguageChoice::find_or_default(&targets, "lat"),
                    with_interlinear: true,
                    api_key_override: self.session_api_key.clone().unwrap_or_default(),
                    error: None,
                };
                Task::none()
            }
            Message::OpenEditModal(id) => {
                self.drag_state = None;
                if let Some(summary) = self.texts.iter().find(|t| t.id == id) {
                    let choices = FolderChoice::list(&self.folders);
                    let folder_choice =
                        FolderChoice::find_or_root(&choices, summary.folder_id.as_deref());
                    self.modal = ActiveModal::EditMeta {
                        text_id: id,
                        title: summary.title.clone(),
                        author: summary.author.clone(),
                        folder_choice,
                    };
                }
                Task::none()
            }
            Message::OpenCreateFolderModal => {
                self.drag_state = None;
                self.modal = ActiveModal::CreateFolder {
                    name: String::new(),
                    selected_text_ids: Vec::new(),
                    error: None,
                };
                Task::none()
            }
            Message::OpenEditFolderModal(folder_id) => {
                self.drag_state = None;
                if let Some(f) = self.folders.iter().find(|f| f.id == folder_id) {
                    self.modal = ActiveModal::EditFolder {
                        folder_id,
                        name: f.name.clone(),
                        error: None,
                    };
                }
                Task::none()
            }
            Message::OpenDeleteFolderConfirm(folder_id, name, text_count) => {
                self.drag_state = None;
                self.modal = ActiveModal::ConfirmDeleteFolder {
                    folder_id,
                    name,
                    text_count,
                };
                Task::none()
            }
            Message::OpenMergeFoldersModal => {
                self.drag_state = None;
                self.modal = ActiveModal::MergeFolders {
                    selected_folder_ids: Vec::new(),
                    use_first_name: true,
                    custom_name: String::new(),
                    error: None,
                };
                Task::none()
            }
            Message::OpenMergeModal => {
                self.drag_state = None;
                self.modal = ActiveModal::Merge {
                    selected_ids: Vec::new(),
                    use_first_meta: true,
                    custom_title: String::new(),
                    custom_author: String::new(),
                    error: None,
                };
                Task::none()
            }
            Message::OpenDeleteConfirm(text_id, title) => {
                self.drag_state = None;
                self.modal = ActiveModal::ConfirmDelete { text_id, title };
                Task::none()
            }

            // --- Import Modal Handlers ---
            Message::SetImportMode(new_mode) => {
                if let ActiveModal::Import { mode, error, .. } = &mut self.modal {
                    *mode = new_mode;
                    *error = None;
                }
                Task::none()
            }
            Message::ImportTitleChanged(val) => {
                if let ActiveModal::Import { title, .. } = &mut self.modal {
                    *title = val;
                }
                Task::none()
            }
            Message::ImportAuthorChanged(val) => {
                if let ActiveModal::Import { author, .. } = &mut self.modal {
                    *author = val;
                }
                Task::none()
            }
            Message::ImportSourceLangChanged(choice) => {
                if let ActiveModal::Import { source_lang, .. } = &mut self.modal {
                    *source_lang = choice;
                }
                Task::none()
            }
            Message::ImportTargetLangChanged(choice) => {
                if let ActiveModal::Import { target_lang, .. } = &mut self.modal {
                    *target_lang = choice;
                }
                Task::none()
            }
            Message::ImportFolderChoiceChanged(choice) => {
                if let ActiveModal::Import { folder_choice, .. } = &mut self.modal {
                    *folder_choice = choice;
                }
                Task::none()
            }
            Message::ImportRawEditorAction(action) => {
                self.raw_import_editor.perform(action);
                Task::none()
            }
            Message::OcrInstructionsEditorAction(action) => {
                self.ocr_instructions_editor.perform(action);
                Task::none()
            }
            Message::PickImportJsonFile => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .add_filter("Linguae Magister JSON", &["json"])
                        .pick_file()
                        .await
                        .map(|handle| handle.path().to_path_buf())
                },
                Message::ImportJsonFilePicked,
            ),
            Message::ImportJsonFilePicked(maybe_path) => {
                if let ActiveModal::Import {
                    selected_json_path,
                    json_detected_folder,
                    json_detected_title,
                    error,
                    ..
                } = &mut self.modal
                {
                    if let Some(p) = maybe_path {
                        let parsed = std::fs::read_to_string(&p)
                            .ok()
                            .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok());
                        *json_detected_folder = parsed.as_ref().and_then(|v| {
                            v.get("folder")
                                .or_else(|| v.get("folderName"))
                                .or_else(|| v.get("dossier"))
                                .and_then(|f| f.as_str())
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(ToOwned::to_owned)
                        });
                        *json_detected_title = parsed.as_ref().and_then(|v| {
                            v.get("title")
                                .and_then(|t| t.as_str())
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(ToOwned::to_owned)
                        });
                        *selected_json_path = Some(p);
                        *error = None;
                    }
                }
                Task::none()
            }
            Message::PickImportZipFile => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .add_filter("Archivum Linguae Magister (.zip)", &["zip"])
                        .pick_file()
                        .await
                        .map(|handle| handle.path().to_path_buf())
                },
                Message::ImportZipFilePicked,
            ),
            Message::ImportZipFilePicked(maybe_path) => {
                if let ActiveModal::Import {
                    selected_zip_path,
                    zip_preview,
                    zip_folder_by_id,
                    zip_detected_folders,
                    error,
                    ..
                } = &mut self.modal
                {
                    if let Some(p) = maybe_path {
                        match inspect_text_archive(&p) {
                            Ok(inspection) => {
                                *selected_zip_path = Some(p);
                                *zip_preview = inspection.summaries;
                                *zip_folder_by_id = inspection.folder_by_id;
                                *zip_detected_folders = inspection.detected_folders;
                                *error = None;
                            }
                            Err(e) => {
                                *selected_zip_path = Some(p);
                                zip_preview.clear();
                                zip_folder_by_id.clear();
                                zip_detected_folders.clear();
                                *error = Some(e.to_string());
                            }
                        }
                    }
                }
                Task::none()
            }
            Message::ImportZipOverwriteToggled(val) => {
                if let ActiveModal::Import {
                    overwrite_existing, ..
                } = &mut self.modal
                {
                    *overwrite_existing = val;
                }
                Task::none()
            }
            Message::PickImportPhotoFiles => Task::perform(
                async {
                    rfd::AsyncFileDialog::new()
                        .add_filter("Imagines Paginarum", &["png", "jpg", "jpeg", "webp"])
                        .pick_files()
                        .await
                        .unwrap_or_default()
                        .into_iter()
                        .map(|h| h.path().to_path_buf())
                        .collect()
                },
                Message::ImportPhotoFilesPicked,
            ),
            Message::ImportPhotoFilesPicked(paths) => {
                if let ActiveModal::Import {
                    selected_image_paths,
                    error,
                    ..
                } = &mut self.modal
                {
                    for p in paths {
                        if !selected_image_paths.contains(&p) {
                            selected_image_paths.push(p);
                        }
                    }
                    if !selected_image_paths.is_empty() {
                        *error = None;
                    }
                }
                Task::none()
            }
            Message::MoveOcrImageUp(idx) => {
                if let ActiveModal::Import {
                    selected_image_paths,
                    ..
                } = &mut self.modal
                {
                    if idx > 0 && idx < selected_image_paths.len() {
                        selected_image_paths.swap(idx, idx - 1);
                    }
                }
                Task::none()
            }
            Message::MoveOcrImageDown(idx) => {
                if let ActiveModal::Import {
                    selected_image_paths,
                    ..
                } = &mut self.modal
                {
                    if idx + 1 < selected_image_paths.len() {
                        selected_image_paths.swap(idx, idx + 1);
                    }
                }
                Task::none()
            }
            Message::RemoveOcrImage(idx) => {
                if let ActiveModal::Import {
                    selected_image_paths,
                    ..
                } = &mut self.modal
                {
                    if idx < selected_image_paths.len() {
                        selected_image_paths.remove(idx);
                    }
                }
                Task::none()
            }
            Message::SubmitImport => {
                let current_mode = match &self.modal {
                    ActiveModal::Import { mode, .. } => *mode,
                    _ => return Task::none(),
                };

                match current_mode {
                    ImportMode::RawText => {
                        let ActiveModal::Import {
                            title,
                            author,
                            source_lang,
                            target_lang,
                            folder_choice,
                            error,
                            ..
                        } = &mut self.modal
                        else {
                            return Task::none();
                        };
                        let raw_text = self.raw_import_editor.text();
                        if title.trim().is_empty() || raw_text.trim().is_empty() {
                            *error =
                                Some("Titulus et contenta textus complenda sunt.".to_string());
                            return Task::none();
                        }
                        match create_document_from_raw(
                            title.trim(),
                            author.trim(),
                            source_lang.code,
                            target_lang.code,
                            &raw_text,
                        ) {
                            Ok(mut doc) => {
                                doc.folder_id = folder_choice.id.clone();
                                let expand_fid = doc.folder_id.clone();
                                if let Err(e) = self.storage.save_text(&doc) {
                                    *error = Some(e.to_string());
                                } else {
                                    let new_id = doc.id.clone();
                                    if let Some(fid) = expand_fid {
                                        self.expanded_folders.insert(fid);
                                    }
                                    self.modal = ActiveModal::None;
                                    self.reload_library_selecting(Some(&new_id));
                                }
                            }
                            Err(e) => *error = Some(e.to_string()),
                        }
                        Task::none()
                    }
                    ImportMode::JsonFile => {
                        let ActiveModal::Import {
                            selected_json_path,
                            folder_choice,
                            error,
                            ..
                        } = &mut self.modal
                        else {
                            return Task::none();
                        };
                        let Some(path) = selected_json_path.clone() else {
                            *error = Some("Fasciculus JSON deligendus est.".to_string());
                            return Task::none();
                        };
                        let fallback_folder_id = folder_choice.id.clone();
                        match std::fs::read_to_string(&path)
                            .map_err(|e| e.to_string())
                            .and_then(|raw| {
                                serde_json::from_str::<TextDocument>(&raw)
                                    .map_err(|e| format!("Tabula JSON invalida : {e}"))
                            }) {
                            Ok(mut doc) => {
                                let stem = path.file_stem().and_then(|s| s.to_str());
                                doc.normalize(stem);
                                if doc.content.is_empty() {
                                    *error =
                                        Some("Tabula JSON invalida : deest 'content'.".to_string());
                                    return Task::none();
                                }
                                if doc.folder.is_none() && doc.folder_id.is_none() {
                                    doc.folder_id = fallback_folder_id;
                                }
                                match self.storage.import_text_document(&doc) {
                                    Ok(saved) => {
                                        let new_id = saved.id.clone();
                                        if let Some(fid) = saved.folder_id {
                                            self.expanded_folders.insert(fid);
                                        }
                                        self.modal = ActiveModal::None;
                                        self.reload_library_selecting(Some(&new_id));
                                    }
                                    Err(e) => *error = Some(e.to_string()),
                                }
                            }
                            Err(msg) => *error = Some(msg),
                        }
                        Task::none()
                    }
                    ImportMode::ZipArchive => {
                        let (maybe_path, overwrite) = match &self.modal {
                            ActiveModal::Import {
                                selected_zip_path,
                                overwrite_existing,
                                ..
                            } => (selected_zip_path.clone(), *overwrite_existing),
                            _ => return Task::none(),
                        };
                        let Some(path) = maybe_path else {
                            if let ActiveModal::Import { error, .. } = &mut self.modal {
                                *error = Some("Archivum ZIP deligendum est.".to_string());
                            }
                            return Task::none();
                        };
                        let policy = if overwrite {
                            ArchiveConflictPolicy::Overwrite
                        } else {
                            ArchiveConflictPolicy::SkipExisting
                        };
                        match import_texts_from_zip(&*self.storage, &path, policy) {
                            Ok(report) => {
                                let first_id = report.imported_ids.first().cloned();
                                let folder_suffix = if report.created_folders > 0 {
                                    format!(", {} nova scrinia", report.created_folders)
                                } else {
                                    String::new()
                                };
                                self.modal = ActiveModal::None;
                                self.status_error = None;
                                self.status_notice = Some(format!(
                                    "✓ Archivum importatum : {} novi, {} renovati, {} praeteriti{folder_suffix}.",
                                    report.imported_new, report.overwritten, report.skipped_existing
                                ));
                                self.reload_library_selecting(first_id.as_deref());
                                // Déplier automatiquement les dossiers recevant les textes importés
                                for imported_id in &report.imported_ids {
                                    if let Some(fid) = self
                                        .texts
                                        .iter()
                                        .find(|t| &t.id == imported_id)
                                        .and_then(|t| t.folder_id.clone())
                                    {
                                        self.expanded_folders.insert(fid);
                                    }
                                }
                            }
                            Err(e) => {
                                if let ActiveModal::Import { error, .. } = &mut self.modal {
                                    *error = Some(e.to_string());
                                }
                            }
                        }
                        Task::none()
                    }
                    ImportMode::PhotoOcr => {
                        let (img_paths, src_code, tgt_code, chosen_folder_id) = match &mut self.modal {
                            ActiveModal::Import {
                                selected_image_paths,
                                source_lang,
                                target_lang,
                                folder_choice,
                                error,
                                ..
                            } => {
                                if selected_image_paths.is_empty() {
                                    *error = Some("Una vel plures imagines eligendae sunt.".to_string());
                                    return Task::none();
                                }
                                (
                                    selected_image_paths.clone(),
                                    source_lang.code.to_string(),
                                    target_lang.code.to_string(),
                                    folder_choice.id.clone(),
                                )
                            }
                            _ => return Task::none(),
                        };

                        let client = match self.build_gemini_client() {
                            Ok(c) => c,
                            Err(err_msg) => {
                                if let ActiveModal::Import { error, .. } = &mut self.modal {
                                    *error = Some(err_msg);
                                }
                                return Task::none();
                            }
                        };

                        let mut payloads = Vec::with_capacity(img_paths.len());
                        for p in &img_paths {
                            match ImagePayload::from_path(p) {
                                Ok(pl) => payloads.push(pl),
                                Err(e) => {
                                    if let ActiveModal::Import { error, .. } = &mut self.modal {
                                        *error = Some(e.to_string());
                                    }
                                    return Task::none();
                                }
                            }
                        }

                        let custom_inst = {
                            let raw = self.ocr_instructions_editor.text();
                            let trimmed = raw.trim().to_string();
                            (!trimmed.is_empty()).then_some(trimmed)
                        };

                        self.is_busy = true;
                        self.busy_label =
                            Some("Imagines leguntur et glossae adduntur...".to_string());
                        let storage = Arc::clone(&self.storage);
                        let req = OcrImportRequest {
                            images: payloads,
                            source_language: src_code,
                            target_language: tgt_code,
                            custom_instructions: custom_inst,
                        };

                        Task::perform(
                            async move {
                                let mut doc = client
                                    .import_text_from_images(&req)
                                    .await
                                    .map_err(|e| e.to_string())?;
                                doc.folder_id = chosen_folder_id;
                                storage.save_text(&doc).map_err(|e| e.to_string())?;
                                Ok(doc)
                            },
                            Message::AiDocumentCompleted,
                        )
                    }
                }
            }

            // --- Export Modal Handlers ---
            Message::ToggleExportSelection(id, checked) => {
                if let ActiveModal::Export {
                    selected_ids,
                    error,
                } = &mut self.modal
                {
                    if checked {
                        if !selected_ids.contains(&id) {
                            selected_ids.push(id);
                        }
                        *error = None;
                    } else {
                        selected_ids.retain(|x| x != &id);
                    }
                }
                Task::none()
            }
            Message::ToggleExportFolder(folder_id, checked) => {
                let folder_ids = self.folder_text_ids(&folder_id);
                if let ActiveModal::Export {
                    selected_ids,
                    error,
                } = &mut self.modal
                {
                    if checked {
                        for tid in folder_ids {
                            if !selected_ids.contains(&tid) {
                                selected_ids.push(tid);
                            }
                        }
                        *error = None;
                    } else {
                        selected_ids.retain(|x| !folder_ids.contains(x));
                    }
                }
                Task::none()
            }
            Message::SelectAllExportTexts => {
                let all_ids: Vec<String> = self.texts.iter().map(|t| t.id.clone()).collect();
                if let ActiveModal::Export {
                    selected_ids,
                    error,
                } = &mut self.modal
                {
                    *selected_ids = all_ids;
                    *error = None;
                }
                Task::none()
            }
            Message::ClearExportSelection => {
                if let ActiveModal::Export { selected_ids, .. } = &mut self.modal {
                    selected_ids.clear();
                }
                Task::none()
            }
            Message::SelectOnlyCurrentExportText => {
                if let Some(cur_id) = self.selected_text.as_ref().map(|d| d.id.clone()) {
                    if let ActiveModal::Export {
                        selected_ids,
                        error,
                    } = &mut self.modal
                    {
                        *selected_ids = vec![cur_id];
                        *error = None;
                    }
                }
                Task::none()
            }
            Message::SubmitExport => {
                let ids = match &mut self.modal {
                    ActiveModal::Export {
                        selected_ids,
                        error,
                    } => {
                        if selected_ids.is_empty() {
                            *error = Some("Nullus textus ad exportandum selectus est.".to_string());
                            return Task::none();
                        }
                        selected_ids.clone()
                    }
                    _ => return Task::none(),
                };

                let suggested_filename = if ids.len() == self.texts.len() {
                    "linguae-magister-bibliotheca.zip".to_string()
                } else {
                    format!("linguae-magister-textus-{}.zip", ids.len())
                };

                Task::perform(
                    async move {
                        rfd::AsyncFileDialog::new()
                            .set_file_name(&suggested_filename)
                            .add_filter("Archivum Linguae Magister (.zip)", &["zip"])
                            .save_file()
                            .await
                            .map(|handle| handle.path().to_path_buf())
                    },
                    Message::ExportDestinationPicked,
                )
            }
            Message::ExportDestinationPicked(maybe_dest) => {
                let Some(dest_path) = maybe_dest else {
                    return Task::none();
                };
                let ids = match &self.modal {
                    ActiveModal::Export { selected_ids, .. } => selected_ids.clone(),
                    _ => return Task::none(),
                };
                self.is_busy = true;
                self.busy_label = Some("Archivum ZIP exportatur...".to_string());
                let storage = Arc::clone(&self.storage);
                Task::perform(
                    async move {
                        export_texts_to_zip(&*storage, &ids, &dest_path).map_err(|e| e.to_string())
                    },
                    Message::ExportCompleted,
                )
            }
            Message::ExportCompleted(res) => {
                self.is_busy = false;
                self.busy_label = None;
                match res {
                    Ok(report) => {
                        self.modal = ActiveModal::None;
                        self.status_error = None;
                        self.status_notice = Some(format!(
                            "✓ {} textus in archivum '{}' exportati sunt.",
                            report.exported_count,
                            report.archive_path.display()
                        ));
                    }
                    Err(err_msg) => {
                        if let ActiveModal::Export { error, .. } = &mut self.modal {
                            *error = Some(err_msg);
                        } else {
                            self.status_error = Some(err_msg);
                        }
                    }
                }
                Task::none()
            }

            // --- Generate Modal & AI Handlers ---
            Message::GeneratePromptEditorAction(action) => {
                self.generate_prompt_editor.perform(action);
                Task::none()
            }
            Message::GenerateSourceLangChanged(c) => {
                if let ActiveModal::Generate { source_lang, .. } = &mut self.modal {
                    *source_lang = c;
                }
                Task::none()
            }
            Message::GenerateTargetLangChanged(c) => {
                if let ActiveModal::Generate { target_lang, .. } = &mut self.modal {
                    *target_lang = c;
                }
                Task::none()
            }
            Message::GenerateWithInterlinearToggled(val) => {
                if let ActiveModal::Generate {
                    with_interlinear, ..
                } = &mut self.modal
                {
                    *with_interlinear = val;
                }
                Task::none()
            }
            Message::GenerateApiKeyChanged(val) => {
                match &mut self.modal {
                    ActiveModal::Generate {
                        api_key_override, ..
                    }
                    | ActiveModal::Import {
                        api_key_override, ..
                    } => {
                        *api_key_override = val.clone();
                    }
                    _ => {}
                }
                if !val.trim().is_empty() {
                    self.session_api_key = Some(val);
                }
                Task::none()
            }
            Message::SubmitGenerate => {
                let prompt_text = self.generate_prompt_editor.text();
                let (src_code, tgt_code, with_inter) = match &mut self.modal {
                    ActiveModal::Generate {
                        source_lang,
                        target_lang,
                        with_interlinear,
                        error,
                        ..
                    } => {
                        if prompt_text.trim().is_empty() {
                            *error = Some("Argumentum textus desiderati deest.".to_string());
                            return Task::none();
                        }
                        (source_lang.code, target_lang.code, *with_interlinear)
                    }
                    _ => return Task::none(),
                };

                let client = match self.build_gemini_client() {
                    Ok(c) => c,
                    Err(err_msg) => {
                        if let ActiveModal::Generate { error, .. } = &mut self.modal {
                            *error = Some(err_msg);
                        }
                        return Task::none();
                    }
                };

                self.is_busy = true;
                self.busy_label = Some("Generatio textus in cursu...".to_string());
                let storage = Arc::clone(&self.storage);
                let req = GenerateTextRequest {
                    prompt: prompt_text,
                    source_language: src_code.to_string(),
                    target_language: tgt_code.to_string(),
                    with_interlinear: with_inter,
                };

                Task::perform(
                    async move {
                        let doc = client
                            .generate_text(&req)
                            .await
                            .map_err(|e| e.to_string())?;
                        storage.save_text(&doc).map_err(|e| e.to_string())?;
                        Ok(doc)
                    },
                    Message::AiDocumentCompleted,
                )
            }
            Message::RequestGlossCurrentText => {
                let Some(current_doc) = self.selected_text.clone() else {
                    return Task::none();
                };
                let client = match self.build_gemini_client() {
                    Ok(c) => c,
                    Err(err_msg) => {
                        self.status_error = Some(err_msg);
                        return Task::none();
                    }
                };

                self.is_busy = true;
                self.busy_label = Some("Glossarium agit...".to_string());
                let storage = Arc::clone(&self.storage);

                Task::perform(
                    async move {
                        let glossed = client
                            .generate_glosses_for_document(&current_doc, None)
                            .await
                            .map_err(|e| e.to_string())?;
                        storage.save_text(&glossed).map_err(|e| e.to_string())?;
                        Ok(glossed)
                    },
                    Message::AiDocumentCompleted,
                )
            }
            Message::RequestContinueCurrentText => {
                let Some(current_doc) = self.selected_text.clone() else {
                    return Task::none();
                };
                let client = match self.build_gemini_client() {
                    Ok(c) => c,
                    Err(err_msg) => {
                        self.status_error = Some(err_msg);
                        return Task::none();
                    }
                };

                self.is_busy = true;
                self.busy_label = Some("Sequentia generantur...".to_string());
                let storage = Arc::clone(&self.storage);

                Task::perform(
                    async move {
                        let continued = client
                            .continue_text(&current_doc)
                            .await
                            .map_err(|e| e.to_string())?;
                        storage.save_text(&continued).map_err(|e| e.to_string())?;
                        Ok(continued)
                    },
                    Message::AiDocumentCompleted,
                )
            }
            Message::AiDocumentCompleted(res) => {
                self.is_busy = false;
                self.busy_label = None;
                match res {
                    Ok(doc) => {
                        let id = doc.id.clone();
                        if let Some(fid) = doc.folder_id {
                            self.expanded_folders.insert(fid);
                        }
                        self.modal = ActiveModal::None;
                        self.status_error = None;
                        self.reload_library_selecting(Some(&id));
                    }
                    Err(err) => match &mut self.modal {
                        ActiveModal::Generate { error, .. } | ActiveModal::Import { error, .. } => {
                            *error = Some(err);
                        }
                        _ => {
                            self.status_error = Some(err);
                        }
                    },
                }
                Task::none()
            }

            // --- Edit Meta Handlers ---
            Message::EditTitleChanged(val) => {
                if let ActiveModal::EditMeta { title, .. } = &mut self.modal {
                    *title = val;
                }
                Task::none()
            }
            Message::EditAuthorChanged(val) => {
                if let ActiveModal::EditMeta { author, .. } = &mut self.modal {
                    *author = val;
                }
                Task::none()
            }
            Message::EditFolderChoiceChanged(choice) => {
                if let ActiveModal::EditMeta { folder_choice, .. } = &mut self.modal {
                    *folder_choice = choice;
                }
                Task::none()
            }
            Message::SubmitEditMeta => {
                if let ActiveModal::EditMeta {
                    text_id,
                    title,
                    author,
                    folder_choice,
                } = &self.modal
                {
                    if title.trim().is_empty() {
                        return Task::none();
                    }
                    let id = text_id.clone();
                    let target_folder = folder_choice.id.clone();
                    let prev_folder = self
                        .texts
                        .iter()
                        .find(|t| t.id == id)
                        .and_then(|t| t.folder_id.clone());

                    match self
                        .storage
                        .update_text_meta(&id, Some(title), Some(author))
                    {
                        Ok(_) => {
                            if prev_folder != target_folder {
                                if let Err(e) = self.storage.move_text_to_folder(
                                    &id,
                                    target_folder.as_deref(),
                                    None,
                                ) {
                                    self.status_error = Some(e.to_string());
                                    return Task::none();
                                }
                                if let Some(fid) = target_folder {
                                    self.expanded_folders.insert(fid);
                                }
                            }
                            self.modal = ActiveModal::None;
                            self.reload_library_selecting(Some(&id));
                        }
                        Err(e) => self.status_error = Some(e.to_string()),
                    }
                }
                Task::none()
            }

            // --- Scrinia (Folder) CRUD & Merge Handlers ---
            Message::CreateFolderNameChanged(val) => {
                if let ActiveModal::CreateFolder { name, error, .. } = &mut self.modal {
                    *name = val;
                    *error = None;
                }
                Task::none()
            }
            Message::ToggleCreateFolderText(tid, checked) => {
                if let ActiveModal::CreateFolder {
                    selected_text_ids, ..
                } = &mut self.modal
                {
                    if checked {
                        if !selected_text_ids.contains(&tid) {
                            selected_text_ids.push(tid);
                        }
                    } else {
                        selected_text_ids.retain(|x| x != &tid);
                    }
                }
                Task::none()
            }
            Message::SubmitCreateFolder => {
                let (name, text_ids) = match &mut self.modal {
                    ActiveModal::CreateFolder {
                        name,
                        selected_text_ids,
                        error,
                    } => {
                        if name.trim().is_empty() {
                            *error = Some("Nomen scrinii vacuum esse non potest.".to_string());
                            return Task::none();
                        }
                        (name.trim().to_string(), selected_text_ids.clone())
                    }
                    _ => return Task::none(),
                };
                match self.storage.create_folder(&name) {
                    Ok(folder) => {
                        for tid in &text_ids {
                            if let Err(e) =
                                self.storage.move_text_to_folder(tid, Some(&folder.id), None)
                            {
                                self.status_error = Some(e.to_string());
                            }
                        }
                        self.expanded_folders.insert(folder.id);
                        self.modal = ActiveModal::None;
                        self.reload_library_selecting(None);
                    }
                    Err(e) => {
                        if let ActiveModal::CreateFolder { error, .. } = &mut self.modal {
                            *error = Some(e.to_string());
                        }
                    }
                }
                Task::none()
            }
            Message::EditFolderNameChanged(val) => {
                if let ActiveModal::EditFolder { name, error, .. } = &mut self.modal {
                    *name = val;
                    *error = None;
                }
                Task::none()
            }
            Message::SubmitEditFolder => {
                let (fid, new_name) = match &mut self.modal {
                    ActiveModal::EditFolder {
                        folder_id,
                        name,
                        error,
                    } => {
                        if name.trim().is_empty() {
                            *error = Some("Nomen scrinii vacuum esse non potest.".to_string());
                            return Task::none();
                        }
                        (folder_id.clone(), name.trim().to_string())
                    }
                    _ => return Task::none(),
                };
                match self.storage.rename_folder(&fid, &new_name) {
                    Ok(_) => {
                        self.modal = ActiveModal::None;
                        self.reload_library_selecting(None);
                    }
                    Err(e) => {
                        if let ActiveModal::EditFolder { error, .. } = &mut self.modal {
                            *error = Some(e.to_string());
                        }
                    }
                }
                Task::none()
            }
            Message::ConfirmDeleteFolder => {
                if let ActiveModal::ConfirmDeleteFolder { folder_id, .. } = &self.modal {
                    let fid = folder_id.clone();
                    match self.storage.delete_folder(&fid) {
                        Ok(_) => {
                            self.expanded_folders.remove(&fid);
                            self.modal = ActiveModal::None;
                            self.reload_library_selecting(None);
                        }
                        Err(e) => self.status_error = Some(e.to_string()),
                    }
                }
                Task::none()
            }
            Message::ToggleMergeFolderSelection(fid, checked) => {
                if let ActiveModal::MergeFolders {
                    selected_folder_ids,
                    error,
                    ..
                } = &mut self.modal
                {
                    if checked {
                        if !selected_folder_ids.contains(&fid) {
                            selected_folder_ids.push(fid);
                        }
                    } else {
                        selected_folder_ids.retain(|x| x != &fid);
                    }
                    *error = None;
                }
                Task::none()
            }
            Message::MoveMergeFolderUp(idx) => {
                if let ActiveModal::MergeFolders {
                    selected_folder_ids,
                    ..
                } = &mut self.modal
                {
                    if idx > 0 && idx < selected_folder_ids.len() {
                        selected_folder_ids.swap(idx, idx - 1);
                    }
                }
                Task::none()
            }
            Message::MoveMergeFolderDown(idx) => {
                if let ActiveModal::MergeFolders {
                    selected_folder_ids,
                    ..
                } = &mut self.modal
                {
                    if idx + 1 < selected_folder_ids.len() {
                        selected_folder_ids.swap(idx, idx + 1);
                    }
                }
                Task::none()
            }
            Message::MergeFoldersUseFirstNameToggled(val) => {
                if let ActiveModal::MergeFolders {
                    use_first_name,
                    error,
                    ..
                } = &mut self.modal
                {
                    *use_first_name = val;
                    *error = None;
                }
                Task::none()
            }
            Message::MergeFoldersCustomNameChanged(val) => {
                if let ActiveModal::MergeFolders {
                    custom_name, error, ..
                } = &mut self.modal
                {
                    *custom_name = val;
                    *error = None;
                }
                Task::none()
            }
            Message::SubmitMergeFolders => {
                let (ids, use_first, custom_name) = match &self.modal {
                    ActiveModal::MergeFolders {
                        selected_folder_ids,
                        use_first_name,
                        custom_name,
                        ..
                    } => (
                        selected_folder_ids.clone(),
                        *use_first_name,
                        (!use_first_name).then(|| custom_name.clone()),
                    ),
                    _ => return Task::none(),
                };
                if !use_first
                    && custom_name
                        .as_deref()
                        .is_none_or(|s| s.trim().is_empty())
                {
                    if let ActiveModal::MergeFolders { error, .. } = &mut self.modal {
                        *error = Some("Nomen scrinii novi deest.".to_string());
                    }
                    return Task::none();
                }
                match self.storage.merge_folders(&ids, custom_name.as_deref()) {
                    Ok(merged) => {
                        for removed_id in ids.iter().skip(1) {
                            self.expanded_folders.remove(removed_id);
                        }
                        self.expanded_folders.insert(merged.id);
                        self.modal = ActiveModal::None;
                        self.reload_library_selecting(None);
                    }
                    Err(e) => {
                        if let ActiveModal::MergeFolders { error, .. } = &mut self.modal {
                            *error = Some(e.to_string());
                        }
                    }
                }
                Task::none()
            }

            // --- Merge Handlers ---
            Message::ToggleMergeSelection(id, checked) => {
                if let ActiveModal::Merge { selected_ids, .. } = &mut self.modal {
                    if checked {
                        if !selected_ids.contains(&id) {
                            selected_ids.push(id);
                        }
                    } else {
                        selected_ids.retain(|x| x != &id);
                    }
                }
                Task::none()
            }
            Message::MoveMergeItemUp(idx) => {
                if let ActiveModal::Merge { selected_ids, .. } = &mut self.modal {
                    if idx > 0 && idx < selected_ids.len() {
                        selected_ids.swap(idx, idx - 1);
                    }
                }
                Task::none()
            }
            Message::MoveMergeItemDown(idx) => {
                if let ActiveModal::Merge { selected_ids, .. } = &mut self.modal {
                    if idx + 1 < selected_ids.len() {
                        selected_ids.swap(idx, idx + 1);
                    }
                }
                Task::none()
            }
            Message::MergeUseFirstMetaToggled(val) => {
                if let ActiveModal::Merge { use_first_meta, .. } = &mut self.modal {
                    *use_first_meta = val;
                }
                Task::none()
            }
            Message::MergeTitleChanged(val) => {
                if let ActiveModal::Merge { custom_title, .. } = &mut self.modal {
                    *custom_title = val;
                }
                Task::none()
            }
            Message::MergeAuthorChanged(val) => {
                if let ActiveModal::Merge { custom_author, .. } = &mut self.modal {
                    *custom_author = val;
                }
                Task::none()
            }
            Message::SubmitMerge => {
                let (ids, use_first, title_opt, author_opt) = match &self.modal {
                    ActiveModal::Merge {
                        selected_ids,
                        use_first_meta,
                        custom_title,
                        custom_author,
                        ..
                    } => (
                        selected_ids.clone(),
                        *use_first_meta,
                        (!use_first_meta).then(|| custom_title.clone()),
                        (!use_first_meta).then(|| custom_author.clone()),
                    ),
                    _ => return Task::none(),
                };

                if !use_first
                    && title_opt
                        .as_deref()
                        .is_none_or(|s| s.trim().is_empty())
                {
                    if let ActiveModal::Merge { error, .. } = &mut self.modal {
                        *error = Some("Titulus textus novi deest.".to_string());
                    }
                    return Task::none();
                }

                let mut docs = Vec::with_capacity(ids.len());
                for id in &ids {
                    match self.storage.get_text(id) {
                        Ok(Some(d)) => docs.push(d),
                        Ok(None) => {
                            if let ActiveModal::Merge { error, .. } = &mut self.modal {
                                *error = Some(format!("Textus '{id}' non inventus est."));
                            }
                            return Task::none();
                        }
                        Err(e) => {
                            if let ActiveModal::Merge { error, .. } = &mut self.modal {
                                *error = Some(e.to_string());
                            }
                            return Task::none();
                        }
                    }
                }

                match merge_documents(&docs, title_opt.as_deref(), author_opt.as_deref()) {
                    Ok(merged) => {
                        if let Err(e) = self.storage.save_text(&merged) {
                            if let ActiveModal::Merge { error, .. } = &mut self.modal {
                                *error = Some(e.to_string());
                            }
                        } else {
                            let new_id = merged.id.clone();
                            self.modal = ActiveModal::None;
                            self.reload_library_selecting(Some(&new_id));
                        }
                    }
                    Err(e) => {
                        if let ActiveModal::Merge { error, .. } = &mut self.modal {
                            *error = Some(e.to_string());
                        }
                    }
                }
                Task::none()
            }

            // --- Delete Confirmation ---
            Message::ConfirmDeleteText => {
                if let ActiveModal::ConfirmDelete { text_id, .. } = &self.modal {
                    let id_to_delete = text_id.clone();
                    match self.storage.delete_text(&id_to_delete) {
                        Ok(_) => {
                            if self
                                .selected_text
                                .as_ref()
                                .is_some_and(|d| d.id == id_to_delete)
                            {
                                self.selected_text = None;
                            }
                            self.modal = ActiveModal::None;
                            self.reload_library_selecting(None);
                        }
                        Err(e) => self.status_error = Some(e.to_string()),
                    }
                }
                Task::none()
            }

            // --- Ordo Hebdomadalis (Planner) Handlers ---
            Message::TogglePlannerDay(day_id) => {
                self.planner.toggle_day(day_id);
                if let Err(e) = self.storage.save_planner(&self.planner) {
                    self.status_error = Some(e.to_string());
                }
                Task::none()
            }
            Message::UpdatePlannerNote(day_id, note) => {
                if let Some(day) = self.planner.schedule.iter_mut().find(|d| d.day_id == day_id) {
                    day.custom_notes = Some(note);
                }
                if let Err(e) = self.storage.save_planner(&self.planner) {
                    self.status_error = Some(e.to_string());
                }
                Task::none()
            }
            Message::ResetPlannerDefault => {
                self.planner = WeeklyPlannerState::default();
                if let Err(e) = self.storage.save_planner(&self.planner) {
                    self.status_error = Some(e.to_string());
                }
                Task::none()
            }

            // --- Fasti Romani Handlers ---
            Message::ChangeCalendarEra(era) => {
                self.roman_calendar.set_era(era);
                Task::none()
            }
            Message::SelectCalendarMonth(idx) => {
                self.roman_calendar.set_month(idx);
                Task::none()
            }
            Message::SelectCalendarDay(day) => {
                self.roman_calendar.selected_day = day;
                Task::none()
            }
            Message::AdjustCalendarYear(delta) => {
                self.roman_calendar.adjust_year(delta);
                Task::none()
            }
            Message::JumpCalendarHodie => {
                self.roman_calendar.jump_to_hodie();
                self.seasonal_theme = SeasonalTheme::for_date(resolve_today_date());
                Task::none()
            }

            // --- Ludi Leitner (Déclinaisons & Conjugaisons) Handlers ---
            Message::SelectQuizLanguage(kind, lang_code) => {
                let new_session = QuizSession::start_round(
                    kind,
                    &lang_code,
                    &self.exercise_bank,
                    &self.leitner_state,
                );
                *self.quiz_mut(kind) = new_session;
                Task::none()
            }
            Message::AnswerQuiz(kind, option_idx) => {
                let update_res = match kind {
                    ExerciseKind::Declension => self.declension_quiz.submit_answer(
                        option_idx,
                        &self.exercise_bank,
                        &mut self.leitner_state,
                    ),
                    ExerciseKind::Conjugation => self.conjugation_quiz.submit_answer(
                        option_idx,
                        &self.exercise_bank,
                        &mut self.leitner_state,
                    ),
                };

                if let Some((exercise_id, new_box)) = update_res {
                    if let Err(e) = self.storage.set_leitner_box(&exercise_id, new_box) {
                        self.status_error = Some(e.to_string());
                    }
                    self.declension_quiz
                        .refresh_stats(&self.exercise_bank, &self.leitner_state);
                    self.conjugation_quiz
                        .refresh_stats(&self.exercise_bank, &self.leitner_state);
                }
                Task::none()
            }
            Message::NextQuizQuestion(kind) => {
                self.quiz_mut(kind).advance();
                Task::none()
            }
            Message::ToggleQuizHint(kind) => {
                let q = self.quiz_mut(kind);
                q.show_hint = !q.show_hint;
                Task::none()
            }
            Message::RestartQuiz(kind) => {
                let lang = self.quiz_mut(kind).language_code.clone();
                *self.quiz_mut(kind) = QuizSession::start_round(
                    kind,
                    &lang,
                    &self.exercise_bank,
                    &self.leitner_state,
                );
                Task::none()
            }

            // --- Renovatio Programmatis (Mises à jour assistées) ---
            Message::OpenUpdateModal => {
                self.modal = ActiveModal::Update {
                    checking: false,
                    downloading: false,
                    status_note: None,
                    error: None,
                };
                Task::none()
            }
            Message::CheckForUpdatesNow => {
                self.modal = ActiveModal::Update {
                    checking: true,
                    downloading: false,
                    status_note: None,
                    error: None,
                };
                spawn_update_check_task(false)
            }
            Message::UpdateCheckCompleted { silent, result } => {
                match result {
                    Ok(maybe_update) => {
                        self.available_update = maybe_update;
                        if let ActiveModal::Update {
                            checking,
                            error,
                            status_note,
                            ..
                        } = &mut self.modal
                        {
                            *checking = false;
                            *error = None;
                            if self.available_update.is_none() && !silent {
                                *status_note = Some(
                                    "Nulla versio recentior inventa est in GitHub Releases."
                                        .to_string(),
                                );
                            }
                        }
                    }
                    Err(err_msg) => {
                        if !silent {
                            if let ActiveModal::Update {
                                checking, error, ..
                            } = &mut self.modal
                            {
                                *checking = false;
                                *error = Some(format!(
                                    "Inquisitio versionis defecit : {err_msg}"
                                ));
                            }
                        }
                    }
                }
                Task::none()
            }
            Message::StartAssistedUpdate => {
                let Some(upd_info) = self.available_update.clone() else {
                    return Task::none();
                };
                if let ActiveModal::Update {
                    downloading,
                    error,
                    status_note,
                    ..
                } = &mut self.modal
                {
                    *downloading = true;
                    *error = None;
                    *status_note = None;
                }
                let updates_dir = self.storage_layout.updates_dir.clone();
                Task::perform(
                    async move {
                        let client = UpdateClient::new_default().map_err(|e| e.to_string())?;
                        let verified = client
                            .download_and_verify(&upd_info, &updates_dir)
                            .await
                            .map_err(|e| e.to_string())?;
                        launch_update_installer(&verified).map_err(|e| e.to_string())
                    },
                    Message::AssistedUpdateCompleted,
                )
            }
            Message::AssistedUpdateCompleted(result) => {
                match result {
                    Ok(InstallerLaunchOutcome::LaunchedInstallerShouldExit) => iced::exit(),
                    Ok(InstallerLaunchOutcome::UpdatedInPlaceRestartRecommended(detail)) => {
                        if let ActiveModal::Update {
                            downloading,
                            status_note,
                            error,
                            ..
                        } = &mut self.modal
                        {
                            *downloading = false;
                            *error = None;
                            let suffix = if detail.is_empty() {
                                String::new()
                            } else {
                                format!(" ({detail})")
                            };
                            *status_note = Some(format!(
                                "Renovatio perfecta est{suffix}. Quaeso claude et reape programma."
                            ));
                        }
                        Task::none()
                    }
                    Err(err_msg) => {
                        if let ActiveModal::Update {
                            downloading, error, ..
                        } = &mut self.modal
                        {
                            *downloading = false;
                            *error = Some(err_msg);
                        }
                        Task::none()
                    }
                }
            }
            Message::OpenReleaseWebPage => {
                let url = self
                    .available_update
                    .as_ref()
                    .map(|u| u.html_url.as_str())
                    .unwrap_or("https://github.com/Lambbou/LinguaeMagister/releases");
                let _ = open_in_system(url);
                Task::none()
            }
            Message::OpenUserDataDir => {
                let _ = self.storage_layout.ensure_dirs();
                let _ = open_in_system(&self.storage_layout.data_dir.to_string_lossy());
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let palette = self.theme_mode.palette();
        let header = view_global_header(
            self.active_tab,
            self.theme_mode,
            self.available_update.as_ref(),
            palette,
        );

        let workspace: Element<'_, Message> = match self.active_tab {
            ActiveTab::Home => {
                let all_decl_stats =
                    compute_box_stats(self.exercise_bank.all_declensions(), &self.leitner_state);
                let all_conj_stats =
                    compute_box_stats(self.exercise_bank.all_conjugations(), &self.leitner_state);
                let cal_days = build_month_days(
                    self.roman_calendar.era,
                    self.roman_calendar.auc_year,
                    self.roman_calendar.month_index,
                );
                let short_rom = cal_days
                    .iter()
                    .find(|d| d.day_of_month == self.roman_calendar.selected_day)
                    .map(|d| {
                        format!(
                            "{} ({} a.U.c.)",
                            d.short_cell_label,
                            to_roman_numeral(self.roman_calendar.auc_year)
                        )
                    })
                    .unwrap_or_else(|| "Fasti".to_string());

                view_home(HomeViewProps {
                    texts_count: self.texts.len(),
                    planner: &self.planner,
                    current_roman_date_short: short_rom,
                    mastered_declensions: all_decl_stats.box5,
                    mastered_conjugations: all_conj_stats.box5,
                    palette,
                })
            }
            ActiveTab::Reader => view_reader(ReaderViewProps {
                folders: &self.folders,
                expanded_folders: &self.expanded_folders,
                drag_state: self.drag_state.as_ref(),
                texts: &self.texts,
                selected_text: self.selected_text.as_ref(),
                show_interlinear: self.show_interlinear,
                font_size: self.reading_font_size,
                is_busy: self.is_busy,
                busy_label: self.busy_label.as_deref(),
                status_error: self.status_error.as_deref(),
                status_notice: self.status_notice.as_deref(),
                palette,
            }),
            ActiveTab::Planner => view_planner(&self.planner, palette),
            ActiveTab::RomanCalendar => view_roman_calendar(&self.roman_calendar, palette),
            ActiveTab::Declensions => view_quiz(&self.declension_quiz, &self.leitner_state, palette),
            ActiveTab::Conjugations => {
                view_quiz(&self.conjugation_quiz, &self.leitner_state, palette)
            }
        };

        let mut root_col = column![]
            .width(Length::Fill)
            .height(Length::Fill);

        if let Some(top_decor) = view_seasonal_top_border(
            self.seasonal_theme,
            self.show_seasonal_banner,
            self.theme_mode,
            palette,
        ) {
            root_col = root_col.push(top_decor);
        }

        root_col = root_col.push(header);

        if let Some(banner) = view_seasonal_greeting_banner(
            self.seasonal_theme,
            self.show_seasonal_banner,
            self.theme_mode,
            palette,
        ) {
            root_col = root_col.push(banner);
        }

        root_col = root_col.push(workspace);

        if let Some(bottom_decor) =
            view_seasonal_bottom_border(self.seasonal_theme, self.theme_mode)
        {
            root_col = root_col.push(bottom_decor);
        }

        let base_layout: Element<'_, Message> = root_col.into();

        if let Some(modal_layer) = view_active_modal(ModalViewProps {
            modal: &self.modal,
            folders: &self.folders,
            texts: &self.texts,
            selected_text_id: self.selected_text.as_ref().map(|d| d.id.as_str()),
            raw_import_editor: &self.raw_import_editor,
            ocr_instructions_editor: &self.ocr_instructions_editor,
            generate_prompt_editor: &self.generate_prompt_editor,
            available_update: self.available_update.as_ref(),
            storage_layout: &self.storage_layout,
            is_busy: self.is_busy,
            has_env_api_key: self.has_configured_api_key(),
            palette,
        }) {
            stack![base_layout, modal_layer]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            base_layout
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_fonts_and_sigillum_icon_are_valid() {
        for font_bytes in [
            FONT_CARDO_REGULAR_BYTES,
            FONT_CARDO_BOLD_BYTES,
            FONT_CARDO_ITALIC_BYTES,
            FONT_OUTFIT_BYTES,
        ] {
            assert!(font_bytes.len() > 10_000, "Font file unexpectedly small");
            let magic = &font_bytes[0..4];
            assert!(
                magic == [0x00, 0x01, 0x00, 0x00] || magic == b"OTTO",
                "Invalid OpenType/TrueType magic header: {magic:?}"
            );
        }

        let icon = iced::window::icon::from_file_data(LOGO_SIGILLUM_WINDOW_PNG_BYTES, None);
        assert!(
            icon.is_ok(),
            "Sigillum Mini 48x48 PNG must decode as window icon"
        );
        assert!(
            std::str::from_utf8(crate::theme::LOGO_SIGILLUM_MINI_SVG_BYTES)
                .unwrap()
                .contains("<svg"),
            "Header SVG logo must be valid UTF-8 SVG"
        );
    }

    #[test]
    fn language_choices_populate_sources_and_targets() {
        let sources = LanguageChoice::sources();
        let targets = LanguageChoice::targets();
        assert_eq!(sources.len(), 5);
        assert_eq!(targets.len(), 7);
        assert_eq!(LanguageChoice::find_or_default(&sources, "grc").code, "grc");
    }

    #[test]
    fn full_app_exercises_all_6_tabs_calendar_eras_ocr_modal_and_leitner() {
        let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("repo root")
            .to_path_buf();

        let tmp = tempfile::TempDir::new().unwrap();
        let tmp_texts = tmp.path().join("data").join("texts");
        std::fs::create_dir_all(&tmp_texts).unwrap();
        std::fs::copy(
            repo_root.join("De_Oratore_1.json"),
            tmp.path().join("De_Oratore_1.json"),
        )
        .unwrap();
        std::fs::copy(
            repo_root
                .join("data")
                .join("texts")
                .join("870d7ffe-84fa-4129-bcb8-66bf8d5e61a6.json"),
            tmp_texts.join("870d7ffe-84fa-4129-bcb8-66bf8d5e61a6.json"),
        )
        .unwrap();

        let (mut app, _) = MagisterApp::boot_in_dir(tmp.path().to_path_buf());
        assert_eq!(app.active_tab, ActiveTab::Home);
        assert_eq!(app.texts.len(), 2);

        // 1. Atrium (Home) avec carte Fasti Romani
        let _ = app.view();

        // 2. Fasti Romani : test des 4 époques du curseur, changement de mois, bissextile & sélection de jour
        let _ = app.update(Message::SwitchTab(ActiveTab::RomanCalendar));
        for era in CalendarEra::ALL {
            let _ = app.update(Message::ChangeCalendarEra(era));
            let _ = app.view();
        }
        // Tester une année bissextile (2777 a.U.c. = 2024 p.Chr.n., février = 29j, bis sextum le 24)
        let _ = app.update(Message::JumpCalendarHodie);
        let _ = app.update(Message::AdjustCalendarYear(-2));
        let _ = app.update(Message::SelectCalendarMonth(1)); // Februarius
        let _ = app.update(Message::SelectCalendarDay(24));
        let _ = app.view();

        // 3. Lectio Litterarum + Modale Ex Imaginibus (OCR multi-photos)
        let _ = app.update(Message::SwitchTab(ActiveTab::Reader));
        let _ = app.update(Message::OpenPhotoImportModal);
        let _ = app.update(Message::ImportPhotoFilesPicked(vec![
            repo_root.join("assets/logos/sigillum_mini_48.png"),
            repo_root.join("assets/logos/sigillum_atrium_120.png"),
        ]));
        let _ = app.update(Message::MoveOcrImageDown(0));
        let _ = app.view();
        let _ = app.update(Message::RemoveOcrImage(1));
        let _ = app.view();
        let _ = app.update(Message::CloseModal);

        // 4. Ordo Hebdomadalis
        let _ = app.update(Message::SwitchTab(ActiveTab::Planner));
        let _ = app.update(Message::TogglePlannerDay(DayId::Monday));
        assert_eq!(app.planner.completed_days_count(), 1);
        let _ = app.view();

        // 5. Ludus Declinationum & Ludus Conjugationum
        let _ = app.update(Message::SwitchTab(ActiveTab::Declensions));
        let _ = app.view();
        let _ = app.update(Message::SwitchTab(ActiveTab::Conjugations));
        let _ = app.view();

        // 6. Modale Renovatio Programmatis (badge header + notes de version)
        let _ = app.update(Message::OpenUpdateModal);
        let _ = app.view();
        let _ = app.update(Message::UpdateCheckCompleted {
            silent: false,
            result: Ok(Some(UpdateInfo {
                current_version: "0.2.0".to_string(),
                latest_version: "0.3.0".to_string(),
                title: "Linguae Magister v0.3.0".to_string(),
                release_notes: "Novitates probationis.".to_string(),
                html_url: "https://github.com/Lambbou/LinguaeMagister/releases/tag/v0.3.0"
                    .to_string(),
                platform_asset: None,
                checksum_asset: None,
            })),
        });
        assert!(app.available_update.is_some());
        let _ = app.view();
        let _ = app.update(Message::CloseModal);

        // 7. Export partiel (.zip) puis suppression et réimportation d'archive via les modales UI
        let _ = app.update(Message::SwitchTab(ActiveTab::Reader));
        let _ = app.update(Message::OpenExportModal);
        let _ = app.view();
        let _ = app.update(Message::ClearExportSelection);
        let _ = app.update(Message::SelectOnlyCurrentExportText);
        if let ActiveModal::Export { selected_ids, .. } = &app.modal {
            assert_eq!(selected_ids.len(), 1);
        } else {
            panic!("Expected Export modal");
        }
        let _ = app.update(Message::SelectAllExportTexts);
        let zip_out = tmp.path().join("export_ui_test.zip");
        let export_rep =
            export_texts_to_zip(&*app.storage, &[app.texts[0].id.clone()], &zip_out).unwrap();
        let _ = app.update(Message::ExportCompleted(Ok(export_rep)));
        assert_eq!(app.modal, ActiveModal::None);
        assert!(app.status_notice.is_some());

        // Supprimer le 1er texte puis le restaurer via la modale d'importation ZIP
        let deleted_id = app.texts[0].id.clone();
        let deleted_title = app.texts[0].title.clone();
        let _ = app.update(Message::OpenDeleteConfirm(deleted_id.clone(), deleted_title));
        let _ = app.update(Message::ConfirmDeleteText);
        assert_eq!(app.texts.len(), 1);

        let _ = app.update(Message::OpenArchiveImportModal);
        let _ = app.update(Message::ImportZipFilePicked(Some(zip_out)));
        let _ = app.view();
        let _ = app.update(Message::ImportZipOverwriteToggled(false));
        let _ = app.update(Message::SubmitImport);
        assert_eq!(app.modal, ActiveModal::None);
        assert_eq!(app.texts.len(), 2);
        assert!(app.texts.iter().any(|t| t.id == deleted_id));
        let _ = app.update(Message::DismissNotice);
        assert!(app.status_notice.is_none());

        // 8. Décorations saisonnières (houx décembre, Noël 25 déc., Nouvel An 1er jan.) et SVG valides
        for svg_bytes in [
            crate::views::seasonal::HOLLY_BRANCH_LEFT_SVG,
            crate::views::seasonal::HOLLY_BRANCH_RIGHT_SVG,
            crate::views::seasonal::CHRISTMAS_ORNAMENT_LEFT_SVG,
            crate::views::seasonal::CHRISTMAS_ORNAMENT_RIGHT_SVG,
            crate::views::seasonal::NEW_YEAR_LAUREL_LEFT_SVG,
            crate::views::seasonal::NEW_YEAR_LAUREL_RIGHT_SVG,
        ] {
            let s = std::str::from_utf8(svg_bytes).unwrap();
            assert!(s.contains("<svg") && s.contains("</svg>"));
        }
        for theme in [
            SeasonalTheme::DecemberHolly,
            SeasonalTheme::ChristmasDay,
            SeasonalTheme::NewYearsDay,
            SeasonalTheme::None,
        ] {
            app.seasonal_theme = theme;
            app.show_seasonal_banner = true;
            let _ = app.view();
        }
        app.seasonal_theme = SeasonalTheme::ChristmasDay;
        let _ = app.update(Message::ToggleSeasonalBanner);
        assert!(!app.show_seasonal_banner);
        let _ = app.view();
    }

    #[test]
    fn folders_drag_and_drop_merge_and_json_import_work_end_to_end() {
        let tmp = tempfile::TempDir::new().unwrap();
        let (mut app, _) = MagisterApp::boot_in_dir(tmp.path().to_path_buf());
        let _ = app.update(Message::SwitchTab(ActiveTab::Reader));

        // 1. Importer 2 JSON avec dossier inexistant puis existant (casse différente)
        let json1_path = tmp.path().join("athenaze_1.json");
        std::fs::write(
            &json1_path,
            r#"{
                "id": "ath-1",
                "title": "Athenaze 1",
                "author": "Balme",
                "sourceLanguage": "grc",
                "targetLanguage": "fra",
                "folder": "Athenaze",
                "content": [{ "type": "paragraph", "tokens": [{ "w": "Χαῖρε" }] }]
            }"#,
        )
        .unwrap();
        let json2_path = tmp.path().join("athenaze_2.json");
        std::fs::write(
            &json2_path,
            r#"{
                "id": "ath-2",
                "title": "Athenaze 2",
                "author": "Balme",
                "sourceLanguage": "grc",
                "targetLanguage": "fra",
                "folder": "athenaze",
                "content": [{ "type": "paragraph", "tokens": [{ "w": "Ἔρρωσο" }] }]
            }"#,
        )
        .unwrap();
        let json3_path = tmp.path().join("root_text.json");
        std::fs::write(
            &json3_path,
            r#"{
                "id": "root-1",
                "title": "Liber Solus",
                "author": "Anon",
                "sourceLanguage": "lat",
                "targetLanguage": "fra",
                "content": [{ "type": "paragraph", "tokens": [{ "w": "Salve" }] }]
            }"#,
        )
        .unwrap();

        for path in [&json1_path, &json2_path, &json3_path] {
            let _ = app.update(Message::OpenImportModal);
            let _ = app.update(Message::SetImportMode(ImportMode::JsonFile));
            let _ = app.update(Message::ImportJsonFilePicked(Some(path.clone())));
            let _ = app.view();
            let _ = app.update(Message::SubmitImport);
        }

        assert_eq!(app.folders.len(), 1);
        assert_eq!(app.texts.len(), 3);
        let f_ath_id = app.folders[0].id.clone();
        assert_eq!(app.folder_text_ids(&f_ath_id), vec!["ath-1", "ath-2"]);

        // 2. Créer un second dossier via la modale en incluant "root-1"
        let _ = app.update(Message::OpenCreateFolderModal);
        let _ = app.update(Message::CreateFolderNameChanged("Varia".to_string()));
        let _ = app.update(Message::ToggleCreateFolderText("root-1".to_string(), true));
        let _ = app.view();
        let _ = app.update(Message::SubmitCreateFolder);
        assert_eq!(app.folders.len(), 2);
        let f_varia_id = app
            .folders
            .iter()
            .find(|f| f.name == "Varia")
            .unwrap()
            .id
            .clone();

        // 3. Renommer le dossier "Varia" -> "Miscellanea"
        let _ = app.update(Message::OpenEditFolderModal(f_varia_id.clone()));
        let _ = app.update(Message::EditFolderNameChanged("Miscellanea".to_string()));
        let _ = app.update(Message::SubmitEditFolder);
        assert_eq!(
            app.folders
                .iter()
                .find(|f| f.id == f_varia_id)
                .unwrap()
                .name,
            "Miscellanea"
        );

        // 4. Drag-and-drop : réordonner "ath-2" avant "ath-1" dans Athenaze
        let _ = app.update(Message::DragPointerDown(DragItem::Text("ath-2".to_string())));
        let _ = app.update(Message::DragCursorMoved(Point::new(100.0, 100.0)));
        let _ = app.update(Message::DragCursorMoved(Point::new(100.0, 120.0)));
        let _ = app.update(Message::DragHoverZone {
            zone: HoverZone::FolderSlot(f_ath_id.clone(), 0),
            target: DropTarget::IntoFolderAt {
                folder_id: f_ath_id.clone(),
                slot: 0,
            },
        });
        let _ = app.view();
        let _ = app.update(Message::DragReleased);
        assert_eq!(app.folder_text_ids(&f_ath_id), vec!["ath-2", "ath-1"]);

        // 5. Drag-and-drop : déplacer "root-1" hors de Miscellanea vers la racine (slot 0)
        let _ = app.update(Message::DragPointerDown(DragItem::Text("root-1".to_string())));
        let _ = app.update(Message::DragCursorMoved(Point::new(100.0, 100.0)));
        let _ = app.update(Message::DragCursorMoved(Point::new(100.0, 130.0)));
        let _ = app.update(Message::DragHoverZone {
            zone: HoverZone::TopSlot(0),
            target: DropTarget::TopLevelAt(0),
        });
        let _ = app.update(Message::DragReleased);
        assert_eq!(
            app.top_level_entry_ids()[0],
            LibraryEntryId::Text("root-1".to_string())
        );

        // 6. Changer "root-1" de dossier via EditMeta -> Miscellanea
        let _ = app.update(Message::OpenEditModal("root-1".to_string()));
        let choices = FolderChoice::list(&app.folders);
        let misc_choice = FolderChoice::find_or_root(&choices, Some(&f_varia_id));
        let _ = app.update(Message::EditFolderChoiceChanged(misc_choice));
        let _ = app.view();
        let _ = app.update(Message::SubmitEditMeta);
        assert_eq!(app.folder_text_ids(&f_varia_id), vec!["root-1"]);

        // 7. Fusionner Miscellanea dans Athenaze via drag-and-drop
        let _ = app.update(Message::DragPointerDown(DragItem::Folder(f_varia_id.clone())));
        let _ = app.update(Message::DragCursorMoved(Point::new(100.0, 100.0)));
        let _ = app.update(Message::DragCursorMoved(Point::new(100.0, 130.0)));
        let _ = app.update(Message::DragHoverZone {
            zone: HoverZone::FolderHeader(f_ath_id.clone()),
            target: DropTarget::MergeFolderInto(f_ath_id.clone()),
        });
        let _ = app.view();
        let _ = app.update(Message::DragReleased);
        assert_eq!(app.folders.len(), 1);
        assert_eq!(
            app.folder_text_ids(&f_ath_id),
            vec!["ath-2", "ath-1", "root-1"]
        );

        // 8. Créer un autre dossier et tester la fusion via la modale MergeFolders
        let _ = app.update(Message::OpenCreateFolderModal);
        let _ = app.update(Message::CreateFolderNameChanged("Secundum".to_string()));
        let _ = app.update(Message::SubmitCreateFolder);
        let f_sec_id = app
            .folders
            .iter()
            .find(|f| f.name == "Secundum")
            .unwrap()
            .id
            .clone();
        let _ = app.update(Message::OpenMergeFoldersModal);
        let _ = app.update(Message::ToggleMergeFolderSelection(f_ath_id.clone(), true));
        let _ = app.update(Message::ToggleMergeFolderSelection(f_sec_id, true));
        let _ = app.update(Message::MergeFoldersUseFirstNameToggled(false));
        let _ = app.update(Message::MergeFoldersCustomNameChanged(
            "Corpus Unum".to_string(),
        ));
        let _ = app.view();
        let _ = app.update(Message::SubmitMergeFolders);
        assert_eq!(app.folders.len(), 1);
        assert_eq!(app.folders[0].name, "Corpus Unum");

        // 8bis. Tester l'export groupé par dossier et la réimportation ZIP avec dossiers
        let _ = app.update(Message::OpenExportModal);
        let _ = app.update(Message::ClearExportSelection);
        let _ = app.update(Message::ToggleExportFolder(f_ath_id.clone(), true));
        let _ = app.view();
        if let ActiveModal::Export { selected_ids, .. } = &app.modal {
            assert_eq!(selected_ids.len(), 3);
        } else {
            panic!("Expected Export modal");
        }
        let zip_folders_path = tmp.path().join("folders_export.zip");
        export_texts_to_zip(
            &*app.storage,
            &["ath-2".to_string(), "ath-1".to_string(), "root-1".to_string()],
            &zip_folders_path,
        )
        .unwrap();
        let _ = app.update(Message::CloseModal);

        // 9. Suppression sûre du dossier : les 3 textes doivent survivre à la racine
        let _ = app.update(Message::OpenDeleteFolderConfirm(
            f_ath_id.clone(),
            "Corpus Unum".to_string(),
            3,
        ));
        let _ = app.view();
        let _ = app.update(Message::ConfirmDeleteFolder);
        assert!(app.folders.is_empty());
        assert_eq!(app.texts.len(), 3);
        assert!(app.texts.iter().all(|t| t.folder_id.is_none()));

        // 10. Réimporter l'archive ZIP : recrée "Corpus Unum" et y range les 3 textes automatiquement
        let _ = app.update(Message::OpenArchiveImportModal);
        let _ = app.update(Message::ImportZipFilePicked(Some(zip_folders_path)));
        let _ = app.view();
        let _ = app.update(Message::SubmitImport);
        assert_eq!(app.folders.len(), 1);
        assert_eq!(app.folders[0].name, "Corpus Unum");
        assert!(app.expanded_folders.contains(&app.folders[0].id));
    }
}
