use iced::widget::{
    button, column, container, horizontal_space, image, row, scrollable, text, vertical_space,
};
use iced::{Alignment, Element, Length};

use magister_core::WeeklyPlannerState;

use crate::state::ActiveTab;
use crate::theme::{
    atrium_logo_handle, badge_style, btn_portal_card, btn_primary, card_style, surface_main,
    Palette, SANS_REGULAR, SANS_SEMIBOLD, SERIF_BOLD,
};
use crate::Message;

pub struct HomeViewProps<'a> {
    pub texts_count: usize,
    pub planner: &'a WeeklyPlannerState,
    pub current_roman_date_short: String,
    pub mastered_declensions: usize,
    pub mastered_conjugations: usize,
    pub palette: Palette,
}

/// Vue portail `Atrium` intégralement rédigée en latin humaniste.
pub fn view_home<'a>(props: HomeViewProps<'a>) -> Element<'a, Message> {
    let p = props.palette;
    let completed_days = props.planner.completed_days_count();
    let planner_pct = props.planner.completion_percent();

    let hero = column![
        image(atrium_logo_handle())
            .width(Length::Fixed(92.0))
            .height(Length::Fixed(92.0)),
        text("Atrium Studiorum — Linguae Magister")
            .font(SERIF_BOLD)
            .size(40)
            .color(p.accent)
            .shaping(text::Shaping::Advanced),
        text(
            "Lege auctores antiquos recentioresque cum glosis interlinearibus, \
             dispone ordinem studiorum hebdomadalem, et exerce artem grammaticam."
        )
        .font(SANS_REGULAR)
        .size(16)
        .color(p.text_muted)
        .shaping(text::Shaping::Advanced),
    ]
    .spacing(8)
    .align_x(Alignment::Center)
    .width(Length::Fill);

    let row1 = row![
        portal_card(
            "📖",
            "Lectio Litterarum",
            "Lege textus classicos cum interpretatione interlineari immota. \
             Importa fasciculos tuos vel genera novos textus.",
            format!("{} textus servati • Aperi Lectorem →", props.texts_count),
            ActiveTab::Reader,
            p,
        ),
        portal_card(
            "📅",
            "Ordo Hebdomadalis",
            "Dispone septimanam studiorum tuorum : Lingua Latina et Graeca quotidie, \
             cum diebus propriis ceteris linguis.",
            format!("{planner_pct}% Perfectum ({completed_days}/7 dies) →"),
            ActiveTab::Planner,
            p,
        ),
        portal_card(
            "🏺",
            "Fasti Romani",
            "Explora Kalendas, Nonas et Idus atque evolutionem calendarii a decem mensibus \
             Romuli usque ad reformationem Iulianam (a.U.c.).",
            format!("{} • Aperi Fastos →", props.current_roman_date_short),
            ActiveTab::RomanCalendar,
            p,
        ),
    ]
    .spacing(18)
    .width(Length::Fill);

    let row2 = row![
        portal_card(
            "🏛️",
            "Ludus Declinationum",
            "Exerce casus nominum et adiectivorum per decurias quaestionum \
             (CCCC quaestiones in quattuor linguis).",
            format!(
                "{} / 400 in Arca V • Incipe Ludum →",
                props.mastered_declensions
            ),
            ActiveTab::Declensions,
            p,
        ),
        portal_card(
            "⚔️",
            "Ludus Conjugationum",
            "Exerce tempora, modos et voces verborum per decurias quaestionum \
             (D quaestiones in quinque linguis).",
            format!(
                "{} / 500 in Arca V • Incipe Ludum →",
                props.mastered_conjugations
            ),
            ActiveTab::Conjugations,
            p,
        ),
    ]
    .spacing(20)
    .width(Length::Fill);

    let plan_banner = container(
        row![
            column![
                text("Exemplar Hebdomadale (Ordo Praesens)")
                    .font(SERIF_BOLD)
                    .size(21)
                    .color(p.accent)
                    .shaping(text::Shaping::Advanced),
                text(
                    "Quotidie : Lingua Latina & Graeca Antiqua   |   Lun/Iov : Germanica   |   \
                     Mar/Ven : Italica   |   Mer/Sat : Graeca Moderna   |   Sol : Recognitio"
                )
                .font(SANS_REGULAR)
                .size(13)
                .color(p.text_muted)
                .shaping(text::Shaping::Advanced),
            ]
            .spacing(5)
            .width(Length::Fill),
            horizontal_space().width(Length::Fixed(16.0)),
            button(
                text("Mutare Ordinem")
                    .font(SANS_SEMIBOLD)
                    .size(13)
                    .shaping(text::Shaping::Advanced),
            )
            .on_press(Message::SwitchTab(ActiveTab::Planner))
            .style(btn_primary(p))
            .padding([10, 18]),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([22, 28])
    .style(card_style(p, 12.0));

    let content = container(
        column![
            hero,
            vertical_space().height(12),
            row1,
            row2,
            vertical_space().height(6),
            plan_banner,
        ]
        .spacing(20)
        .max_width(1120),
    )
    .width(Length::Fill)
    .center_x(Length::Fill)
    .padding([36, 40]);

    container(scrollable(content).width(Length::Fill).height(Length::Fill))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(surface_main(p))
        .into()
}

fn portal_card<'a>(
    icon: &'static str,
    title: &'static str,
    desc: &'static str,
    cta: String,
    target_tab: ActiveTab,
    p: Palette,
) -> Element<'a, Message> {
    let icon_badge = container(text(icon).size(22).shaping(text::Shaping::Advanced))
        .padding([8, 12])
        .style(badge_style(p, true));

    let inner = column![
        icon_badge,
        vertical_space().height(4),
        text(title)
            .font(SERIF_BOLD)
            .size(23)
            .color(p.text_main)
            .shaping(text::Shaping::Advanced),
        text(desc)
            .font(SANS_REGULAR)
            .size(13)
            .color(p.text_muted)
            .shaping(text::Shaping::Advanced),
        vertical_space().height(8),
        text(cta)
            .font(SANS_SEMIBOLD)
            .size(13)
            .color(p.accent)
            .shaping(text::Shaping::Advanced),
    ]
    .spacing(8)
    .width(Length::Fill);

    button(inner)
        .width(Length::FillPortion(1))
        .padding(24)
        .on_press(Message::SwitchTab(target_tab))
        .style(btn_portal_card(p))
        .into()
}
