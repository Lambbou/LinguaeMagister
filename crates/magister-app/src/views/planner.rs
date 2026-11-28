use iced::widget::{
    button, column, container, horizontal_rule, horizontal_space, row, scrollable, text,
    text_input, vertical_space,
};
use iced::{Alignment, Element, Length};

use magister_core::languages::get_language;
use magister_core::{DayPlan, WeeklyPlannerState};

use crate::theme::{
    badge_style, btn_secondary, card_style, input_style, planner_day_card_style, surface_main,
    Palette, SANS_REGULAR, SANS_SEMIBOLD, SERIF_BOLD,
};
use crate::Message;

/// Vue complète `Ordo Hebdomadalis Discendi` : planificateur sur 7 jours persisté via `DualStorage`.
pub fn view_planner<'a>(planner: &'a WeeklyPlannerState, p: Palette) -> Element<'a, Message> {
    let completed = planner.completed_days_count();
    let pct = planner.completion_percent();

    let header = row![
        column![
            text("Ordo Hebdomadalis Discendi")
                .font(SERIF_BOLD)
                .size(34)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
            text(
                "Organisez votre semaine d'apprentissage linguistique. \
                 Les modifications sont sauvegardées automatiquement."
            )
            .font(SANS_REGULAR)
            .size(14)
            .color(p.text_muted)
            .shaping(text::Shaping::Advanced),
        ]
        .spacing(4),
        horizontal_space(),
        container(
            text(format!("{completed}/7 dies ({pct}%)"))
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced),
        )
        .padding([8, 14])
        .style(badge_style(p, true)),
        button(
            text("↺ Plan par Défaut")
                .font(SANS_SEMIBOLD)
                .size(13)
                .shaping(text::Shaping::Advanced),
        )
        .on_press(Message::ResetPlannerDefault)
        .style(btn_secondary(p))
        .padding([8, 14]),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let daily_banner = container(
        row![
            text("✦ Tous les jours (Quotidie) :")
                .font(SANS_SEMIBOLD)
                .size(14)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
            text("🏛️ Latin (Lingua Latina)   •   📜 Grec ancien (Lingua Graeca Antiqua)")
                .font(SANS_REGULAR)
                .size(14)
                .color(p.text_main)
                .shaping(text::Shaping::Advanced),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([14, 20])
    .style(card_style(p, 10.0));

    // Grille fluide des 7 jours (cartes de largeur 330px avec retour à la ligne automatique)
    let cards: Vec<Element<'a, Message>> = planner
        .schedule
        .iter()
        .map(|day| view_day_card(day, p))
        .collect();

    let days_grid = row(cards).spacing(18).wrap();

    let body = container(
        column![
            header,
            daily_banner,
            days_grid,
            vertical_space().height(24),
        ]
        .spacing(22)
        .max_width(1080),
    )
    .width(Length::Fill)
    .center_x(Length::Fill)
    .padding([32, 36]);

    container(scrollable(body).width(Length::Fill).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(surface_main(p))
        .into()
}

fn view_day_card<'a>(day: &'a DayPlan, p: Palette) -> Element<'a, Message> {
    let status_label = if day.completed {
        "✓ Fait"
    } else {
        "○ À faire"
    };

    let card_header = row![
        column![
            text(&day.day_name_french)
                .font(SERIF_BOLD)
                .size(20)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
            text(&day.day_name_latin)
                .font(SANS_REGULAR)
                .size(12)
                .color(p.text_muted)
                .shaping(text::Shaping::Advanced),
        ]
        .spacing(2),
        horizontal_space(),
        button(
            text(status_label)
                .font(SANS_SEMIBOLD)
                .size(12)
                .color(if day.completed { p.success } else { p.text_main })
                .shaping(text::Shaping::Advanced),
        )
        .on_press(Message::TogglePlannerDay(day.day_id))
        .style(btn_secondary(p))
        .padding([5, 11]),
    ]
    .align_y(Alignment::Center);

    let mut lang_badges: Vec<Element<'a, Message>> = vec![
        small_badge("🏛️ Latin", true, p),
        small_badge("📜 Grec A.", true, p),
    ];

    for code in &day.languages {
        if code == "revisions" {
            lang_badges.push(small_badge("📚 Révisions", false, p));
        } else if let Some(info) = get_language(code) {
            lang_badges.push(small_badge(
                format!("{} {}", info.flag_emoji, info.name_french),
                false,
                p,
            ));
        } else {
            lang_badges.push(small_badge(code.clone(), false, p));
        }
    }

    let note_val = day.custom_notes.as_deref().unwrap_or("");
    let day_id = day.day_id;

    let note_input = text_input("Objectif du jour...", note_val)
        .on_input(move |new_note| Message::UpdatePlannerNote(day_id, new_note))
        .size(13)
        .padding([7, 10])
        .style(input_style(p));

    container(
        column![
            card_header,
            horizontal_rule(1),
            row(lang_badges).spacing(6).wrap(),
            note_input,
        ]
        .spacing(12),
    )
    .width(Length::Fixed(336.0))
    .padding(18)
    .style(planner_day_card_style(p, day.completed))
    .into()
}

fn small_badge<'a>(
    label: impl Into<String>,
    highlighted: bool,
    p: Palette,
) -> Element<'a, Message> {
    container(
        text(label.into())
            .font(SANS_SEMIBOLD)
            .size(11)
            .shaping(text::Shaping::Advanced),
    )
    .padding([3, 8])
    .style(badge_style(p, highlighted))
    .into()
}
