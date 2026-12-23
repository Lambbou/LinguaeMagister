use iced::font::{Family, Style, Weight};
use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Font, Shadow, Theme, Vector};

pub const FONT_CARDO_REGULAR_BYTES: &[u8] =
    include_bytes!("../../../assets/fonts/Cardo-Regular.ttf");
pub const FONT_CARDO_BOLD_BYTES: &[u8] = include_bytes!("../../../assets/fonts/Cardo-Bold.ttf");
pub const FONT_CARDO_ITALIC_BYTES: &[u8] =
    include_bytes!("../../../assets/fonts/Cardo-Italic.ttf");
pub const FONT_OUTFIT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/Outfit-Regular.ttf");

/// Version vectorielle SVG simplifiée de *Sigillum Aldinum* pour un rendu infiniment net dans la barre d'application.
pub const LOGO_SIGILLUM_MINI_SVG_BYTES: &[u8] =
    include_bytes!("../../../assets/logos/sigillum_mini.svg");

/// Icône plein-cadre pré-échantillonnée (48x48) dédiée à la barre de titre système de l'OS.
pub const LOGO_SIGILLUM_WINDOW_PNG_BYTES: &[u8] =
    include_bytes!("../../../assets/logos/sigillum_mini_48.png");

/// Médaillon détaillé pré-échantillonné (120x120) pour l'en-tête du portail *Atrium*.
pub const LOGO_SIGILLUM_ATRIUM_PNG_BYTES: &[u8] =
    include_bytes!("../../../assets/logos/sigillum_atrium_120.png");

pub fn header_logo_svg() -> iced::widget::svg::Handle {
    iced::widget::svg::Handle::from_memory(LOGO_SIGILLUM_MINI_SVG_BYTES)
}

pub fn atrium_logo_handle() -> iced::widget::image::Handle {
    iced::widget::image::Handle::from_bytes(LOGO_SIGILLUM_ATRIUM_PNG_BYTES)
}

/// Police humaniste classique (Alde Manuce / grec polytonique & latin).
pub const SERIF_REGULAR: Font = Font::with_name("Cardo");

pub const SERIF_BOLD: Font = Font {
    family: Family::Name("Cardo"),
    weight: Weight::Bold,
    stretch: iced::font::Stretch::Normal,
    style: Style::Normal,
};

pub const SERIF_ITALIC: Font = Font {
    family: Family::Name("Cardo"),
    weight: Weight::Normal,
    stretch: iced::font::Stretch::Normal,
    style: Style::Italic,
};

/// Police d'interface sobre pour les menus, badges et gloses interlinéaires.
pub const SANS_REGULAR: Font = Font::with_name("Outfit");

pub const SANS_SEMIBOLD: Font = Font {
    family: Family::Name("Outfit"),
    weight: Weight::Semibold,
    stretch: iced::font::Stretch::Normal,
    style: Style::Normal,
};

/// Mode chromatique de l'application (*Lux* parchemin vs *Nox* cuivre sombre).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    ParchmentLight,
    CopperDark,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::ParchmentLight => Self::CopperDark,
            Self::CopperDark => Self::ParchmentLight,
        }
    }

    pub fn iced_theme(self) -> Theme {
        match self {
            Self::ParchmentLight => Theme::Light,
            Self::CopperDark => Theme::Dark,
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            Self::ParchmentLight => Palette {
                bg_main: Color::from_rgb8(0xFC, 0xFA, 0xF2),
                bg_sidebar: Color::from_rgb8(0xF4, 0xEF, 0xE2),
                bg_card: Color::from_rgb8(0xFF, 0xFF, 0xFF),
                bg_hover: Color::from_rgb8(0xE8, 0xDF, 0xCB),
                border: Color::from_rgb8(0xDF, 0xD7, 0xC2),
                text_main: Color::from_rgb8(0x2B, 0x25, 0x1F),
                text_muted: Color::from_rgb8(0x6E, 0x64, 0x59),
                text_gloss: Color::from_rgb8(0xAE, 0x43, 0x30),
                accent: Color::from_rgb8(0x8E, 0x2B, 0x1D),
                accent_hover: Color::from_rgb8(0xAD, 0x3B, 0x2C),
                accent_light: Color::from_rgb8(0xF5, 0xEC, 0xE1),
                text_on_accent: Color::WHITE,
                danger: Color::from_rgb8(0xAD, 0x32, 0x2C),
                danger_bg: Color::from_rgb8(0xFC, 0xEC, 0xEB),
                success: Color::from_rgb8(0x2E, 0x7D, 0x32),
                success_bg: Color::from_rgb8(0xE8, 0xF5, 0xE9),
                backdrop: Color::from_rgba(0.09, 0.09, 0.08, 0.68),
            },
            Self::CopperDark => Palette {
                bg_main: Color::from_rgb8(0x18, 0x17, 0x15),
                bg_sidebar: Color::from_rgb8(0x22, 0x20, 0x1D),
                bg_card: Color::from_rgb8(0x2C, 0x29, 0x25),
                bg_hover: Color::from_rgb8(0x3D, 0x39, 0x34),
                border: Color::from_rgb8(0x3B, 0x37, 0x31),
                text_main: Color::from_rgb8(0xEA, 0xE3, 0xD9),
                text_muted: Color::from_rgb8(0x9F, 0x94, 0x85),
                text_gloss: Color::from_rgb8(0xE2, 0x6F, 0x59),
                accent: Color::from_rgb8(0xB4, 0x3D, 0x2C),
                accent_hover: Color::from_rgb8(0xCF, 0x52, 0x40),
                accent_light: Color::from_rgb8(0x32, 0x2B, 0x24),
                text_on_accent: Color::WHITE,
                danger: Color::from_rgb8(0xEF, 0x53, 0x50),
                danger_bg: Color::from_rgb8(0x3B, 0x20, 0x20),
                success: Color::from_rgb8(0x66, 0xBB, 0x6A),
                success_bg: Color::from_rgb8(0x1E, 0x33, 0x22),
                backdrop: Color::from_rgba(0.03, 0.03, 0.03, 0.78),
            },
        }
    }
}

/// Palette chromatique complète inspirée du papier parchemin et de l'encre sanguine.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_main: Color,
    pub bg_sidebar: Color,
    pub bg_card: Color,
    pub bg_hover: Color,
    pub border: Color,
    pub text_main: Color,
    pub text_muted: Color,
    pub text_gloss: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_light: Color,
    pub text_on_accent: Color,
    pub danger: Color,
    pub danger_bg: Color,
    pub success: Color,
    pub success_bg: Color,
    pub backdrop: Color,
}

pub fn surface_main(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.bg_main)),
        text_color: Some(p.text_main),
        ..container::Style::default()
    }
}

pub fn surface_sidebar(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.bg_sidebar)),
        text_color: Some(p.text_main),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn surface_topbar(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.bg_card)),
        text_color: Some(p.text_main),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn card_style(p: Palette, radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.bg_card)),
        text_color: Some(p.text_main),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: radius.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.06),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        },
    }
}

pub fn badge_style(p: Palette, highlighted: bool) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(if highlighted {
            p.accent_light
        } else {
            p.bg_main
        })),
        text_color: Some(if highlighted { p.accent } else { p.text_muted }),
        border: Border {
            color: if highlighted { p.accent } else { p.border },
            width: 1.0,
            radius: 4.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn btn_primary(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.accent_hover,
            button::Status::Disabled => p.border,
            button::Status::Active => p.accent,
        };
        let fg = match status {
            button::Status::Disabled => p.text_muted,
            _ => p.text_on_accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: bg,
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn btn_secondary(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.bg_hover,
            button::Status::Disabled => p.bg_main,
            button::Status::Active => p.bg_card,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if matches!(status, button::Status::Disabled) {
                p.text_muted
            } else {
                p.text_main
            },
            border: Border {
                color: p.border,
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn btn_danger(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.danger_bg,
            _ => p.bg_card,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.danger,
            border: Border {
                color: p.danger,
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn btn_nav_tab(p: Palette, is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = if is_active {
            Some(Background::Color(p.accent_light))
        } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
            Some(Background::Color(p.bg_hover))
        } else {
            None
        };
        button::Style {
            background: bg,
            text_color: if is_active {
                p.accent
            } else if matches!(status, button::Status::Hovered) {
                p.text_main
            } else {
                p.text_muted
            },
            border: Border {
                color: if is_active { p.accent } else { Color::TRANSPARENT },
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Style de carte de texte dans l'`Index Textuum` (compatible drag-and-drop).
pub fn sidebar_text_card_style(
    p: Palette,
    is_selected: bool,
    is_dragging_source: bool,
) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let bg = if is_dragging_source {
            p.bg_hover
        } else if is_selected {
            p.accent_light
        } else {
            p.bg_card
        };
        let border_color = if is_dragging_source {
            p.text_muted
        } else if is_selected {
            p.accent
        } else {
            p.border
        };
        container::Style {
            background: Some(Background::Color(bg)),
            text_color: Some(if is_dragging_source {
                p.text_muted
            } else {
                p.text_main
            }),
            border: Border {
                color: border_color,
                width: if is_selected { 1.5 } else { 1.0 },
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Style de l'en-tête de dossier (`Scrinium`) avec retours visuels de dépôt et de fusion.
pub fn folder_header_style(
    p: Palette,
    is_expanded: bool,
    is_drop_into: bool,
    is_merge_target: bool,
    is_dragging_source: bool,
) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let (bg, border_col, border_width) = if is_merge_target {
            (p.success_bg, p.success, 2.0)
        } else if is_drop_into {
            (p.accent_light, p.accent, 2.0)
        } else if is_dragging_source {
            (p.bg_hover, p.text_muted, 1.0)
        } else if is_expanded {
            (p.accent_light, p.border, 1.0)
        } else {
            (p.bg_card, p.border, 1.0)
        };
        container::Style {
            background: Some(Background::Color(bg)),
            text_color: Some(if is_dragging_source {
                p.text_muted
            } else {
                p.text_main
            }),
            border: Border {
                color: border_col,
                width: border_width,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Filet vertical subtil guidant les textes indentés à l'intérieur d'un dossier ouvert.
pub fn folder_children_guide_style(p: Palette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.border)),
        ..container::Style::default()
    }
}

/// Ligne d'insertion horizontale (3 px quand active, transparente sinon, sans saut de mise en page).
pub fn drop_indicator_line_style(p: Palette, active: bool) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(if active {
            p.accent
        } else {
            Color::TRANSPARENT
        })),
        border: Border {
            radius: 2.0.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}

/// Zone de dépôt affichée à l'intérieur d'un dossier vide.
pub fn empty_folder_drop_style(p: Palette, active: bool) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(if active {
            p.accent_light
        } else {
            p.bg_main
        })),
        text_color: Some(if active { p.accent } else { p.text_muted }),
        border: Border {
            color: if active { p.accent } else { p.border },
            width: if active { 1.5 } else { 1.0 },
            radius: 6.0.into(),
        },
        ..container::Style::default()
    }
}

pub fn input_style(p: Palette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let border_color = match status {
            text_input::Status::Focused => p.accent,
            text_input::Status::Hovered => p.text_muted,
            _ => p.border,
        };
        text_input::Style {
            background: Background::Color(p.bg_main),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 6.0.into(),
            },
            icon: p.text_muted,
            placeholder: p.text_muted,
            value: p.text_main,
            selection: p.bg_hover,
        }
    }
}

/// Style de carte cliquable du portail *Atrium*.
pub fn btn_portal_card(p: Palette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(if hovered {
                p.accent_light
            } else {
                p.bg_card
            })),
            text_color: p.text_main,
            border: Border {
                color: if hovered { p.accent } else { p.border },
                width: if hovered { 1.5 } else { 1.0 },
                radius: 12.0.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, if hovered { 0.10 } else { 0.05 }),
                offset: Vector::new(0.0, if hovered { 4.0 } else { 2.0 }),
                blur_radius: if hovered { 12.0 } else { 6.0 },
            },
        }
    }
}

/// Style de carte journalière dans l'*Ordo Hebdomadalis*.
pub fn planner_day_card_style(p: Palette, completed: bool) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(if completed {
            p.success_bg
        } else {
            p.bg_card
        })),
        text_color: Some(p.text_main),
        border: Border {
            color: if completed { p.success } else { p.border },
            width: if completed { 1.5 } else { 1.0 },
            radius: 10.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.04),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 6.0,
        },
    }
}

/// État visuel d'un bouton de réponse QCM dans les jeux Leitner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QcmOptionState {
    Interactive,
    Correct,
    Incorrect,
    NeutralDisabled,
}

pub fn btn_qcm_option(
    p: Palette,
    state: QcmOptionState,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| match state {
        QcmOptionState::Interactive => {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(Background::Color(if hovered {
                    p.accent_light
                } else {
                    p.bg_main
                })),
                text_color: if hovered { p.accent } else { p.text_main },
                border: Border {
                    color: if hovered { p.accent } else { p.border },
                    width: 2.0,
                    radius: 8.0.into(),
                },
                shadow: Shadow::default(),
            }
        }
        QcmOptionState::Correct => button::Style {
            background: Some(Background::Color(p.success_bg)),
            text_color: p.success,
            border: Border {
                color: p.success,
                width: 2.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        },
        QcmOptionState::Incorrect => button::Style {
            background: Some(Background::Color(p.danger_bg)),
            text_color: p.danger,
            border: Border {
                color: p.danger,
                width: 2.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        },
        QcmOptionState::NeutralDisabled => button::Style {
            background: Some(Background::Color(p.bg_main)),
            text_color: p.text_muted,
            border: Border {
                color: p.border,
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        },
    }
}

/// Style de cellule journalière cliquable dans les *Fasti Romani*.
pub fn btn_calendar_day(
    p: Palette,
    is_selected: bool,
    is_cardinal: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let bg = if is_selected {
            p.accent
        } else if hovered {
            p.bg_hover
        } else if is_cardinal {
            p.accent_light
        } else {
            p.bg_card
        };

        let fg = if is_selected {
            p.text_on_accent
        } else if is_cardinal {
            p.accent
        } else {
            p.text_main
        };

        let border_color = if is_selected || is_cardinal || hovered {
            p.accent
        } else {
            p.border
        };

        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: border_color,
                width: if is_selected { 2.0 } else { 1.0 },
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

/// Style de badge pour les 5 boîtes Leitner (`B1`..`B5`).
pub fn leitner_box_badge(p: Palette, box_num: u8) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let (fg, border_col) = match box_num {
            1 => (p.danger, p.danger),
            2 => (Color::from_rgb8(0xE6, 0x51, 0x00), Color::from_rgb8(0xEF, 0x6C, 0x00)),
            3 => (Color::from_rgb8(0xC7, 0x91, 0x00), Color::from_rgb8(0xF5, 0x7F, 0x17)),
            4 => (p.success, p.success),
            _ => (Color::from_rgb8(0x00, 0x79, 0x6B), Color::from_rgb8(0x00, 0x89, 0x7B)),
        };
        container::Style {
            background: Some(Background::Color(p.bg_main)),
            text_color: Some(fg),
            border: Border {
                color: border_col,
                width: 1.0,
                radius: 5.0.into(),
            },
            ..container::Style::default()
        }
    }
}
