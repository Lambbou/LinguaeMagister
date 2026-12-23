use std::collections::BTreeMap;
use std::path::Path;

use iced::widget::{
    button, checkbox, column, container, horizontal_rule, horizontal_space, opaque, pick_list, row,
    scrollable, text, text_editor, text_input, vertical_space,
};
use iced::{Alignment, Background, Element, Length};

use magister_core::languages::get_language_label;
use magister_core::{
    build_library_tree, AppStorageLayout, TextFolder, TextSummary, TopLevelEntry, UpdateInfo,
    APP_VERSION,
};

use crate::state::{ActiveModal, FolderChoice, ImportMode, LanguageChoice};
use crate::theme::{
    badge_style, btn_danger, btn_primary, btn_secondary, card_style, input_style, Palette,
    SANS_REGULAR, SANS_SEMIBOLD, SERIF_BOLD,
};
use crate::Message;

pub struct ModalViewProps<'a> {
    pub modal: &'a ActiveModal,
    pub folders: &'a [TextFolder],
    pub texts: &'a [TextSummary],
    pub selected_text_id: Option<&'a str>,
    pub raw_import_editor: &'a text_editor::Content,
    pub ocr_instructions_editor: &'a text_editor::Content,
    pub generate_prompt_editor: &'a text_editor::Content,
    pub available_update: Option<&'a UpdateInfo>,
    pub storage_layout: &'a AppStorageLayout,
    pub is_busy: bool,
    pub has_env_api_key: bool,
    pub palette: Palette,
}

/// Affiche la fenêtre modale active par-dessus l'interface principale (bloquante pour la souris via `opaque`).
pub fn view_active_modal<'a>(props: ModalViewProps<'a>) -> Option<Element<'a, Message>> {
    let p = props.palette;
    let card: Element<'a, Message> = match props.modal {
        ActiveModal::None => return None,
        ActiveModal::Import {
            mode,
            title,
            author,
            source_lang,
            target_lang,
            folder_choice,
            selected_json_path,
            json_detected_folder,
            json_detected_title,
            selected_zip_path,
            zip_preview,
            zip_folder_by_id,
            zip_detected_folders,
            overwrite_existing,
            selected_image_paths,
            api_key_override,
            error,
        } => view_import_modal(
            *mode,
            title,
            author,
            *source_lang,
            *target_lang,
            folder_choice,
            props.folders,
            selected_json_path.as_deref(),
            json_detected_folder.as_deref(),
            json_detected_title.as_deref(),
            selected_zip_path.as_deref(),
            zip_preview,
            zip_folder_by_id,
            zip_detected_folders,
            *overwrite_existing,
            props.texts,
            selected_image_paths,
            api_key_override,
            error.as_deref(),
            props.raw_import_editor,
            props.ocr_instructions_editor,
            props.has_env_api_key,
            props.is_busy,
            p,
        ),
        ActiveModal::Export {
            selected_ids,
            error,
        } => view_export_modal(
            props.folders,
            props.texts,
            props.selected_text_id,
            selected_ids,
            error.as_deref(),
            props.is_busy,
            p,
        ),
        ActiveModal::Generate {
            source_lang,
            target_lang,
            with_interlinear,
            api_key_override,
            error,
        } => view_generate_modal(
            *source_lang,
            *target_lang,
            *with_interlinear,
            api_key_override,
            error.as_deref(),
            props.generate_prompt_editor,
            props.has_env_api_key,
            props.is_busy,
            p,
        ),
        ActiveModal::EditMeta {
            title,
            author,
            folder_choice,
            ..
        } => view_edit_modal(title, author, folder_choice, props.folders, props.is_busy, p),
        ActiveModal::CreateFolder {
            name,
            selected_text_ids,
            error,
        } => view_create_folder_modal(
            name,
            props.texts,
            selected_text_ids,
            error.as_deref(),
            props.is_busy,
            p,
        ),
        ActiveModal::EditFolder { name, error, .. } => {
            view_edit_folder_modal(name, error.as_deref(), props.is_busy, p)
        }
        ActiveModal::ConfirmDeleteFolder {
            name, text_count, ..
        } => view_delete_folder_modal(name, *text_count, props.is_busy, p),
        ActiveModal::MergeFolders {
            selected_folder_ids,
            use_first_name,
            custom_name,
            error,
        } => view_merge_folders_modal(
            props.folders,
            selected_folder_ids,
            *use_first_name,
            custom_name,
            error.as_deref(),
            props.is_busy,
            p,
        ),
        ActiveModal::Merge {
            selected_ids,
            use_first_meta,
            custom_title,
            custom_author,
            error,
        } => view_merge_modal(
            props.texts,
            selected_ids,
            *use_first_meta,
            custom_title,
            custom_author,
            error.as_deref(),
            props.is_busy,
            p,
        ),
        ActiveModal::ConfirmDelete { title, .. } => view_delete_modal(title, props.is_busy, p),
        ActiveModal::Update {
            checking,
            downloading,
            status_note,
            error,
        } => view_update_modal(
            *checking,
            *downloading,
            status_note.as_deref(),
            error.as_deref(),
            props.available_update,
            props.storage_layout,
            p,
        ),
    };

    let backdrop = opaque(
        container(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(move |_| container::Style {
                background: Some(Background::Color(p.backdrop)),
                ..container::Style::default()
            }),
    );

    Some(backdrop)
}

#[allow(clippy::too_many_arguments)]
fn view_import_modal<'a>(
    mode: ImportMode,
    title: &'a str,
    author: &'a str,
    source_lang: LanguageChoice,
    target_lang: LanguageChoice,
    folder_choice: &'a FolderChoice,
    folders: &'a [TextFolder],
    selected_json_path: Option<&'a Path>,
    json_detected_folder: Option<&'a str>,
    json_detected_title: Option<&'a str>,
    selected_zip_path: Option<&'a Path>,
    zip_preview: &'a [TextSummary],
    zip_folder_by_id: &'a BTreeMap<String, String>,
    zip_detected_folders: &'a [String],
    overwrite_existing: bool,
    existing_texts: &'a [TextSummary],
    selected_image_paths: &'a [std::path::PathBuf],
    api_key_override: &'a str,
    error: Option<&'a str>,
    raw_editor: &'a text_editor::Content,
    ocr_instructions_editor: &'a text_editor::Content,
    has_env_api_key: bool,
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
    let folder_choices = FolderChoice::list(folders);
    let modal_title = match mode {
        ImportMode::PhotoOcr => "Importare Textum ex Imaginibus",
        ImportMode::ZipArchive => "Importare Archivum Textuum (.zip)",
        _ => "Importare Textum",
    };
    let header = modal_header(modal_title, is_busy, p);

    let mode_tabs = row![
        button(
            text("Textus Crudus")
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced)
        )
        .width(Length::Fill)
        .padding([8, 10])
        .on_press_maybe((!is_busy).then_some(Message::SetImportMode(ImportMode::RawText)))
        .style(if mode == ImportMode::RawText {
            Box::new(btn_primary(p)) as Box<dyn Fn(&_, _) -> _>
        } else {
            Box::new(btn_secondary(p))
        }),
        button(
            text("Fasciculus JSON")
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced)
        )
        .width(Length::Fill)
        .padding([8, 10])
        .on_press_maybe((!is_busy).then_some(Message::SetImportMode(ImportMode::JsonFile)))
        .style(if mode == ImportMode::JsonFile {
            Box::new(btn_primary(p)) as Box<dyn Fn(&_, _) -> _>
        } else {
            Box::new(btn_secondary(p))
        }),
        button(
            text("📦 Archivum ZIP")
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced)
        )
        .width(Length::Fill)
        .padding([8, 10])
        .on_press_maybe((!is_busy).then_some(Message::SetImportMode(ImportMode::ZipArchive)))
        .style(if mode == ImportMode::ZipArchive {
            Box::new(btn_primary(p)) as Box<dyn Fn(&_, _) -> _>
        } else {
            Box::new(btn_secondary(p))
        }),
        button(
            text("📷 Ex Imaginibus")
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced)
        )
        .width(Length::Fill)
        .padding([8, 10])
        .on_press_maybe((!is_busy).then_some(Message::SetImportMode(ImportMode::PhotoOcr)))
        .style(if mode == ImportMode::PhotoOcr {
            Box::new(btn_primary(p)) as Box<dyn Fn(&_, _) -> _>
        } else {
            Box::new(btn_secondary(p))
        }),
    ]
    .spacing(8);

    let mut body = column![field_label("MODUS IMPORTANDI", p), mode_tabs].spacing(11);

    match mode {
        ImportMode::RawText => {
            let sources = LanguageChoice::sources();
            let targets = LanguageChoice::targets();

            body = body
                .push(field_label("TITULUS", p))
                .push(
                    text_input("Ex. De Bello Gallico", title)
                        .on_input(Message::ImportTitleChanged)
                        .padding(9)
                        .style(input_style(p)),
                )
                .push(field_label("AUCTOR", p))
                .push(
                    text_input("Ex. Iulius Caesar", author)
                        .on_input(Message::ImportAuthorChanged)
                        .padding(9)
                        .style(input_style(p)),
                )
                .push(
                    row![
                        column![
                            field_label("LINGUA ORIGINALIS", p),
                            pick_list(sources, Some(source_lang), Message::ImportSourceLangChanged)
                                .width(Length::Fill)
                                .padding(8),
                        ]
                        .spacing(4)
                        .width(Length::Fill),
                        column![
                            field_label("LINGUA GLOSSARUM", p),
                            pick_list(targets, Some(target_lang), Message::ImportTargetLangChanged)
                                .width(Length::Fill)
                                .padding(8),
                        ]
                        .spacing(4)
                        .width(Length::Fill),
                    ]
                    .spacing(12),
                )
                .push(
                    column![
                        field_label("SCRINIUM (AD ARBITRIUM)", p),
                        pick_list(
                            folder_choices,
                            Some(folder_choice.clone()),
                            Message::ImportFolderChoiceChanged,
                        )
                        .width(Length::Fill)
                        .padding(8),
                    ]
                    .spacing(4),
                )
                .push(field_label("CONTENTA TEXTUS", p))
                .push(
                    text_editor(raw_editor)
                        .placeholder("Scribe vel crusta textum hic...")
                        .on_action(Message::ImportRawEditorAction)
                        .height(Length::Fixed(130.0)),
                );
        }
        ImportMode::JsonFile => {
            let file_desc = selected_json_path
                .map(|path| format!("Fasciculus delectus : {}", path.display()))
                .unwrap_or_else(|| "Nullus fasciculus adhuc delectus est.".to_string());

            let mut json_col = column![
                button(
                    text("Fasciculum JSON elige...")
                        .font(SANS_SEMIBOLD)
                        .size(14)
                        .shaping(text::Shaping::Advanced)
                )
                .on_press_maybe((!is_busy).then_some(Message::PickImportJsonFile))
                .style(btn_secondary(p))
                .padding([10, 18]),
                text(file_desc)
                    .font(SANS_REGULAR)
                    .size(12)
                    .color(p.text_muted)
                    .shaping(text::Shaping::Advanced),
            ]
            .spacing(10)
            .align_x(Alignment::Center);

            if let Some(jtitle) = json_detected_title {
                json_col = json_col.push(
                    text(format!("Textus detectus : « {jtitle} »"))
                        .font(SANS_SEMIBOLD)
                        .size(12)
                        .color(p.text_main)
                        .shaping(text::Shaping::Advanced),
                );
            }

            if let Some(jfolder) = json_detected_folder {
                let exists = folders
                    .iter()
                    .any(|f| f.name.trim().to_lowercase() == jfolder.trim().to_lowercase());
                let status_txt = if exists {
                    format!("Scrinium detectum : « {jfolder} » (iam exstat — textus addetur)")
                } else {
                    format!("Scrinium detectum : « {jfolder} » (novum scrinium creabitur)")
                };
                json_col = json_col.push(
                    container(
                        text(status_txt)
                            .font(SANS_SEMIBOLD)
                            .size(12)
                            .color(p.accent)
                            .shaping(text::Shaping::Advanced),
                    )
                    .width(Length::Fill)
                    .padding([8, 12])
                    .style(badge_style(p, true)),
                );
            }

            body = body.push(vertical_space().height(6)).push(
                container(json_col)
                    .width(Length::Fill)
                    .padding(20)
                    .center_x(Length::Fill)
                    .style(card_style(p, 8.0)),
            );

            if json_detected_folder.is_none() {
                body = body.push(
                    column![
                        field_label("SCRINIUM (AD ARBITRIUM)", p),
                        pick_list(
                            folder_choices,
                            Some(folder_choice.clone()),
                            Message::ImportFolderChoiceChanged,
                        )
                        .width(Length::Fill)
                        .padding(8),
                    ]
                    .spacing(4),
                );
            }
        }
        ImportMode::ZipArchive => {
            let file_desc = selected_zip_path
                .map(|path| format!("Archivum delectum : {}", path.display()))
                .unwrap_or_else(|| {
                    "Nullum archivum .zip adhuc delectum est (elige archivum prius exportatum)."
                        .to_string()
                });

            body = body
                .push(vertical_space().height(4))
                .push(
                    container(
                        column![
                            button(
                                text("Archivum ZIP elige...")
                                    .font(SANS_SEMIBOLD)
                                    .size(14)
                                    .shaping(text::Shaping::Advanced)
                            )
                            .on_press_maybe((!is_busy).then_some(Message::PickImportZipFile))
                            .style(btn_secondary(p))
                            .padding([10, 18]),
                            text(file_desc)
                                .font(SANS_REGULAR)
                                .size(12)
                                .color(p.text_muted)
                                .shaping(text::Shaping::Advanced),
                        ]
                        .spacing(8)
                        .align_x(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding(18)
                    .center_x(Length::Fill)
                    .style(card_style(p, 8.0)),
                );

            if !zip_preview.is_empty() {
                if !zip_detected_folders.is_empty() {
                    let parts: Vec<String> = zip_detected_folders
                        .iter()
                        .map(|name| {
                            let exists = folders.iter().any(|f| {
                                f.name.trim().to_lowercase() == name.trim().to_lowercase()
                            });
                            if exists {
                                format!("{name} (exstat)")
                            } else {
                                format!("{name} (novum)")
                            }
                        })
                        .collect();
                    body = body.push(
                        container(
                            text(format!("▤ Scrinia in archivo : {}", parts.join(", ")))
                                .font(SANS_SEMIBOLD)
                                .size(11)
                                .color(p.accent)
                                .shaping(text::Shaping::Advanced),
                        )
                        .width(Length::Fill)
                        .padding([6, 10])
                        .style(badge_style(p, true)),
                    );
                }

                let mut preview_col = column![].spacing(6).width(Length::Fill);
                for item in zip_preview {
                    let already_present = existing_texts.iter().any(|t| t.id == item.id);
                    let mut badges_row = row![].spacing(4).align_y(Alignment::Center);
                    if let Some(folder_name) = zip_folder_by_id.get(&item.id) {
                        badges_row = badges_row.push(
                            container(
                                text(format!("▤ {folder_name}"))
                                    .font(SANS_SEMIBOLD)
                                    .size(10)
                                    .shaping(text::Shaping::Advanced),
                            )
                            .padding([2, 6])
                            .style(badge_style(p, false)),
                        );
                    }
                    badges_row = badges_row.push(
                        container(
                            text(if already_present {
                                "IAM ADEST"
                            } else {
                                "NOVUS"
                            })
                            .font(SANS_SEMIBOLD)
                            .size(10)
                            .shaping(text::Shaping::Advanced),
                        )
                        .padding([2, 6])
                        .style(badge_style(p, !already_present)),
                    );

                    preview_col = preview_col.push(
                        row![
                            text(format!(
                                "• {} ({}, {} verba)",
                                item.title, item.author, item.word_count
                            ))
                            .font(SANS_REGULAR)
                            .size(12)
                            .color(p.text_main)
                            .width(Length::Fill)
                            .shaping(text::Shaping::Advanced),
                            badges_row,
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    );
                }

                body = body
                    .push(
                        text(format!(
                            "TEXTUS IN ARCHIVO INVENTI ({})",
                            zip_preview.len()
                        ))
                        .font(SANS_SEMIBOLD)
                        .size(11)
                        .color(p.text_muted)
                        .shaping(text::Shaping::Advanced),
                    )
                    .push(
                        container(scrollable(preview_col).height(Length::Fixed(130.0)))
                            .width(Length::Fill)
                            .padding(10)
                            .style(card_style(p, 8.0)),
                    );
            }

            body = body.push(
                checkbox(
                    "Substituere textus iam praesentes (eodem ID)",
                    overwrite_existing,
                )
                .on_toggle(Message::ImportZipOverwriteToggled)
                .size(15)
                .text_size(13),
            );
        }
        ImportMode::PhotoOcr => {
            let sources = LanguageChoice::sources();
            let targets = LanguageChoice::targets();

            let mut img_list_col = column![].spacing(5).width(Length::Fill);
            if selected_image_paths.is_empty() {
                img_list_col = img_list_col.push(
                    text("Nulla imago adhuc addita est (potes unam vel plures paginas antiquas eligere).")
                        .font(SANS_REGULAR)
                        .size(12)
                        .color(p.text_muted)
                        .shaping(text::Shaping::Advanced),
                );
            } else {
                for (idx, img_path) in selected_image_paths.iter().enumerate() {
                    let fname = img_path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("imago");
                    img_list_col = img_list_col.push(
                        row![
                            text(format!("{}. {fname}", idx + 1))
                                .font(SANS_SEMIBOLD)
                                .size(12)
                                .shaping(text::Shaping::Advanced),
                            horizontal_space(),
                            button(
                                text("↑")
                                    .size(11)
                                    .shaping(text::Shaping::Advanced)
                            )
                            .on_press_maybe(
                                (!is_busy && idx > 0).then_some(Message::MoveOcrImageUp(idx))
                            )
                            .style(btn_secondary(p))
                            .padding([2, 6]),
                            button(
                                text("↓")
                                    .size(11)
                                    .shaping(text::Shaping::Advanced)
                            )
                            .on_press_maybe(
                                (!is_busy && idx + 1 < selected_image_paths.len())
                                    .then_some(Message::MoveOcrImageDown(idx))
                            )
                            .style(btn_secondary(p))
                            .padding([2, 6]),
                            button(
                                text("×")
                                    .font(SANS_SEMIBOLD)
                                    .size(14)
                                    .shaping(text::Shaping::Advanced)
                            )
                            .on_press_maybe((!is_busy).then_some(Message::RemoveOcrImage(idx)))
                            .style(btn_danger(p))
                            .padding([1, 7]),
                        ]
                        .spacing(4)
                        .align_y(Alignment::Center),
                    );
                }
            }

            let images_header = row![
                field_label("IMAGINES PAGINARUM (IN UNUM TEXTUM CONIUNGENTUR)", p),
                horizontal_space(),
                button(
                    text("+ Addere Imagines...")
                        .font(SANS_SEMIBOLD)
                        .size(12)
                        .shaping(text::Shaping::Advanced)
                )
                .on_press_maybe((!is_busy).then_some(Message::PickImportPhotoFiles))
                .style(btn_secondary(p))
                .padding([5, 11]),
            ]
            .align_y(Alignment::Center);

            body = body
                .push(images_header)
                .push(
                    container(scrollable(img_list_col).height(Length::Fixed(105.0)))
                        .width(Length::Fill)
                        .padding(10)
                        .style(card_style(p, 8.0)),
                )
                .push(
                    row![
                        column![
                            field_label("LINGUA TEXTUS EXTRAHENDI", p),
                            pick_list(sources, Some(source_lang), Message::ImportSourceLangChanged)
                                .width(Length::Fill)
                                .padding(8),
                        ]
                        .spacing(4)
                        .width(Length::Fill),
                        column![
                            field_label("LINGUA GLOSSARUM INTERLINEARIUM", p),
                            pick_list(targets, Some(target_lang), Message::ImportTargetLangChanged)
                                .width(Length::Fill)
                                .padding(8),
                        ]
                        .spacing(4)
                        .width(Length::Fill),
                    ]
                    .spacing(12),
                )
                .push(
                    column![
                        field_label("SCRINIUM (AD ARBITRIUM)", p),
                        pick_list(
                            folder_choices,
                            Some(folder_choice.clone()),
                            Message::ImportFolderChoiceChanged,
                        )
                        .width(Length::Fill)
                        .padding(8),
                    ]
                    .spacing(4),
                )
                .push(field_label("PRAECEPTA PECULIARIA (AD ARBITRIUM)", p))
                .push(
                    text_editor(ocr_instructions_editor)
                        .placeholder(
                            "Ex. Omitte apparatum criticum et numeros in margine; solve ligaturas antiquas...",
                        )
                        .on_action(Message::OcrInstructionsEditorAction)
                        .height(Length::Fixed(90.0)),
                );

            if !has_env_api_key {
                body = body
                    .push(field_label(
                        "CLAVIS API GEMINI (.env.local non detecta)",
                        p,
                    ))
                    .push(
                        text_input("AIzaSy...", api_key_override)
                            .secure(true)
                            .on_input(Message::GenerateApiKeyChanged)
                            .padding(8)
                            .style(input_style(p)),
                    );
            }
        }
    }

    if let Some(err) = error {
        body = body.push(
            text(format!("⚠ {err}"))
                .font(SANS_SEMIBOLD)
                .size(12)
                .color(p.danger)
                .shaping(text::Shaping::Advanced),
        );
    }

    let submit_label = match (mode, is_busy) {
        (ImportMode::PhotoOcr, true) => "Extrahitur & Glossatur...",
        (ImportMode::PhotoOcr, false) => "Extrahere & Glossare",
        (ImportMode::ZipArchive, true) => "Importatur...",
        (ImportMode::ZipArchive, false) => "Importare Archivum",
        (_, _) => "Servare",
    };
    let can_submit = !is_busy
        && match mode {
            ImportMode::PhotoOcr => !selected_image_paths.is_empty(),
            ImportMode::JsonFile => selected_json_path.is_some(),
            ImportMode::ZipArchive => selected_zip_path.is_some() && !zip_preview.is_empty(),
            ImportMode::RawText => true,
        };
    let footer = modal_footer(submit_label, Message::SubmitImport, can_submit, p);

    container(column![
        header,
        horizontal_rule(1),
        container(body).padding(20),
        horizontal_rule(1),
        footer
    ])
    .width(Length::Fixed(650.0))
    .style(card_style(p, 12.0))
    .into()
}

fn view_export_modal<'a>(
    folders: &'a [TextFolder],
    texts: &'a [TextSummary],
    selected_text_id: Option<&'a str>,
    selected_ids: &'a [String],
    error: Option<&'a str>,
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
    let header = modal_header("Exportare Textus (.zip)", is_busy, p);

    let count_badge = container(
        text(format!(
            "{} / {} textus selecti",
            selected_ids.len(),
            texts.len()
        ))
        .font(SANS_SEMIBOLD)
        .size(12)
        .shaping(text::Shaping::Advanced),
    )
    .padding([5, 10])
    .style(badge_style(p, !selected_ids.is_empty()));

    let mut quick_actions = row![
        count_badge,
        horizontal_space(),
        button(
            text("Eligere Omnes")
                .font(SANS_SEMIBOLD)
                .size(12)
                .shaping(text::Shaping::Advanced),
        )
        .on_press_maybe(
            (!is_busy && selected_ids.len() < texts.len()).then_some(Message::SelectAllExportTexts),
        )
        .style(btn_secondary(p))
        .padding([5, 10]),
        button(
            text("Nihil Eligere")
                .font(SANS_SEMIBOLD)
                .size(12)
                .shaping(text::Shaping::Advanced),
        )
        .on_press_maybe(
            (!is_busy && !selected_ids.is_empty()).then_some(Message::ClearExportSelection),
        )
        .style(btn_secondary(p))
        .padding([5, 10]),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if selected_text_id.is_some() {
        quick_actions = quick_actions.push(
            button(
                text("Solum Praesentem")
                    .font(SANS_SEMIBOLD)
                    .size(12)
                    .shaping(text::Shaping::Advanced),
            )
            .on_press_maybe((!is_busy).then_some(Message::SelectOnlyCurrentExportText))
            .style(btn_secondary(p))
            .padding([5, 10]),
        );
    }

    let render_text_row = |t: &'a TextSummary| -> Element<'a, Message> {
        let checked = selected_ids.contains(&t.id);
        let id_clone = t.id.clone();

        let lang_badge = container(
            text(get_language_label(&t.source_language))
                .font(SANS_SEMIBOLD)
                .size(10)
                .shaping(text::Shaping::Advanced),
        )
        .padding([2, 6])
        .style(badge_style(p, false));

        let mut right_badges = row![lang_badge].spacing(6).align_y(Alignment::Center);
        if t.has_interlinear {
            right_badges = right_badges.push(
                container(
                    text("INTERLINEARIA")
                        .font(SANS_SEMIBOLD)
                        .size(10)
                        .shaping(text::Shaping::Advanced),
                )
                .padding([2, 6])
                .style(badge_style(p, true)),
            );
        }

        container(
            row![
                checkbox("", checked)
                    .on_toggle(move |val| Message::ToggleExportSelection(id_clone.clone(), val))
                    .size(16),
                column![
                    text(&t.title)
                        .font(SERIF_BOLD)
                        .size(15)
                        .color(p.text_main)
                        .shaping(text::Shaping::Advanced),
                    text(format!("{} • {} verba", t.author, t.word_count))
                        .font(SANS_REGULAR)
                        .size(12)
                        .color(p.text_muted)
                        .shaping(text::Shaping::Advanced),
                ]
                .spacing(2)
                .width(Length::Fill),
                right_badges,
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 12])
        .style(card_style(p, 8.0))
        .into()
    };

    let mut list_col = column![].spacing(8).width(Length::Fill);
    for entry in build_library_tree(folders, texts) {
        match entry {
            TopLevelEntry::Text(t) => {
                list_col = list_col.push(render_text_row(t));
            }
            TopLevelEntry::Folder {
                folder,
                texts: children,
            } => {
                if children.is_empty() {
                    continue;
                }
                let selected_in_folder = children
                    .iter()
                    .filter(|t| selected_ids.contains(&t.id))
                    .count();
                let all_checked = selected_in_folder == children.len();
                let fid_clone = folder.id.clone();

                let folder_header = container(
                    row![
                        checkbox("", all_checked)
                            .on_toggle(move |val| {
                                Message::ToggleExportFolder(fid_clone.clone(), val)
                            })
                            .size(16),
                        text("▤")
                            .font(SANS_REGULAR)
                            .size(13)
                            .color(p.accent)
                            .shaping(text::Shaping::Advanced),
                        text(&folder.name)
                            .font(SERIF_BOLD)
                            .size(15)
                            .color(p.text_main)
                            .width(Length::Fill)
                            .shaping(text::Shaping::Advanced),
                        container(
                            text(format!("{selected_in_folder} / {}", children.len()))
                                .font(SANS_SEMIBOLD)
                                .size(10)
                                .shaping(text::Shaping::Advanced),
                        )
                        .padding([2, 6])
                        .style(badge_style(p, selected_in_folder > 0)),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([7, 10])
                .style(badge_style(p, all_checked));

                let mut folder_col = column![folder_header].spacing(6).width(Length::Fill);
                for child in children {
                    folder_col = folder_col.push(
                        container(render_text_row(child))
                            .width(Length::Fill)
                            .padding(iced::Padding {
                                top: 0.0,
                                right: 0.0,
                                bottom: 0.0,
                                left: 22.0,
                            }),
                    );
                }
                list_col = list_col.push(folder_col);
            }
        }
    }

    let mut body = column![
        field_label("ELIGE TOTAM BIBLIOTHECAM VEL PARTEM TEXTUUM", p),
        quick_actions,
        container(scrollable(list_col).height(Length::Fixed(270.0)))
            .width(Length::Fill)
            .padding(10)
            .style(badge_style(p, false)),
        text(
            "Singuli textus selecti ut fasciculi JSON integri (cum scriniis et glosis interlinearibus) intra unum archivum .zip servabuntur."
        )
        .font(SANS_REGULAR)
        .size(12)
        .color(p.text_muted)
        .shaping(text::Shaping::Advanced),
    ]
    .spacing(11);

    if let Some(err) = error {
        body = body.push(
            text(format!("⚠ {err}"))
                .font(SANS_SEMIBOLD)
                .size(12)
                .color(p.danger)
                .shaping(text::Shaping::Advanced),
        );
    }

    let submit_label = if is_busy {
        "Exportatur..."
    } else {
        "↑ Exportare (.zip)"
    };
    let can_export = !is_busy && !selected_ids.is_empty();
    let footer = modal_footer(submit_label, Message::SubmitExport, can_export, p);

    container(column![
        header,
        horizontal_rule(1),
        container(body).padding(20),
        horizontal_rule(1),
        footer
    ])
    .width(Length::Fixed(650.0))
    .style(card_style(p, 12.0))
    .into()
}

#[allow(clippy::too_many_arguments)]
fn view_generate_modal<'a>(
    source_lang: LanguageChoice,
    target_lang: LanguageChoice,
    with_interlinear: bool,
    api_key_override: &'a str,
    error: Option<&'a str>,
    prompt_editor: &'a text_editor::Content,
    has_env_api_key: bool,
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
    let header = modal_header("Generare Novum Textum", is_busy, p);
    let sources = LanguageChoice::sources();
    let targets = LanguageChoice::targets();

    let mut body = column![
        field_label("ARGUMENTUM TEXTUS DESIDERATI", p),
        text_editor(prompt_editor)
            .placeholder("Ex. Fabula brevis Aesopi de vulpe et uva...")
            .on_action(Message::GeneratePromptEditorAction)
            .height(Length::Fixed(140.0)),
        row![
            column![
                field_label("LINGUA ORIGINALIS", p),
                pick_list(
                    sources,
                    Some(source_lang),
                    Message::GenerateSourceLangChanged
                )
                .width(Length::Fill)
                .padding(8),
            ]
            .spacing(4)
            .width(Length::Fill),
            column![
                field_label("LINGUA GLOSSARUM", p),
                pick_list(
                    targets,
                    Some(target_lang),
                    Message::GenerateTargetLangChanged
                )
                .width(Length::Fill)
                .padding(8),
            ]
            .spacing(4)
            .width(Length::Fill),
        ]
        .spacing(12),
        checkbox("Interlinearia confestim addere", with_interlinear)
            .on_toggle(Message::GenerateWithInterlinearToggled)
            .size(16)
            .text_size(13),
    ]
    .spacing(12);

    if !has_env_api_key {
        body = body
            .push(field_label(
                "CLAVIS API GEMINI (.env.local non detecta — optionalis hic)",
                p,
            ))
            .push(
                text_input("AIzaSy...", api_key_override)
                    .secure(true)
                    .on_input(Message::GenerateApiKeyChanged)
                    .padding(9)
                    .style(input_style(p)),
            );
    }

    if let Some(err) = error {
        body = body.push(
            text(format!("⚠ {err}"))
                .font(SANS_SEMIBOLD)
                .size(12)
                .color(p.danger)
                .shaping(text::Shaping::Advanced),
        );
    }

    let submit_label = if is_busy { "Generatur..." } else { "Generare" };
    let footer = modal_footer(submit_label, Message::SubmitGenerate, !is_busy, p);

    container(column![
        header,
        horizontal_rule(1),
        container(body).padding(20),
        horizontal_rule(1),
        footer
    ])
    .width(Length::Fixed(560.0))
    .style(card_style(p, 12.0))
    .into()
}

fn view_edit_modal<'a>(
    title: &'a str,
    author: &'a str,
    folder_choice: &'a FolderChoice,
    folders: &'a [TextFolder],
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
    let header = modal_header("Emendare Textum", is_busy, p);
    let folder_choices = FolderChoice::list(folders);
    let body = column![
        field_label("TITULUS", p),
        text_input("Titulus...", title)
            .on_input(Message::EditTitleChanged)
            .padding(9)
            .style(input_style(p)),
        field_label("AUCTOR", p),
        text_input("Auctor...", author)
            .on_input(Message::EditAuthorChanged)
            .padding(9)
            .style(input_style(p)),
        field_label("SCRINIUM", p),
        pick_list(
            folder_choices,
            Some(folder_choice.clone()),
            Message::EditFolderChoiceChanged,
        )
        .width(Length::Fill)
        .padding(8),
    ]
    .spacing(12);

    let footer = modal_footer("Servare", Message::SubmitEditMeta, !is_busy, p);

    container(column![
        header,
        horizontal_rule(1),
        container(body).padding(20),
        horizontal_rule(1),
        footer
    ])
    .width(Length::Fixed(480.0))
    .style(card_style(p, 12.0))
    .into()
}

fn view_create_folder_modal<'a>(
    name: &'a str,
    texts: &'a [TextSummary],
    selected_text_ids: &'a [String],
    error: Option<&'a str>,
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
    let header = modal_header("Novum Scrinium", is_busy, p);

    let mut select_col = column![].spacing(7).width(Length::Fill);
    if texts.is_empty() {
        select_col = select_col.push(
            text("Nulli textus praesto sunt.")
                .font(SANS_REGULAR)
                .size(12)
                .color(p.text_muted),
        );
    } else {
        for t in texts {
            let checked = selected_text_ids.contains(&t.id);
            let id_clone = t.id.clone();
            select_col = select_col.push(
                row![
                    checkbox("", checked)
                        .on_toggle(move |val| Message::ToggleCreateFolderText(id_clone.clone(), val))
                        .size(16),
                    text(format!("{} ({})", t.title, t.author))
                        .font(SANS_REGULAR)
                        .size(13)
                        .shaping(text::Shaping::Advanced),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            );
        }
    }

    let mut body = column![
        field_label("NOMEN SCRINII", p),
        text_input("Ex. Athenaze, De Oratore...", name)
            .on_input(Message::CreateFolderNameChanged)
            .padding(9)
            .style(input_style(p)),
        field_label("TEXTUS STATIM INCLUDENDI (AD ARBITRIUM)", p),
        container(scrollable(select_col).height(Length::Fixed(180.0)))
            .width(Length::Fill)
            .padding(10)
            .style(card_style(p, 8.0)),
    ]
    .spacing(11);

    if let Some(err) = error {
        body = body.push(
            text(format!("⚠ {err}"))
                .font(SANS_SEMIBOLD)
                .size(12)
                .color(p.danger)
                .shaping(text::Shaping::Advanced),
        );
    }

    let footer = modal_footer("Creare", Message::SubmitCreateFolder, !is_busy, p);

    container(column![
        header,
        horizontal_rule(1),
        container(body).padding(20),
        horizontal_rule(1),
        footer
    ])
    .width(Length::Fixed(520.0))
    .style(card_style(p, 12.0))
    .into()
}

fn view_edit_folder_modal<'a>(
    name: &'a str,
    error: Option<&'a str>,
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
    let header = modal_header("Emendare Scrinium", is_busy, p);
    let mut body = column![
        field_label("NOMEN SCRINII", p),
        text_input("Nomen...", name)
            .on_input(Message::EditFolderNameChanged)
            .padding(9)
            .style(input_style(p)),
    ]
    .spacing(12);

    if let Some(err) = error {
        body = body.push(
            text(format!("⚠ {err}"))
                .font(SANS_SEMIBOLD)
                .size(12)
                .color(p.danger)
                .shaping(text::Shaping::Advanced),
        );
    }

    let footer = modal_footer("Servare", Message::SubmitEditFolder, !is_busy, p);

    container(column![
        header,
        horizontal_rule(1),
        container(body).padding(20),
        horizontal_rule(1),
        footer
    ])
    .width(Length::Fixed(460.0))
    .style(card_style(p, 12.0))
    .into()
}

fn view_delete_folder_modal<'a>(
    name: &'a str,
    text_count: usize,
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
    let header = modal_header("Delere Scrinium", is_busy, p);
    let detail = if text_count == 0 {
        "Hoc scrinium vacuum est.".to_string()
    } else {
        format!(
            "{text_count} textus intra hoc scrinium NON delebuntur : ad radicem indicis restituentur."
        )
    };
    let body = column![
        text("Visne vere hoc scrinium delere?")
            .font(SERIF_BOLD)
            .size(19)
            .color(p.text_main)
            .shaping(text::Shaping::Advanced),
        text(format!("« {name} »"))
            .font(SANS_SEMIBOLD)
            .size(14)
            .color(p.accent)
            .shaping(text::Shaping::Advanced),
        text(detail)
            .font(SANS_REGULAR)
            .size(12)
            .color(p.text_muted)
            .shaping(text::Shaping::Advanced),
    ]
    .spacing(8);

    let footer = container(
        row![
            horizontal_space(),
            button(text("Dimittere").font(SANS_SEMIBOLD).size(13))
                .on_press_maybe((!is_busy).then_some(Message::CloseModal))
                .style(btn_secondary(p))
                .padding([8, 16]),
            button(text("Delere").font(SANS_SEMIBOLD).size(13))
                .on_press_maybe((!is_busy).then_some(Message::ConfirmDeleteFolder))
                .style(btn_danger(p))
                .padding([8, 16]),
        ]
        .spacing(10),
    )
    .padding([14, 20]);

    container(column![
        header,
        horizontal_rule(1),
        container(body).padding(22),
        horizontal_rule(1),
        footer
    ])
    .width(Length::Fixed(460.0))
    .style(card_style(p, 12.0))
    .into()
}

fn view_merge_folders_modal<'a>(
    folders: &'a [TextFolder],
    selected_folder_ids: &'a [String],
    use_first_name: bool,
    custom_name: &'a str,
    error: Option<&'a str>,
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
    let header = modal_header("Fondere Scrinia", is_busy, p);

    let mut select_col = column![].spacing(8).width(Length::Fill);
    for f in folders {
        let checked = selected_folder_ids.contains(&f.id);
        let fid_clone = f.id.clone();
        select_col = select_col.push(
            row![
                checkbox("", checked)
                    .on_toggle(move |val| {
                        Message::ToggleMergeFolderSelection(fid_clone.clone(), val)
                    })
                    .size(16),
                text(&f.name)
                    .font(SANS_REGULAR)
                    .size(13)
                    .shaping(text::Shaping::Advanced),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
    }

    let left_pane = column![
        field_label("SCRINIA SELECTA", p),
        scrollable(select_col).height(Length::Fixed(220.0)),
    ]
    .spacing(8)
    .width(Length::FillPortion(5));

    let mut order_col = column![].spacing(6).width(Length::Fill);
    if selected_folder_ids.is_empty() {
        order_col = order_col.push(
            text("Elige duo vel plura scrinia ex indice sinistro...")
                .font(SANS_REGULAR)
                .size(12)
                .color(p.text_muted),
        );
    } else {
        for (idx, fid) in selected_folder_ids.iter().enumerate() {
            let name = folders
                .iter()
                .find(|f| &f.id == fid)
                .map(|f| f.name.as_str())
                .unwrap_or(fid);
            order_col = order_col.push(
                row![
                    text(format!("{}. {}", idx + 1, name))
                        .font(SANS_SEMIBOLD)
                        .size(12)
                        .shaping(text::Shaping::Advanced),
                    horizontal_space(),
                    button(text("↑").size(12).shaping(text::Shaping::Advanced))
                        .on_press_maybe((idx > 0).then_some(Message::MoveMergeFolderUp(idx)))
                        .style(btn_secondary(p))
                        .padding([2, 7]),
                    button(text("↓").size(12).shaping(text::Shaping::Advanced))
                        .on_press_maybe(
                            (idx + 1 < selected_folder_ids.len())
                                .then_some(Message::MoveMergeFolderDown(idx))
                        )
                        .style(btn_secondary(p))
                        .padding([2, 7]),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            );
        }
    }

    let mut right_pane = column![
        field_label("ORDO FUSIONIS", p),
        scrollable(order_col).height(Length::Fixed(110.0)),
        horizontal_rule(1),
        checkbox("Utere nomine primi scrinii", use_first_name)
            .on_toggle(Message::MergeFoldersUseFirstNameToggled)
            .size(15)
            .text_size(13),
    ]
    .spacing(8)
    .width(Length::FillPortion(6));

    if !use_first_name {
        right_pane = right_pane
            .push(field_label("NOMEN SCRINII NOVI", p))
            .push(
                text_input("Ex. Corpus Graecum", custom_name)
                    .on_input(Message::MergeFoldersCustomNameChanged)
                    .padding(8)
                    .style(input_style(p)),
            );
    }

    if let Some(err) = error {
        right_pane = right_pane.push(
            text(format!("⚠ {err}"))
                .font(SANS_SEMIBOLD)
                .size(12)
                .color(p.danger),
        );
    }

    let can_merge = !is_busy && selected_folder_ids.len() >= 2;
    let footer = modal_footer("Fondere", Message::SubmitMergeFolders, can_merge, p);

    container(column![
        header,
        horizontal_rule(1),
        container(row![left_pane, right_pane].spacing(20)).padding(20),
        horizontal_rule(1),
        footer
    ])
    .width(Length::Fixed(680.0))
    .style(card_style(p, 12.0))
    .into()
}

#[allow(clippy::too_many_arguments)]
fn view_merge_modal<'a>(
    texts: &'a [TextSummary],
    selected_ids: &'a [String],
    use_first_meta: bool,
    custom_title: &'a str,
    custom_author: &'a str,
    error: Option<&'a str>,
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
    let header = modal_header("Fondere Textus", is_busy, p);

    // Colonne gauche : sélection des textes
    let mut select_col = column![].spacing(8).width(Length::Fill);
    for t in texts {
        let checked = selected_ids.contains(&t.id);
        let id_clone = t.id.clone();
        select_col = select_col.push(
            row![
                checkbox("", checked)
                    .on_toggle(move |val| Message::ToggleMergeSelection(id_clone.clone(), val))
                    .size(16),
                text(format!("{} ({})", t.title, t.author))
                    .font(SANS_REGULAR)
                    .size(13)
                    .shaping(text::Shaping::Advanced),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
    }

    let left_pane = column![
        field_label("TEXTUS SELECTI", p),
        scrollable(select_col).height(Length::Fixed(240.0)),
    ]
    .spacing(8)
    .width(Length::FillPortion(5));

    // Colonne droite : ordre de fusion + métadonnées
    let mut order_col = column![].spacing(6).width(Length::Fill);
    if selected_ids.is_empty() {
        order_col = order_col.push(
            text("Elige duos vel plures textus ex indice sinistro...")
                .font(SANS_REGULAR)
                .size(12)
                .color(p.text_muted),
        );
    } else {
        for (idx, id) in selected_ids.iter().enumerate() {
            let title = texts
                .iter()
                .find(|t| &t.id == id)
                .map(|t| t.title.as_str())
                .unwrap_or(id);
            order_col = order_col.push(
                row![
                    text(format!("{}. {}", idx + 1, title))
                        .font(SANS_SEMIBOLD)
                        .size(12)
                        .shaping(text::Shaping::Advanced),
                    horizontal_space(),
                    button(
                        text("↑")
                            .size(12)
                            .shaping(text::Shaping::Advanced)
                    )
                    .on_press_maybe((idx > 0).then_some(Message::MoveMergeItemUp(idx)))
                    .style(btn_secondary(p))
                    .padding([2, 7]),
                    button(
                        text("↓")
                            .size(12)
                            .shaping(text::Shaping::Advanced)
                    )
                    .on_press_maybe(
                        (idx + 1 < selected_ids.len())
                            .then_some(Message::MoveMergeItemDown(idx))
                    )
                    .style(btn_secondary(p))
                    .padding([2, 7]),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            );
        }
    }

    let mut right_pane = column![
        field_label("ORDO FUSIONIS", p),
        scrollable(order_col).height(Length::Fixed(110.0)),
        horizontal_rule(1),
        checkbox("Utere titulo et auctore primi textus", use_first_meta)
            .on_toggle(Message::MergeUseFirstMetaToggled)
            .size(15)
            .text_size(13),
    ]
    .spacing(8)
    .width(Length::FillPortion(6));

    if !use_first_meta {
        right_pane = right_pane
            .push(field_label("TITULUS TEXTUS NOVI", p))
            .push(
                text_input("Ex. Opera Combinata", custom_title)
                    .on_input(Message::MergeTitleChanged)
                    .padding(8)
                    .style(input_style(p)),
            )
            .push(field_label("AUCTOR TEXTUS NOVI", p))
            .push(
                text_input("Ex. Authores Varii", custom_author)
                    .on_input(Message::MergeAuthorChanged)
                    .padding(8)
                    .style(input_style(p)),
            );
    }

    if let Some(err) = error {
        right_pane = right_pane.push(
            text(format!("⚠ {err}"))
                .font(SANS_SEMIBOLD)
                .size(12)
                .color(p.danger),
        );
    }

    let can_merge = !is_busy && selected_ids.len() >= 2;
    let footer = modal_footer("Fondere", Message::SubmitMerge, can_merge, p);

    container(column![
        header,
        horizontal_rule(1),
        container(row![left_pane, right_pane].spacing(20)).padding(20),
        horizontal_rule(1),
        footer
    ])
    .width(Length::Fixed(720.0))
    .style(card_style(p, 12.0))
    .into()
}

fn view_delete_modal<'a>(title: &'a str, is_busy: bool, p: Palette) -> Element<'a, Message> {
    let header = modal_header("Delere Textum", is_busy, p);
    let body = column![
        text("Visne vere hunc textum delere?")
            .font(SERIF_BOLD)
            .size(19)
            .color(p.text_main)
            .shaping(text::Shaping::Advanced),
        text(format!("« {title} »"))
            .font(SANS_SEMIBOLD)
            .size(14)
            .color(p.accent)
            .shaping(text::Shaping::Advanced),
    ]
    .spacing(8);

    let footer = container(
        row![
            horizontal_space(),
            button(text("Dimittere").font(SANS_SEMIBOLD).size(13))
                .on_press_maybe((!is_busy).then_some(Message::CloseModal))
                .style(btn_secondary(p))
                .padding([8, 16]),
            button(text("Delere").font(SANS_SEMIBOLD).size(13))
                .on_press_maybe((!is_busy).then_some(Message::ConfirmDeleteText))
                .style(btn_danger(p))
                .padding([8, 16]),
        ]
        .spacing(10),
    )
    .padding([14, 20]);

    container(column![
        header,
        horizontal_rule(1),
        container(body).padding(22),
        horizontal_rule(1),
        footer
    ])
    .width(Length::Fixed(440.0))
    .style(card_style(p, 12.0))
    .into()
}

fn view_update_modal<'a>(
    checking: bool,
    downloading: bool,
    status_note: Option<&'a str>,
    error: Option<&'a str>,
    available_update: Option<&'a UpdateInfo>,
    storage_layout: &'a AppStorageLayout,
    p: Palette,
) -> Element<'a, Message> {
    let busy = checking || downloading;
    let header = modal_header("Renovatio Programmatis", busy, p);

    let data_safety_box = container(
        column![
            text("TUTELA TABULARIORUM (DATABASE)")
                .font(SANS_SEMIBOLD)
                .size(10)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
            text(format!(
                "Modus : {}   •   Versio praesens : v{APP_VERSION}",
                storage_layout.mode.label_latin()
            ))
            .font(SANS_SEMIBOLD)
            .size(12)
            .color(p.text_main)
            .shaping(text::Shaping::Advanced),
            text(format!(
                "Tabularium intactum : {}",
                storage_layout.db_path.display()
            ))
            .font(SANS_REGULAR)
            .size(11)
            .color(p.text_muted)
            .shaping(text::Shaping::Advanced),
            text(
                "Omnes textus, glosae interlineares et progressus Leitner extra fasciculum exsecutabilem servantur : nulla renovatio data tua delebit."
            )
            .font(SANS_REGULAR)
            .size(11)
            .color(p.text_muted)
            .shaping(text::Shaping::Advanced),
        ]
        .spacing(4),
    )
    .width(Length::Fill)
    .padding(12)
    .style(badge_style(p, false));

    let mut body_col = column![data_safety_box].spacing(12).width(Length::Fill);

    if checking {
        body_col = body_col.push(
            text("Inquiritur nova versio in GitHub Releases...")
                .font(SANS_SEMIBOLD)
                .size(14)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
        );
    } else if let Some(upd) = available_update {
        let asset_summary = if let Some(asset) = &upd.platform_asset {
            let mb = (asset.size as f64) / (1024.0 * 1024.0);
            let sha_tag = if upd.checksum_asset.is_some() {
                "cum signo SHA-256"
            } else {
                "sine tabula SHA-256"
            };
            if asset.size > 0 {
                format!("Fasciculus : {} ({mb:.1} MB, {sha_tag})", asset.name)
            } else {
                format!("Fasciculus : {} ({sha_tag})", asset.name)
            }
        } else {
            "Fasciculus automaticus non inventus pro hoc systemate (aperi paginam GitHub)."
                .to_string()
        };

        let notes_text = if upd.release_notes.is_empty() {
            "Nullae adnotationes versionis additae sunt."
        } else {
            upd.release_notes.as_str()
        };

        body_col = body_col
            .push(
                container(
                    column![
                        text(format!("NOVA VERSIO PRAESTO EST : v{}", upd.latest_version))
                            .font(SANS_SEMIBOLD)
                            .size(12)
                            .color(p.accent)
                            .shaping(text::Shaping::Advanced),
                        text(&upd.title)
                            .font(SERIF_BOLD)
                            .size(20)
                            .color(p.text_main)
                            .shaping(text::Shaping::Advanced),
                        text(asset_summary)
                            .font(SANS_REGULAR)
                            .size(12)
                            .color(p.text_muted)
                            .shaping(text::Shaping::Advanced),
                    ]
                    .spacing(4),
                )
                .width(Length::Fill)
                .padding(12)
                .style(badge_style(p, true)),
            )
            .push(field_label("MUTATIONES & NOVITATES", p))
            .push(
                container(
                    scrollable(
                        text(notes_text)
                            .font(SANS_REGULAR)
                            .size(13)
                            .color(p.text_main)
                            .shaping(text::Shaping::Advanced),
                    )
                    .height(Length::Fixed(130.0))
                    .width(Length::Fill),
                )
                .padding(12)
                .width(Length::Fill)
                .style(card_style(p, 8.0)),
            );
    } else {
        body_col = body_col.push(
            text(format!(
                "Iam recentissima versione uteris (v{APP_VERSION})."
            ))
            .font(SANS_SEMIBOLD)
            .size(14)
            .color(p.success)
            .shaping(text::Shaping::Advanced),
        );
    }

    if downloading {
        body_col = body_col.push(
            text("Depromitur fasciculus institutionis et verificatur signum SHA-256...")
                .font(SANS_SEMIBOLD)
                .size(13)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
        );
    }

    if let Some(note) = status_note {
        body_col = body_col.push(
            text(note)
                .font(SANS_SEMIBOLD)
                .size(13)
                .color(p.success)
                .shaping(text::Shaping::Advanced),
        );
    }

    if let Some(err) = error {
        body_col = body_col.push(
            text(err)
                .font(SANS_SEMIBOLD)
                .size(13)
                .color(p.danger)
                .shaping(text::Shaping::Advanced),
        );
    }

    let mut footer_row = row![
        button(
            text("Aperire Dossier Datorum")
                .font(SANS_SEMIBOLD)
                .size(12)
                .shaping(text::Shaping::Advanced),
        )
        .on_press(Message::OpenUserDataDir)
        .style(btn_secondary(p))
        .padding([8, 12]),
        horizontal_space(),
        button(
            text("Dimittere")
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced),
        )
        .on_press_maybe((!busy).then_some(Message::CloseModal))
        .style(btn_secondary(p))
        .padding([8, 14]),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if let Some(upd) = available_update {
        footer_row = footer_row.push(
            button(
                text("Aperire Paginam")
                    .font(SANS_SEMIBOLD)
                    .size(13)
                    .shaping(text::Shaping::Advanced),
            )
            .on_press(Message::OpenReleaseWebPage)
            .style(btn_secondary(p))
            .padding([8, 14]),
        );

        if upd.platform_asset.is_some() {
            footer_row = footer_row.push(
                button(
                    text(if downloading {
                        "Renovatur..."
                    } else {
                        "↓ Depromere & Renovare"
                    })
                    .font(SANS_SEMIBOLD)
                    .size(13)
                    .shaping(text::Shaping::Advanced),
                )
                .on_press_maybe((!busy).then_some(Message::StartAssistedUpdate))
                .style(btn_primary(p))
                .padding([8, 16]),
            );
        }
    } else {
        footer_row = footer_row.push(
            button(
                text(if checking {
                    "Inquiritur..."
                } else {
                    "↺ Inquirere Versionem"
                })
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced),
            )
            .on_press_maybe((!busy).then_some(Message::CheckForUpdatesNow))
            .style(btn_primary(p))
            .padding([8, 16]),
        );
    }

    container(column![
        header,
        horizontal_rule(1),
        container(body_col).padding(20),
        horizontal_rule(1),
        container(footer_row).padding([14, 20]),
    ])
    .width(Length::Fixed(610.0))
    .style(card_style(p, 12.0))
    .into()
}

fn modal_header<'a>(title: &'static str, is_busy: bool, p: Palette) -> Element<'a, Message> {
    container(
        row![
            text(title)
                .font(SERIF_BOLD)
                .size(21)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
            horizontal_space(),
            button(
                text("×")
                    .font(SANS_SEMIBOLD)
                    .size(18)
                    .shaping(text::Shaping::Advanced),
            )
            .on_press_maybe((!is_busy).then_some(Message::CloseModal))
            .style(btn_secondary(p))
            .padding([2, 10]),
        ]
        .align_y(Alignment::Center),
    )
    .padding([16, 20])
    .into()
}

fn modal_footer<'a>(
    submit_label: &'static str,
    submit_msg: Message,
    enabled: bool,
    p: Palette,
) -> Element<'a, Message> {
    container(
        row![
            horizontal_space(),
            button(text("Dimittere").font(SANS_SEMIBOLD).size(13))
                .on_press(Message::CloseModal)
                .style(btn_secondary(p))
                .padding([8, 16]),
            button(
                text(submit_label)
                    .font(SANS_SEMIBOLD)
                    .size(13)
                    .shaping(text::Shaping::Advanced)
            )
            .on_press_maybe(enabled.then_some(submit_msg))
            .style(btn_primary(p))
            .padding([8, 18]),
        ]
        .spacing(10),
    )
    .padding([14, 20])
    .into()
}

fn field_label<'a>(label: &'static str, p: Palette) -> Element<'a, Message> {
    text(label)
        .font(SANS_SEMIBOLD)
        .size(11)
        .color(p.text_muted)
        .shaping(text::Shaping::Advanced)
        .into()
}
