use iced::widget::{
    button, column, container, horizontal_rule, horizontal_space, row, scrollable, slider, text,
    vertical_space,
};
use iced::{Alignment, Element, Length};

use magister_core::roman_calendar::{
    build_month_days, format_civil_year_latin, is_leap_year, months_for_era, to_roman_numeral,
    CalendarEra, RomanDayDetails, RomanDayKind,
};

use crate::state::RomanCalendarState;
use crate::theme::{
    badge_style, btn_calendar_day, btn_primary, btn_secondary, card_style, surface_main, Palette,
    SANS_REGULAR, SANS_SEMIBOLD, SERIF_BOLD, SERIF_ITALIC,
};
use crate::Message;

/// Vue interactive `Fasti Romani` :
/// 1. En haut, centrée en grand corps : la phrase complète exprimant la date romaine sélectionnée (AUC + Grégorien).
/// 2. Curseur d'évolution historique du calendrier (Romulus 10 mois -> Numa/République -> Jules César -> Auguste).
/// 3. Calendrier cliquable (semaines nundinales `A..H`) avec explication philologique détaillée de chaque date.
pub fn view_roman_calendar<'a>(
    cal: &'a RomanCalendarState,
    p: Palette,
) -> Element<'a, Message> {
    let months = months_for_era(cal.era, cal.auc_year);
    let days = build_month_days(cal.era, cal.auc_year, cal.month_index);
    let active_month = months.get(cal.month_index);

    let selected_details = days
        .iter()
        .find(|d| d.day_of_month == cal.selected_day)
        .or_else(|| days.first());

    // 1. BANDEAU SUPÉRIEUR CENTRÉ : GRANDE PHRASE LATINE DE LA DATE ROMAINE
    let hero_card: Element<'a, Message> = if let Some(day_info) = selected_details {
        container(
            column![
                text("DIES ROMANUS SELECTUS")
                    .font(SANS_SEMIBOLD)
                    .size(11)
                    .color(p.text_muted)
                    .shaping(text::Shaping::Advanced),
                text(day_info.hero_sentence_latin.clone())
                    .font(SERIF_BOLD)
                    .size(29)
                    .color(p.accent)
                    .align_x(Alignment::Center)
                    .shaping(text::Shaping::Advanced),
                container(
                    text(format!(
                        "{}   •   Littera Nundinalis : {}",
                        day_info.epigraphic_citation, day_info.nundinal_letter
                    ))
                    .font(SANS_SEMIBOLD)
                    .size(13)
                    .color(p.text_main)
                    .shaping(text::Shaping::Advanced),
                )
                .padding([5, 14])
                .style(badge_style(p, true)),
            ]
            .spacing(10)
            .align_x(Alignment::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .padding([24, 32])
        .style(card_style(p, 14.0))
        .into()
    } else {
        vertical_space().height(1).into()
    };

    // 2. CURSEUR D'ÉVOLUTION HISTORIQUE DU CALENDRIER + SÉLECTEUR D'ANNÉE AUC
    let era_slider_card = view_era_slider_card(cal, p);

    // 3. SÉLECTEUR DES MOIS DE L'ÉPOQUE ACTIVE
    let month_buttons: Vec<Element<'a, Message>> = months
        .iter()
        .enumerate()
        .map(|(idx, m)| {
            let is_active = idx == cal.month_index;
            let btn = button(
                text(format!("{} ({})", m.name_nominative, to_roman_numeral(u32::from(m.days))))
                    .font(SANS_SEMIBOLD)
                    .size(12)
                    .shaping(text::Shaping::Advanced),
            )
            .on_press(Message::SelectCalendarMonth(idx))
            .padding([7, 12]);

            if is_active {
                btn.style(btn_primary(p)).into()
            } else {
                btn.style(btn_secondary(p)).into()
            }
        })
        .collect();

    let month_summary_line = if let Some(m) = active_month {
        format!(
            "Mensis {}  •  {} dies  •  Kalendae : die I  •  Nonae : die {}  •  Idus : die {}",
            m.name_nominative,
            to_roman_numeral(u32::from(m.days)),
            to_roman_numeral(u32::from(m.nonae_day)),
            to_roman_numeral(u32::from(m.idus_day))
        )
    } else {
        String::new()
    };

    let months_section = container(
        column![
            row![
                text("MENSES ANNI")
                    .font(SANS_SEMIBOLD)
                    .size(11)
                    .color(p.text_muted)
                    .shaping(text::Shaping::Advanced),
                horizontal_space(),
                text(month_summary_line)
                    .font(SERIF_ITALIC)
                    .size(15)
                    .color(p.accent)
                    .shaping(text::Shaping::Advanced),
            ]
            .align_y(Alignment::Center),
            row(month_buttons).spacing(7).wrap(),
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding([16, 20])
    .style(card_style(p, 12.0));

    // 4. GRILLE CLIQUABLE DES FASTES + PANNEAU D'EXPLICATION CÔTE À CÔTE
    let grid_pane = view_days_grid(&days, cal.selected_day, p);
    let inspector_pane = view_day_inspector(selected_details, cal, p);

    let main_split = row![grid_pane, inspector_pane]
        .spacing(20)
        .align_y(Alignment::Start)
        .width(Length::Fill);

    let body = container(
        column![
            hero_card,
            era_slider_card,
            months_section,
            main_split,
            vertical_space().height(28),
        ]
        .spacing(18)
        .max_width(1180),
    )
    .width(Length::Fill)
    .center_x(Length::Fill)
    .padding([26, 32]);

    container(scrollable(body).width(Length::Fill).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(surface_main(p))
        .into()
}

fn view_era_slider_card<'a>(cal: &'a RomanCalendarState, p: Palette) -> Element<'a, Message> {
    let auc_rom = to_roman_numeral(cal.auc_year);
    let civil = format_civil_year_latin(cal.auc_year);
    let leap = is_leap_year(cal.era, cal.auc_year);

    let mut year_controls = row![
        button(
            text("« -X")
                .font(SANS_SEMIBOLD)
                .size(11)
                .shaping(text::Shaping::Advanced)
        )
        .on_press(Message::AdjustCalendarYear(-10))
        .style(btn_secondary(p))
        .padding([5, 9]),
        button(
            text("‹ -I")
                .font(SANS_SEMIBOLD)
                .size(11)
                .shaping(text::Shaping::Advanced)
        )
        .on_press(Message::AdjustCalendarYear(-1))
        .style(btn_secondary(p))
        .padding([5, 9]),
        container(
            text(format!("Anno {auc_rom} a.U.c. ({civil})"))
                .font(SANS_SEMIBOLD)
                .size(12)
                .shaping(text::Shaping::Advanced),
        )
        .padding([5, 12])
        .style(badge_style(p, true)),
        button(
            text("+I ›")
                .font(SANS_SEMIBOLD)
                .size(11)
                .shaping(text::Shaping::Advanced)
        )
        .on_press(Message::AdjustCalendarYear(1))
        .style(btn_secondary(p))
        .padding([5, 9]),
        button(
            text("+X »")
                .font(SANS_SEMIBOLD)
                .size(11)
                .shaping(text::Shaping::Advanced)
        )
        .on_press(Message::AdjustCalendarYear(10))
        .style(btn_secondary(p))
        .padding([5, 9]),
        button(
            text("Hodie")
                .font(SANS_SEMIBOLD)
                .size(11)
                .shaping(text::Shaping::Advanced)
        )
        .on_press(Message::JumpCalendarHodie)
        .style(btn_primary(p))
        .padding([5, 11]),
    ]
    .spacing(5)
    .align_y(Alignment::Center);

    if leap {
        year_controls = year_controls.push(
            container(
                text("ANNUS BISSEXTILIS")
                    .font(SANS_SEMIBOLD)
                    .size(10)
                    .shaping(text::Shaping::Advanced),
            )
            .padding([4, 8])
            .style(badge_style(p, false)),
        );
    }

    let top_row = row![
        column![
            text(cal.era.title_latin())
                .font(SERIF_BOLD)
                .size(21)
                .color(p.accent)
                .shaping(text::Shaping::Advanced),
            text(cal.era.period_label_latin())
                .font(SANS_SEMIBOLD)
                .size(12)
                .color(p.text_muted)
                .shaping(text::Shaping::Advanced),
        ]
        .spacing(2),
        horizontal_space(),
        year_controls,
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let era_slider = slider(0.0..=3.0, f32::from(cal.era.index()), |val| {
        Message::ChangeCalendarEra(CalendarEra::from_index(val.round() as u8))
    })
    .step(1.0_f32);

    let stage_labels = row![
        era_quick_btn("I. Romulus (X menses)", CalendarEra::ArchaicRomulean, cal.era, p),
        horizontal_space(),
        era_quick_btn("II. Numa & Respublica", CalendarEra::RepublicanNuma, cal.era, p),
        horizontal_space(),
        era_quick_btn("III. C. Iulius Caesar", CalendarEra::JulianCaesar, cal.era, p),
        horizontal_space(),
        era_quick_btn("IV. Augustus & Hodie", CalendarEra::AugustanModern, cal.era, p),
    ]
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let hist_note = text(cal.era.historical_summary())
        .font(SANS_REGULAR)
        .size(13)
        .color(p.text_muted)
        .shaping(text::Shaping::Advanced);

    container(
        column![
            top_row,
            era_slider,
            stage_labels,
            horizontal_rule(1),
            hist_note,
        ]
        .spacing(10),
    )
    .width(Length::Fill)
    .padding([18, 22])
    .style(card_style(p, 12.0))
    .into()
}

fn era_quick_btn<'a>(
    label: &'static str,
    target: CalendarEra,
    current: CalendarEra,
    p: Palette,
) -> Element<'a, Message> {
    let active = target == current;
    button(
        text(label)
            .font(SANS_SEMIBOLD)
            .size(11)
            .color(if active { p.accent } else { p.text_muted })
            .shaping(text::Shaping::Advanced),
    )
    .on_press(Message::ChangeCalendarEra(target))
    .style(btn_secondary(p))
    .padding([4, 9])
    .into()
}

fn view_days_grid<'a>(
    days: &[RomanDayDetails],
    selected_day: u8,
    p: Palette,
) -> Element<'a, Message> {
    // Affichage par rangées de 6 colonnes pour laisser respirer les étiquettes latines ("a.d. XVIII Kal. Ian.")
    let mut rows_col = column![
        row![
            text("TABULA DIERUM MENSIS (elige diem ad explicationem videndam)")
                .font(SANS_SEMIBOLD)
                .size(11)
                .color(p.text_muted)
                .shaping(text::Shaping::Advanced),
            horizontal_space(),
            text("★ Dies festus  •  Rubrum : Kalendae / Nonae / Idus")
                .font(SANS_REGULAR)
                .size(11)
                .color(p.text_muted)
                .shaping(text::Shaping::Advanced),
        ]
        .align_y(Alignment::Center)
    ]
    .spacing(10)
    .width(Length::Fill);

    for chunk in days.chunks(6) {
        let mut r = row![].spacing(8).width(Length::Fill);
        for d in chunk {
            let is_sel = d.day_of_month == selected_day;
            let is_card = d.kind.is_dividing_day() || d.kind == RomanDayKind::BisSextumKalendas;
            let fest_mark = if d.notable_festival.is_some() {
                " ★"
            } else {
                ""
            };

            let cell_top = row![
                text(format!("{}{fest_mark}", d.day_of_month))
                    .font(SERIF_BOLD)
                    .size(17)
                    .shaping(text::Shaping::Advanced),
                horizontal_space(),
                text(d.nundinal_letter.to_string())
                    .font(SANS_SEMIBOLD)
                    .size(11)
                    .shaping(text::Shaping::Advanced),
            ]
            .align_y(Alignment::Center)
            .width(Length::Fill);

            let cell_bottom = text(d.short_cell_label.clone())
                .font(SANS_SEMIBOLD)
                .size(11)
                .shaping(text::Shaping::Advanced);

            let btn = button(
                column![cell_top, vertical_space().height(4), cell_bottom]
                    .width(Length::Fill),
            )
            .width(Length::FillPortion(1))
            .padding([8, 9])
            .on_press(Message::SelectCalendarDay(d.day_of_month))
            .style(btn_calendar_day(p, is_sel, is_card));

            r = r.push(btn);
        }
        // Compléter la dernière ligne si < 6 jours pour préserver l'alignement des colonnes
        for _ in chunk.len()..6 {
            r = r.push(horizontal_space().width(Length::FillPortion(1)));
        }
        rows_col = rows_col.push(r);
    }

    container(rows_col)
        .width(Length::FillPortion(7))
        .padding(18)
        .style(card_style(p, 12.0))
        .into()
}

fn view_day_inspector<'a>(
    selected: Option<&RomanDayDetails>,
    cal: &'a RomanCalendarState,
    p: Palette,
) -> Element<'a, Message> {
    let Some(day) = selected else {
        return container(text("Nullus dies selectus."))
            .width(Length::FillPortion(5))
            .padding(20)
            .style(card_style(p, 12.0))
            .into();
    };

    let category_badge_text = match day.kind {
        RomanDayKind::Kalendae => "KALENDAE (Initium Mensis)",
        RomanDayKind::Nonae => "NONAE (Dies Nonus ante Idus)",
        RomanDayKind::Idus => "IDUS (Divisio Mensis)",
        RomanDayKind::PridieNonas | RomanDayKind::PridieIdus | RomanDayKind::PridieKalendas => {
            "PRIDIE (Vigilia Diei)"
        }
        RomanDayKind::BisSextumKalendas => "DIES BIS SEXTUS (Intercalaris)",
        RomanDayKind::AnteDiemNonas(_)
        | RomanDayKind::AnteDiemIdus(_)
        | RomanDayKind::AnteDiemKalendas(_) => "ANTE DIEM (Computatio Inclusiva)",
    };

    // Nettoyer les éventuelles étoiles Markdown `**` / `*` pour un rendu texte pur et lisible
    let clean_explanation = day
        .pedagogical_explanation
        .replace("**", "")
        .replace('*', "");

    let col = column![
        text("EXPLICATIO DIEI")
            .font(SANS_SEMIBOLD)
            .size(11)
            .color(p.text_muted)
            .shaping(text::Shaping::Advanced),
        container(
            text(category_badge_text)
                .font(SANS_SEMIBOLD)
                .size(11)
                .shaping(text::Shaping::Advanced),
        )
        .padding([4, 10])
        .style(badge_style(p, true)),
        text(day.latin_date_formula.clone())
            .font(SERIF_BOLD)
            .size(23)
            .color(p.accent)
            .shaping(text::Shaping::Advanced),
        text(format!(
            "Dies {} mensis  •  Littera nundinalis {}  •  {} a.U.c.",
            to_roman_numeral(u32::from(day.day_of_month)),
            day.nundinal_letter,
            to_roman_numeral(cal.auc_year)
        ))
        .font(SANS_SEMIBOLD)
        .size(12)
        .color(p.text_muted)
        .shaping(text::Shaping::Advanced),
        horizontal_rule(1),
        text(clean_explanation)
            .font(SANS_REGULAR)
            .size(14)
            .color(p.text_main)
            .shaping(text::Shaping::Advanced),
        horizontal_rule(1),
        container(
            column![
                text("MEMORIA GRAMMATICA")
                    .font(SANS_SEMIBOLD)
                    .size(10)
                    .color(p.accent)
                    .shaping(text::Shaping::Advanced),
                text(
                    "• Martius, Maius, Iulius (Quintilis), October : Nonae die VII, Idus die XV.\n\
                     • Ceteri menses omnes : Nonae die V, Idus die XIII.\n\
                     • Kalendae, Nonae, Idus sunt adiectivis mensium concordanda (ex. Kalendis Martiis, Kalendas Apriles)."
                )
                .font(SANS_REGULAR)
                .size(12)
                .color(p.text_muted)
                .shaping(text::Shaping::Advanced),
            ]
            .spacing(5),
        )
        .width(Length::Fill)
        .padding(12)
        .style(badge_style(p, false)),
    ]
    .spacing(12)
    .width(Length::Fill);

    container(col)
        .width(Length::FillPortion(5))
        .padding(22)
        .style(card_style(p, 12.0))
        .into()
}
