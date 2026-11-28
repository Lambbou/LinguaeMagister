use iced::widget::{button, container, horizontal_space, image, row, text};
use iced::{Alignment, Element, Length};

use crate::state::ActiveTab;
use crate::theme::{
    app_logo_handle, btn_nav_tab, btn_secondary, surface_sidebar, Palette, ThemeMode,
    SANS_SEMIBOLD, SERIF_BOLD,
};
use crate::Message;

/// Barre de navigation globale supérieure en langue latine.
pub fn view_global_header<'a>(
    active_tab: ActiveTab,
    theme_mode: ThemeMode,
    palette: Palette,
) -> Element<'a, Message> {
    let brand = button(
        row![
            image(app_logo_handle())
                .width(Length::Fixed(32.0))
                .height(Length::Fixed(32.0)),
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
    .spacing(6)
    .align_y(Alignment::Center);

    let mode_label = match theme_mode {
        ThemeMode::ParchmentLight => "Nox ( Obscurus )",
        ThemeMode::CopperDark => "Lux ( Clarus )",
    };

    let theme_btn = button(
        text(mode_label)
            .font(SANS_SEMIBOLD)
            .size(13)
            .shaping(text::Shaping::Advanced),
    )
    .on_press(Message::ToggleTheme)
    .style(btn_secondary(palette))
    .padding([6, 12]);

    container(
        row![brand, horizontal_space(), tabs, horizontal_space(), theme_btn]
            .align_y(Alignment::Center)
            .padding([0, 20]),
    )
    .width(Length::Fill)
    .height(Length::Fixed(60.0))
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
