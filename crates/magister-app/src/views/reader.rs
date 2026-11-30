use iced::widget::{
    button, column, container, horizontal_rule, horizontal_space, row, scrollable, text,
    vertical_space,
};
use iced::{Alignment, Color, Element, Length};

use magister_core::languages::get_language_label;
use magister_core::text_ops::is_pure_punctuation;
use magister_core::{Paragraph, TextDocument, TextSummary, Token};

use crate::theme::{
    badge_style, btn_danger, btn_primary, btn_secondary, btn_sidebar_item, card_style,
    surface_main, surface_sidebar, surface_topbar, Palette, SANS_REGULAR, SANS_SEMIBOLD,
    SERIF_BOLD, SERIF_ITALIC, SERIF_REGULAR,
};
use crate::Message;

pub struct ReaderViewProps<'a> {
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
    texts: &'a [TextSummary],
    selected_id: Option<&'a str>,
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
    let archive_actions = row![
        button(
            text("↑ Exportare (.zip)")
                .font(SANS_SEMIBOLD)
                .size(12)
                .shaping(text::Shaping::Advanced),
        )
        .width(Length::Fill)
        .padding([6, 8])
        .on_press_maybe((!is_busy && !texts.is_empty()).then_some(Message::OpenExportModal))
        .style(btn_secondary(p)),
        button(
            text("↓ Importare (.zip)")
                .font(SANS_SEMIBOLD)
                .size(12)
                .shaping(text::Shaping::Advanced),
        )
        .width(Length::Fill)
        .padding([6, 8])
        .on_press_maybe((!is_busy).then_some(Message::OpenArchiveImportModal))
        .style(btn_secondary(p)),
    ]
    .spacing(8)
    .width(Length::Fill);

    let header = container(
        column![
            text("Index Textuum")
                .font(SERIF_BOLD)
                .size(22)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
            text(format!("{} textus servati", texts.len()))
                .font(SANS_REGULAR)
                .size(12)
                .color(p.text_muted)
                .shaping(text::Shaping::Advanced),
            vertical_space().height(6),
            archive_actions,
        ]
        .spacing(3),
    )
    .width(Length::Fill)
    .padding([16, 18]);

    let list_content: Element<'a, Message> = if texts.is_empty() {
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
        let mut items_col = column![].spacing(10).padding([12, 14]).width(Length::Fill);
        for item in texts {
            let is_selected = selected_id == Some(item.id.as_str());
            items_col = items_col.push(view_sidebar_card(item, is_selected, is_busy, p));
        }
        scrollable(items_col)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    };

    container(column![header, horizontal_rule(1), list_content])
        .width(Length::Fixed(340.0))
        .height(Length::Fill)
        .style(surface_sidebar(p))
        .into()
}

fn view_sidebar_card<'a>(
    item: &'a TextSummary,
    is_selected: bool,
    is_busy: bool,
    p: Palette,
) -> Element<'a, Message> {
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

    let edit_btn = button(
        text("✎")
            .size(13)
            .shaping(text::Shaping::Advanced),
    )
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

    button(card_inner)
        .width(Length::Fill)
        .padding(12)
        .on_press(Message::SelectText(item.id.clone()))
        .style(btn_sidebar_item(p, is_selected))
        .into()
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
