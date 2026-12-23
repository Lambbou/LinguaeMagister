use std::collections::HashSet;

use iced::mouse;
use iced::widget::{
    button, column, container, horizontal_rule, horizontal_space, mouse_area, row, scrollable,
    text, vertical_space,
};
use iced::{Alignment, Color, Element, Length};

use magister_core::languages::get_language_label;
use magister_core::text_ops::is_pure_punctuation;
use magister_core::{
    build_library_tree, Paragraph, TextDocument, TextFolder, TextSummary, Token, TopLevelEntry,
};

use crate::state::{DragItem, DragState, DropTarget, HoverZone};
use crate::theme::{
    badge_style, btn_danger, btn_primary, btn_secondary, card_style, drop_indicator_line_style,
    empty_folder_drop_style, folder_children_guide_style, folder_header_style,
    sidebar_text_card_style, surface_main, surface_sidebar, surface_topbar, Palette, SANS_REGULAR,
    SANS_SEMIBOLD, SERIF_BOLD, SERIF_ITALIC, SERIF_REGULAR,
};
use crate::Message;

pub struct ReaderViewProps<'a> {
    pub folders: &'a [TextFolder],
    pub expanded_folders: &'a HashSet<String>,
    pub drag_state: Option<&'a DragState>,
    pub texts: &'a [TextSummary],
    pub selected_text: Option<&'a TextDocument>,
    pub show_interlinear: bool,
    pub font_size: f32,
    pub is_busy: bool,
    pub busy_label: Option<&'a str>,
    pub status_error: Option<&'a str>,
    pub status_notice: Option<&'a str>,
    pub palette: Palette,
}

/// Vue complète `Lectio Litterarum` : bandeau latéral `Index Textuum` + barre d'outils + lecteur interlinéaire.
pub fn view_reader<'a>(props: ReaderViewProps<'a>) -> Element<'a, Message> {
    let p = props.palette;
    let sidebar = view_sidebar(
        props.folders,
        props.expanded_folders,
        props.drag_state,
        props.texts,
        props.selected_text.map(|d| d.id.as_str()),
        props.is_busy,
        p,
    );
    let topbar = view_reader_topbar(&props);
    let reading_body = view_reading_pane(&props);

    let mut right_col = column![topbar].width(Length::Fill).height(Length::Fill);

    if let Some(err) = props.status_error {
        let banner = container(
            row![
                text(format!("⚠ {err}"))
                    .font(SANS_SEMIBOLD)
                    .size(13)
                    .color(p.danger)
                    .shaping(text::Shaping::Advanced),
                horizontal_space(),
                button(text("Dimittere").size(12))
                    .on_press(Message::DismissError)
                    .style(btn_danger(p))
                    .padding([4, 10]),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([10, 20])
        .style(card_style(p, 0.0));
        right_col = right_col.push(banner);
    }

    if let Some(notice) = props.status_notice {
        let banner = container(
            row![
                text(notice)
                    .font(SANS_SEMIBOLD)
                    .size(13)
                    .color(p.success)
                    .shaping(text::Shaping::Advanced),
                horizontal_space(),
                button(text("Dimittere").size(12))
                    .on_press(Message::DismissNotice)
                    .style(btn_secondary(p))
                    .padding([4, 10]),
            ]
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([10, 20])
        .style(card_style(p, 0.0));
        right_col = right_col.push(banner);
    }

    right_col = right_col.push(reading_body);

    row![sidebar, container(right_col).style(surface_main(p))]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn view_sidebar<'a>(
    folders: &'a [TextFolder],
    expanded_folders: &'a HashSet<String>,
    drag_state: Option<&'a DragState>,
    texts: &'a [TextSummary],
    selected_id: Option<&'a str>,
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
    let archive_actions = row![
        button(
            text("↑ Exportare (.zip)")
                .font(SANS_SEMIBOLD)
                .size(11)
                .shaping(text::Shaping::Advanced),
        )
        .width(Length::Fill)
        .padding([5, 8])
        .on_press_maybe((!is_busy && !texts.is_empty()).then_some(Message::OpenExportModal))
        .style(btn_secondary(p)),
        button(
            text("↓ Importare (.zip)")
                .font(SANS_SEMIBOLD)
                .size(11)
                .shaping(text::Shaping::Advanced),
        )
        .width(Length::Fill)
        .padding([5, 8])
        .on_press_maybe((!is_busy).then_some(Message::OpenArchiveImportModal))
        .style(btn_secondary(p)),
    ]
    .spacing(6)
    .width(Length::Fill);

    let active_drag = drag_state.filter(|d| d.active);
    let drag_hint: Option<String> = active_drag.map(|ds| match &ds.item {
        DragItem::Text(tid) => {
            let title = texts
                .iter()
                .find(|t| &t.id == tid)
                .map(|t| t.title.as_str())
                .unwrap_or("textus");
            format!("↕ Trahis : « {title} » — dimitte ad ponendum")
        }
        DragItem::Folder(fid) => {
            let name = folders
                .iter()
                .find(|f| &f.id == fid)
                .map(|f| f.name.as_str())
                .unwrap_or("scrinium");
            format!("↕ Trahis : « {name} » — dimitte ad ponendum")
        }
    });

    let subtitle: Element<'a, Message> = if let Some(hint) = drag_hint {
        container(
            text(hint)
                .font(SANS_SEMIBOLD)
                .size(11)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
        )
        .width(Length::Fill)
        .padding([4, 8])
        .style(badge_style(p, true))
        .into()
    } else {
        text(format!("{} textus • {} scrinia", texts.len(), folders.len()))
            .font(SANS_REGULAR)
            .size(12)
            .color(p.text_muted)
            .shaping(text::Shaping::Advanced)
            .into()
    };

    let folder_actions = row![
        button(
            text("+ Novum Scrinium")
                .font(SANS_SEMIBOLD)
                .size(11)
                .shaping(text::Shaping::Advanced)
        )
        .width(Length::Fill)
        .on_press_maybe((!is_busy).then_some(Message::OpenCreateFolderModal))
        .style(btn_secondary(p))
        .padding([5, 8]),
        button(
            text("⇄ Scrinia")
                .font(SANS_SEMIBOLD)
                .size(11)
                .shaping(text::Shaping::Advanced)
        )
        .on_press_maybe((!is_busy && folders.len() >= 2).then_some(Message::OpenMergeFoldersModal))
        .style(btn_secondary(p))
        .padding([5, 10]),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let header = container(
        column![
            text("Index Textuum")
                .font(SERIF_BOLD)
                .size(22)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
            subtitle,
            vertical_space().height(4),
            archive_actions,
            folder_actions,
        ]
        .spacing(4),
    )
    .width(Length::Fill)
    .padding([16, 18]);

    let tree = build_library_tree(folders, texts);
    let top_len = tree.len();

    let list_content: Element<'a, Message> = if tree.is_empty() {
        container(
            column![
                text("Nulli textus")
                    .font(SERIF_BOLD)
                    .size(20)
                    .color(p.text_main),
                text("Importa vel genera textum novum.")
                    .font(SANS_REGULAR)
                    .size(13)
                    .color(p.text_muted),
            ]
            .spacing(6)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(32)
        .center_x(Length::Fill)
        .into()
    } else {
        let mut items_col = column![].spacing(0).padding([8, 12]).width(Length::Fill);

        for (top_idx, entry) in tree.into_iter().enumerate() {
            items_col = items_col.push(view_drop_slot(
                HoverZone::TopSlot(top_idx),
                DropTarget::TopLevelAt(top_idx),
                active_drag,
                p,
            ));

            match entry {
                TopLevelEntry::Text(item) => {
                    items_col = items_col.push(view_sidebar_text_card(
                        item,
                        selected_id == Some(item.id.as_str()),
                        is_busy,
                        active_drag,
                        TextCardContext::TopLevel { top_idx },
                        p,
                    ));
                }
                TopLevelEntry::Folder { folder, texts: children } => {
                    let is_expanded = expanded_folders.contains(&folder.id);
                    items_col = items_col.push(view_folder_block(
                        folder,
                        &children,
                        top_idx,
                        is_expanded,
                        selected_id,
                        is_busy,
                        active_drag,
                        p,
                    ));
                }
            }
        }

        items_col = items_col.push(view_drop_slot(
            HoverZone::TopSlot(top_len),
            DropTarget::TopLevelAt(top_len),
            active_drag,
            p,
        ));

        let bottom_target = DropTarget::TopLevelAt(top_len);
        let bottom_zone = HoverZone::SidebarBottom;
        let mut bottom_area = mouse_area(
            container(vertical_space().height(Length::Fixed(36.0))).width(Length::Fill),
        )
        .on_release(Message::DragReleased);
        if active_drag.is_some() {
            let z = bottom_zone.clone();
            let t = bottom_target.clone();
            bottom_area = bottom_area
                .on_move(move |_| Message::DragHoverZone {
                    zone: z.clone(),
                    target: t.clone(),
                })
                .on_exit(Message::DragLeaveZone(bottom_zone))
                .interaction(mouse::Interaction::Grabbing);
        }
        items_col = items_col.push(bottom_area);

        scrollable(items_col)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    };

    container(column![header, horizontal_rule(1), list_content])
        .width(Length::Fixed(360.0))
        .height(Length::Fill)
        .style(surface_sidebar(p))
        .into()
}

#[derive(Clone)]
enum TextCardContext {
    TopLevel {
        top_idx: usize,
    },
    InFolder {
        folder_id: String,
        folder_idx: usize,
        parent_top_idx: usize,
    },
}

fn view_drop_slot<'a>(
    zone: HoverZone,
    target: DropTarget,
    active_drag: Option<&'a DragState>,
    p: Palette,
) -> Element<'a, Message> {
    let is_active_target =
        active_drag.and_then(|d| d.hovered_target.as_ref()) == Some(&target);
    let line = container(vertical_space().height(Length::Fixed(3.0)))
        .width(Length::Fill)
        .style(drop_indicator_line_style(p, is_active_target));
    let slot_box = container(line)
        .width(Length::Fill)
        .height(Length::Fixed(10.0))
        .center_y(Length::Fixed(10.0));

    let mut area = mouse_area(slot_box).on_release(Message::DragReleased);
    if active_drag.is_some() {
        let can_accept = !matches!(
            (active_drag.map(|d| &d.item), &target),
            (Some(DragItem::Folder(_)), DropTarget::IntoFolderAt { .. })
                | (Some(DragItem::Folder(_)), DropTarget::IntoFolderEnd(_))
        );
        if can_accept {
            let z = zone.clone();
            let t = target;
            area = area
                .on_move(move |_| Message::DragHoverZone {
                    zone: z.clone(),
                    target: t.clone(),
                })
                .on_exit(Message::DragLeaveZone(zone))
                .interaction(mouse::Interaction::Grabbing);
        }
    }
    area.into()
}

#[allow(clippy::too_many_arguments)]
fn view_folder_block<'a>(
    folder: &'a TextFolder,
    children: &[&'a TextSummary],
    top_idx: usize,
    is_expanded: bool,
    selected_id: Option<&'a str>,
    is_busy: bool,
    active_drag: Option<&'a DragState>,
    p: Palette,
) -> Element<'a, Message> {
    let fid = folder.id.clone();
    let is_dragging_source = active_drag.is_some_and(
        |d| matches!(&d.item, DragItem::Folder(dfid) if dfid == &folder.id),
    );
    let is_drop_into = active_drag.is_some_and(|d| {
        matches!(&d.hovered_target, Some(DropTarget::IntoFolderEnd(tfid)) if tfid == &folder.id)
    });
    let is_merge_target = active_drag.is_some_and(|d| {
        matches!(&d.hovered_target, Some(DropTarget::MergeFolderInto(tfid)) if tfid == &folder.id)
    });

    let chevron = if is_expanded { "▾" } else { "▸" };
    let count_label = if is_merge_target {
        "⇄ Fondere in hoc scrinium".to_string()
    } else if is_drop_into {
        "↓ In scrinium ponere".to_string()
    } else {
        format!("{} textus", children.len())
    };

    let edit_btn = button(text("✎").size(12).shaping(text::Shaping::Advanced))
        .on_press_maybe((!is_busy).then(|| Message::OpenEditFolderModal(folder.id.clone())))
        .style(btn_secondary(p))
        .padding([2, 6]);

    let del_btn = button(
        text("×")
            .font(SANS_SEMIBOLD)
            .size(14)
            .shaping(text::Shaping::Advanced),
    )
    .on_press_maybe((!is_busy).then(|| {
        Message::OpenDeleteFolderConfirm(folder.id.clone(), folder.name.clone(), children.len())
    }))
    .style(btn_danger(p))
    .padding([1, 6]);

    let header_card = container(
        column![
            row![
                text("⋮⋮")
                    .font(SANS_REGULAR)
                    .size(13)
                    .color(p.text_muted)
                    .shaping(text::Shaping::Advanced),
                text(chevron)
                    .font(SANS_SEMIBOLD)
                    .size(14)
                    .color(p.accent)
                    .shaping(text::Shaping::Advanced),
                text("▤")
                    .font(SANS_REGULAR)
                    .size(13)
                    .color(p.accent)
                    .shaping(text::Shaping::Advanced),
                text(&folder.name)
                    .font(SERIF_BOLD)
                    .size(16)
                    .color(p.text_main)
                    .width(Length::Fill)
                    .shaping(text::Shaping::Advanced),
                row![edit_btn, del_btn].spacing(4).align_y(Alignment::Center),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            container(
                text(count_label)
                    .font(SANS_SEMIBOLD)
                    .size(10)
                    .shaping(text::Shaping::Advanced),
            )
            .padding([2, 6])
            .style(badge_style(p, is_drop_into || is_merge_target)),
        ]
        .spacing(4)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([9, 10])
    .style(folder_header_style(
        p,
        is_expanded,
        is_drop_into,
        is_merge_target,
        is_dragging_source,
    ));

    let mut header_area = mouse_area(header_card)
        .on_release(Message::DragReleased)
        .interaction(if active_drag.is_some() {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::Pointer
        });

    if !is_busy {
        header_area = header_area.on_press(Message::DragPointerDown(DragItem::Folder(fid.clone())));
    }

    if let Some(drag) = active_drag {
        if !is_dragging_source {
            let zone = HoverZone::FolderHeader(fid.clone());
            let z_move = zone.clone();
            let fid_move = fid.clone();
            let dragged_is_folder = matches!(&drag.item, DragItem::Folder(_));
            header_area = header_area
                .on_move(move |pos| {
                    let target = if dragged_is_folder {
                        if pos.y < 14.0 {
                            DropTarget::TopLevelAt(top_idx)
                        } else if pos.y > 38.0 {
                            DropTarget::TopLevelAt(top_idx + 1)
                        } else {
                            DropTarget::MergeFolderInto(fid_move.clone())
                        }
                    } else if pos.y < 12.0 {
                        DropTarget::TopLevelAt(top_idx)
                    } else if !is_expanded && pos.y > 40.0 {
                        DropTarget::TopLevelAt(top_idx + 1)
                    } else {
                        DropTarget::IntoFolderEnd(fid_move.clone())
                    };
                    Message::DragHoverZone {
                        zone: z_move.clone(),
                        target,
                    }
                })
                .on_exit(Message::DragLeaveZone(zone));
        }
    }

    let mut block_col = column![header_area].spacing(0).width(Length::Fill);

    if is_expanded {
        let mut children_col = column![].spacing(0).width(Length::Fill);

        if children.is_empty() {
            let empty_target = DropTarget::IntoFolderEnd(fid.clone());
            let is_empty_hover = active_drag
                .is_some_and(|d| d.hovered_target.as_ref() == Some(&empty_target));
            let empty_box = container(
                text("Scrinium vacuum — trahe textus hic")
                    .font(SANS_REGULAR)
                    .size(11)
                    .shaping(text::Shaping::Advanced),
            )
            .width(Length::Fill)
            .padding([10, 10])
            .center_x(Length::Fill)
            .style(empty_folder_drop_style(p, is_empty_hover));

            let mut empty_area = mouse_area(empty_box).on_release(Message::DragReleased);
            if active_drag.is_some_and(|d| matches!(&d.item, DragItem::Text(_))) {
                let z = HoverZone::FolderEmpty(fid.clone());
                let t = empty_target;
                empty_area = empty_area
                    .on_move(move |_| Message::DragHoverZone {
                        zone: z.clone(),
                        target: t.clone(),
                    })
                    .on_exit(Message::DragLeaveZone(HoverZone::FolderEmpty(fid.clone())))
                    .interaction(mouse::Interaction::Grabbing);
            }
            children_col = children_col.push(container(empty_area).padding([6, 0]));
        } else {
            for (folder_idx, child) in children.iter().enumerate() {
                children_col = children_col.push(view_drop_slot(
                    HoverZone::FolderSlot(fid.clone(), folder_idx),
                    DropTarget::IntoFolderAt {
                        folder_id: fid.clone(),
                        slot: folder_idx,
                    },
                    active_drag,
                    p,
                ));
                children_col = children_col.push(view_sidebar_text_card(
                    child,
                    selected_id == Some(child.id.as_str()),
                    is_busy,
                    active_drag,
                    TextCardContext::InFolder {
                        folder_id: fid.clone(),
                        folder_idx,
                        parent_top_idx: top_idx,
                    },
                    p,
                ));
            }
            children_col = children_col.push(view_drop_slot(
                HoverZone::FolderSlot(fid.clone(), children.len()),
                DropTarget::IntoFolderAt {
                    folder_id: fid.clone(),
                    slot: children.len(),
                },
                active_drag,
                p,
            ));
        }

        let indented = row![
            container(vertical_space().height(Length::Fill))
                .width(Length::Fixed(2.0))
                .style(folder_children_guide_style(p)),
            container(children_col)
                .width(Length::Fill)
                .padding(iced::Padding {
                    top: 2.0,
                    right: 0.0,
                    bottom: 2.0,
                    left: 10.0,
                }),
        ]
        .height(Length::Shrink)
        .padding(iced::Padding {
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: 12.0,
        });

        block_col = block_col.push(indented);
    }

    block_col.into()
}

fn view_sidebar_text_card<'a>(
    item: &'a TextSummary,
    is_selected: bool,
    is_busy: bool,
    active_drag: Option<&'a DragState>,
    ctx: TextCardContext,
    p: Palette,
) -> Element<'a, Message> {
    let is_dragging_source = active_drag
        .is_some_and(|d| matches!(&d.item, DragItem::Text(dtid) if dtid == &item.id));

    let lang_badge = container(
        text(get_language_label(&item.source_language))
            .font(SANS_SEMIBOLD)
            .size(11)
            .shaping(text::Shaping::Advanced),
    )
    .padding([3, 7])
    .style(badge_style(p, false));

    let mut badges: Vec<Element<'a, Message>> = vec![lang_badge.into()];
    if item.has_interlinear {
        badges.push(
            container(
                text("INTERLINEARIA")
                    .font(SANS_SEMIBOLD)
                    .size(10)
                    .shaping(text::Shaping::Advanced),
            )
            .padding([3, 7])
            .style(badge_style(p, true))
            .into(),
        );
    }

    let edit_btn = button(text("✎").size(13).shaping(text::Shaping::Advanced))
        .on_press_maybe((!is_busy).then(|| Message::OpenEditModal(item.id.clone())))
        .style(btn_secondary(p))
        .padding([2, 7]);

    let del_btn = button(
        text("×")
            .font(SANS_SEMIBOLD)
            .size(15)
            .shaping(text::Shaping::Advanced),
    )
    .on_press_maybe(
        (!is_busy).then(|| Message::OpenDeleteConfirm(item.id.clone(), item.title.clone())),
    )
    .style(btn_danger(p))
    .padding([1, 7]);

    let top_row = row![
        text("⋮⋮")
            .font(SANS_REGULAR)
            .size(13)
            .color(p.text_muted)
            .shaping(text::Shaping::Advanced),
        text(&item.title)
            .font(SERIF_BOLD)
            .size(16)
            .color(p.text_main)
            .width(Length::Fill)
            .shaping(text::Shaping::Advanced),
        row![edit_btn, del_btn].spacing(4).align_y(Alignment::Center),
    ]
    .spacing(6)
    .align_y(Alignment::Start);

    let card_inner = column![
        top_row,
        text(format!(
            "{} • {} verba",
            if item.author.trim().is_empty() {
                "Incertus Auctor"
            } else {
                &item.author
            },
            item.word_count
        ))
        .font(SANS_REGULAR)
        .size(12)
        .color(p.text_muted)
        .shaping(text::Shaping::Advanced),
        vertical_space().height(4),
        row(badges).spacing(6).wrap(),
    ]
    .spacing(3)
    .width(Length::Fill);

    let card = container(card_inner)
        .width(Length::Fill)
        .padding(11)
        .style(sidebar_text_card_style(p, is_selected, is_dragging_source));

    let mut area = mouse_area(card)
        .on_release(Message::DragReleased)
        .interaction(if active_drag.is_some() {
            mouse::Interaction::Grabbing
        } else {
            mouse::Interaction::Pointer
        });

    if !is_busy {
        area = area.on_press(Message::DragPointerDown(DragItem::Text(item.id.clone())));
    }

    if let Some(drag) = active_drag {
        if !is_dragging_source {
            let dragged_is_folder = matches!(&drag.item, DragItem::Folder(_));
            let zone = match &ctx {
                TextCardContext::TopLevel { .. } => HoverZone::TopTextCard(item.id.clone()),
                TextCardContext::InFolder { folder_id, .. } => {
                    HoverZone::FolderTextCard(folder_id.clone(), item.id.clone())
                }
            };
            let z_move = zone.clone();
            let ctx_move = ctx;
            area = area
                .on_move(move |pos| {
                    let after = pos.y >= 38.0;
                    let target = match &ctx_move {
                        TextCardContext::TopLevel { top_idx } => {
                            DropTarget::TopLevelAt(if after { *top_idx + 1 } else { *top_idx })
                        }
                        TextCardContext::InFolder {
                            folder_id,
                            folder_idx,
                            parent_top_idx,
                        } => {
                            if dragged_is_folder {
                                DropTarget::TopLevelAt(if after {
                                    *parent_top_idx + 1
                                } else {
                                    *parent_top_idx
                                })
                            } else {
                                DropTarget::IntoFolderAt {
                                    folder_id: folder_id.clone(),
                                    slot: if after {
                                        *folder_idx + 1
                                    } else {
                                        *folder_idx
                                    },
                                }
                            }
                        }
                    };
                    Message::DragHoverZone {
                        zone: z_move.clone(),
                        target,
                    }
                })
                .on_exit(Message::DragLeaveZone(zone));
        }
    }

    area.into()
}

fn view_reader_topbar<'a>(props: &ReaderViewProps<'a>) -> Element<'a, Message> {
    let p = props.palette;
    let can_act = !props.is_busy;

    let left_controls = row![
        button(
            text("+ Importare Textum")
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced)
        )
        .on_press_maybe(can_act.then_some(Message::OpenImportModal))
        .style(btn_primary(p))
        .padding([8, 13]),
        button(
            text("📷 Ex Imaginibus")
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced)
        )
        .on_press_maybe(can_act.then_some(Message::OpenPhotoImportModal))
        .style(btn_primary(p))
        .padding([8, 13]),
        button(
            text("✦ Generare Novum")
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced)
        )
        .on_press_maybe(can_act.then_some(Message::OpenGenerateModal))
        .style(btn_primary(p))
        .padding([8, 13]),
        button(
            text("⇄ Fondere Textus")
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced)
        )
        .on_press_maybe((can_act && props.texts.len() >= 2).then_some(Message::OpenMergeModal))
        .style(btn_primary(p))
        .padding([8, 13]),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut right_controls = row![].spacing(8).align_y(Alignment::Center);

    if let Some(busy_msg) = props.busy_label {
        right_controls = right_controls.push(
            text(busy_msg)
                .font(SANS_SEMIBOLD)
                .size(13)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
        );
    }

    if let Some(doc) = props.selected_text {
        // Contrôles de taille typographique
        right_controls = right_controls
            .push(
                button(text("A-").font(SANS_SEMIBOLD).size(12))
                    .on_press(Message::AdjustFontSize(-2.0))
                    .style(btn_secondary(p))
                    .padding([6, 10]),
            )
            .push(
                button(text("A+").font(SANS_SEMIBOLD).size(12))
                    .on_press(Message::AdjustFontSize(2.0))
                    .style(btn_secondary(p))
                    .padding([6, 10]),
            );

        if doc.has_interlinear {
            let toggle_label = if props.show_interlinear {
                "Occultare Interlinearia"
            } else {
                "Monstrare Interlinearia"
            };
            right_controls = right_controls.push(
                button(
                    text(toggle_label)
                        .font(SANS_SEMIBOLD)
                        .size(13)
                        .shaping(text::Shaping::Advanced),
                )
                .on_press(Message::ToggleInterlinear)
                .style(btn_secondary(p))
                .padding([8, 14]),
            );
        } else {
            right_controls = right_controls.push(
                button(
                    text("Addere Interlinearia")
                        .font(SANS_SEMIBOLD)
                        .size(13)
                        .shaping(text::Shaping::Advanced),
                )
                .on_press_maybe(can_act.then_some(Message::RequestGlossCurrentText))
                .style(btn_secondary(p))
                .padding([8, 14]),
            );
        }
    }

    container(
        row![left_controls, horizontal_space(), right_controls]
            .align_y(Alignment::Center)
            .padding([0, 24]),
    )
    .width(Length::Fill)
    .height(Length::Fixed(64.0))
    .align_y(Alignment::Center)
    .style(surface_topbar(p))
    .into()
}

fn view_reading_pane<'a>(props: &ReaderViewProps<'a>) -> Element<'a, Message> {
    let p = props.palette;

    let Some(doc) = props.selected_text else {
        return container(
            column![
                text("Nihil textus lectus est")
                    .font(SERIF_BOLD)
                    .size(26)
                    .color(p.text_main)
                    .shaping(text::Shaping::Advanced),
                text("Elige textum ex indice ad legendum, aut novum adde.")
                    .font(SANS_REGULAR)
                    .size(15)
                    .color(p.text_muted)
                    .shaping(text::Shaping::Advanced),
            ]
            .spacing(8)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into();
    };

    let article_header = column![
        text(&doc.title)
            .font(SERIF_BOLD)
            .size(36)
            .color(p.text_main)
            .shaping(text::Shaping::Advanced),
        text(format!(
            "auctore {}",
            if doc.author.trim().is_empty() {
                "Incerto"
            } else {
                &doc.author
            }
        ))
        .font(SERIF_ITALIC)
        .size(19)
        .color(p.text_muted)
        .shaping(text::Shaping::Advanced),
        vertical_space().height(12),
        horizontal_rule(1),
    ]
    .spacing(6)
    .width(Length::Fill);

    let mut paragraphs_col = column![].spacing(26).width(Length::Fill);
    for para in &doc.content {
        paragraphs_col = paragraphs_col.push(view_interlinear_paragraph(
            para,
            props.show_interlinear,
            props.font_size,
            p,
        ));
    }

    let continue_label = if props.is_busy {
        "Operatio in cursu..."
    } else {
        "✦ Generare sequentia"
    };

    let footer = column![
        vertical_space().height(16),
        horizontal_rule(1),
        vertical_space().height(12),
        container(
            button(
                text(continue_label)
                    .font(SANS_SEMIBOLD)
                    .size(14)
                    .shaping(text::Shaping::Advanced),
            )
            .on_press_maybe((!props.is_busy).then_some(Message::RequestContinueCurrentText))
            .style(btn_primary(p))
            .padding([10, 20]),
        )
        .width(Length::Fill)
        .center_x(Length::Fill),
    ]
    .width(Length::Fill);

    let article = container(
        column![
            article_header,
            vertical_space().height(20),
            paragraphs_col,
            footer,
            vertical_space().height(40),
        ]
        .max_width(840),
    )
    .width(Length::Fill)
    .center_x(Length::Fill)
    .padding([36, 48]);

    scrollable(article)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Rendu d'un paragraphe classique sous forme de flux `WrappingRow` de cellules `[mot, glose]`.
///
/// Technique **Zéro Layout-Shift** :
/// Lorsque `show_interlinear` passe à `false`, le widget `text` de la glose demeure dans l'arbre
/// avec la même police, la même taille et la même boîte englobante, mais peint en `Color::TRANSPARENT`.
/// Résultat : ni l'interligne vertical ni les césures horizontales ne bougent d'une fraction de pixel.
fn view_interlinear_paragraph<'a>(
    para: &'a Paragraph,
    show_interlinear: bool,
    base_font_size: f32,
    p: Palette,
) -> Element<'a, Message> {
    let gloss_font_size = (base_font_size * 0.60).clamp(11.0, 18.0);
    let cells: Vec<Element<'a, Message>> = para
        .tokens
        .iter()
        .map(|tok| view_word_cell(tok, show_interlinear, base_font_size, gloss_font_size, p))
        .collect();

    row(cells).spacing(10).wrap().into()
}

fn view_word_cell<'a>(
    tok: &'a Token,
    show_interlinear: bool,
    base_font_size: f32,
    gloss_font_size: f32,
    p: Palette,
) -> Element<'a, Message> {
    let orig = text(&tok.w)
        .font(SERIF_REGULAR)
        .size(base_font_size)
        .color(p.text_main)
        .shaping(text::Shaping::Advanced);

    let has_visible_gloss = !is_pure_punctuation(&tok.w)
        && tok
            .t
            .as_deref()
            .is_some_and(|g| !g.trim().is_empty());

    let (gloss_str, gloss_color) = if has_visible_gloss {
        let g = tok.t.as_deref().unwrap_or(" ");
        let c = if show_interlinear {
            p.text_gloss
        } else {
            Color::TRANSPARENT
        };
        (g, c)
    } else {
        // Réserve exactement la même hauteur de ligne pour les mots sans glose ou signes isolés
        (" ", Color::TRANSPARENT)
    };

    let gloss = text(gloss_str)
        .font(SANS_REGULAR)
        .size(gloss_font_size)
        .color(gloss_color)
        .shaping(text::Shaping::Advanced);

    container(
        column![orig, gloss]
            .spacing(3)
            .align_x(Alignment::Center),
    )
    .padding([4, 2])
    .into()
}
