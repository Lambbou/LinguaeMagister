use iced::widget::{button, container, horizontal_space, row, svg, text};
use iced::{Alignment, Element, Length};

use magister_core::{UpdateInfo, APP_VERSION};

use crate::state::ActiveTab;
use crate::theme::{
    btn_nav_tab, btn_primary, btn_secondary, header_logo_svg, surface_sidebar, Palette, ThemeMode,
    SANS_SEMIBOLD, SERIF_BOLD,
};
use crate::Message;

/// Barre de navigation globale supérieure intégralement en langue latine,
/// arborant le sceau vectoriel SVG *Sigillum Aldinum* et l'indicateur de mise à jour.
pub fn view_global_header<'a>(
    active_tab: ActiveTab,
    theme_mode: ThemeMode,
    available_update: Option<&'a UpdateInfo>,
    palette: Palette,
) -> Element<'a, Message> {
    let brand = button(
        row![
            svg(header_logo_svg())
                .width(Length::Fixed(36.0))
                .height(Length::Fixed(36.0)),
            text("Linguae Magister")
                .font(SERIF_BOLD)
                .size(21)
                .color(palette.accent)
                .shaping(text::Shaping::Advanced),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .on_press(Message::SwitchTab(ActiveTab::Home))
    .style(btn_nav_tab(palette, false))
    .padding([4, 10]);

    let tabs = row![
        nav_tab_button("Atrium", ActiveTab::Home, active_tab, palette),
        nav_tab_button("Lectio Litterarum", ActiveTab::Reader, active_tab, palette),
        nav_tab_button(
            "Ordo Hebdomadalis",
            ActiveTab::Planner,
            active_tab,
            palette
        ),
        nav_tab_button(
            "Fasti Romani",
            ActiveTab::RomanCalendar,
            active_tab,
            palette
        ),
        nav_tab_button(
            "Ludus Declinationum",
            ActiveTab::Declensions,
            active_tab,
            palette
        ),
        nav_tab_button(
            "Ludus Conjugationum",
            ActiveTab::Conjugations,
            active_tab,
            palette
        ),
    ]
    .spacing(5)
    .align_y(Alignment::Center);

    let update_btn: Element<'a, Message> = if let Some(upd) = available_update {
        button(
            text(format!("↑ Nova Versio (v{})", upd.latest_version))
                .font(SANS_SEMIBOLD)
                .size(12)
                .shaping(text::Shaping::Advanced),
        )
        .on_press(Message::OpenUpdateModal)
        .style(btn_primary(palette))
        .padding([6, 12])
        .into()
    } else {
        button(
            text(format!("v{APP_VERSION}"))
                .font(SANS_SEMIBOLD)
                .size(12)
                .shaping(text::Shaping::Advanced),
        )
        .on_press(Message::OpenUpdateModal)
        .style(btn_secondary(palette))
        .padding([6, 11])
        .into()
    };

    let mode_label = match theme_mode {
        ThemeMode::ParchmentLight => "Nox",
        ThemeMode::CopperDark => "Lux",
    };

    let theme_btn = button(
        text(mode_label)
            .font(SANS_SEMIBOLD)
            .size(13)
            .shaping(text::Shaping::Advanced),
    )
    .on_press(Message::ToggleTheme)
    .style(btn_secondary(palette))
    .padding([6, 14]);

    let right_controls = row![update_btn, theme_btn]
        .spacing(8)
        .align_y(Alignment::Center);

    container(
        row![
            brand,
            horizontal_space(),
            tabs,
            horizontal_space(),
            right_controls
        ]
        .align_y(Alignment::Center)
        .padding([0, 20]),
    )
    .width(Length::Fill)
    .height(Length::Fixed(62.0))
    .align_y(Alignment::Center)
    .style(surface_sidebar(palette))
    .into()
}

fn nav_tab_button<'a>(
    label: &'static str,
    tab: ActiveTab,
    active_tab: ActiveTab,
    palette: Palette,
) -> Element<'a, Message> {
    let is_active = tab == active_tab;
    button(
        text(label)
            .font(SANS_SEMIBOLD)
            .size(13)
            .shaping(text::Shaping::Advanced),
    )
    .on_press(Message::SwitchTab(tab))
    .style(btn_nav_tab(palette, is_active))
    .padding([7, 13])
    .into()
}
