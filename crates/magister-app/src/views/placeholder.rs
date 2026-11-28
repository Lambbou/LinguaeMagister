use iced::widget::{button, column, container, text};
use iced::{Alignment, Element, Length};

use crate::state::ActiveTab;
use crate::theme::{
    btn_primary, card_style, surface_main, Palette, SANS_REGULAR, SANS_SEMIBOLD, SERIF_BOLD,
};
use crate::Message;

/// Vue d'attente propre pour les onglets de la Phase 4 (*Atrium*, *Ordo Hebdomadalis*, *Ludi Leitner*),
/// permettant de naviguer librement dans l'application dès la Phase 3.
pub fn view_phase4_placeholder<'a>(tab: ActiveTab, p: Palette) -> Element<'a, Message> {
    let (title, subtitle) = match tab {
        ActiveTab::Home => (
            "Atrium — Linguae Magister",
            "Portail d'accueil et statistiques hebdomadaires (implémentation complète prévue en Phase 4).",
        ),
        ActiveTab::Planner => (
            "Ordo Hebdomadalis Discendi",
            "Planificateur linguistique sur 7 jours connecté à DualStorage (Phase 4).",
        ),
        ActiveTab::Declensions => (
            "Ludus Declinationum (Système Leitner)",
            "400 exercices QCM de déclinaisons embarqués dans magister-core (interface interactive en Phase 4).",
        ),
        ActiveTab::Conjugations => (
            "Ludus Conjugationum (Système Leitner)",
            "500 exercices QCM de conjugaisons embarqués dans magister-core (interface interactive en Phase 4).",
        ),
        ActiveTab::Reader => ("Lectio Litterarum", ""),
    };

    container(
        container(
            column![
                text(title)
                    .font(SERIF_BOLD)
                    .size(30)
                    .color(p.accent)
                    .shaping(text::Shaping::Advanced),
                text(subtitle)
                    .font(SANS_REGULAR)
                    .size(15)
                    .color(p.text_muted)
                    .shaping(text::Shaping::Advanced),
                button(
                    text("Aperi Lectorem Litterarum →")
                        .font(SANS_SEMIBOLD)
                        .size(14)
                        .shaping(text::Shaping::Advanced),
                )
                .on_press(Message::SwitchTab(ActiveTab::Reader))
                .style(btn_primary(p))
                .padding([10, 20]),
            ]
            .spacing(16)
            .align_x(Alignment::Center),
        )
        .padding(40)
        .max_width(640)
        .style(card_style(p, 14.0)),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(surface_main(p))
    .into()
}
