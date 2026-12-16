use iced::widget::{button, column, container, horizontal_space, row, svg, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Shadow, Vector};

use magister_core::SeasonalTheme;

use crate::theme::{
    btn_secondary, Palette, ThemeMode, SANS_REGULAR, SANS_SEMIBOLD, SERIF_BOLD, SERIF_ITALIC,
};
use crate::Message;

// ============================================================================
// Ornements vectoriels SVG — Décembre (houx), Noël (25 déc.) & Nouvel An (1er jan.)
// ============================================================================

/// Rameau de houx gauche : 3 feuilles dentelées vert sapin + nervures + grappe de 3 baies rouges.
pub const HOLLY_BRANCH_LEFT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 180 42">
  <g fill="none" stroke-linecap="round" stroke-linejoin="round">
    <!-- Tige -->
    <path d="M8,22 C45,20 95,22 168,20" stroke="#3B5323" stroke-width="2.2"/>
    <!-- Feuille gauche superieure -->
    <path d="M26,21 C20,11 32,4 44,7 C48,3 58,4 64,10 C71,12 72,18 65,21 C54,24 38,24 26,21 Z" fill="#1E5631" stroke="#133A20" stroke-width="1.2"/>
    <path d="M29,20 C42,15 54,13 64,12" stroke="#68A357" stroke-width="1"/>
    <!-- Feuille gauche inferieure -->
    <path d="M26,22 C22,31 34,38 46,35 C52,39 62,37 67,30 C72,27 71,22 63,21 C51,19 37,20 26,22 Z" fill="#2A6F3F" stroke="#133A20" stroke-width="1.2"/>
    <path d="M30,23 C43,27 54,29 65,29" stroke="#7BB661" stroke-width="1"/>
    <!-- Feuille droite superieure -->
    <path d="M98,21 C102,11 114,5 126,9 C133,5 144,8 148,14 C156,16 156,21 146,22 C131,24 114,23 98,21 Z" fill="#2A6F3F" stroke="#133A20" stroke-width="1.2"/>
    <path d="M103,20 C118,16 132,14 146,15" stroke="#7BB661" stroke-width="1"/>
    <!-- Feuille droite inferieure -->
    <path d="M106,22 C110,32 123,37 134,33 C141,37 151,34 156,28 C163,25 162,21 152,21 C138,20 122,20 106,22 Z" fill="#1E5631" stroke="#133A20" stroke-width="1.2"/>
    <path d="M111,23 C125,27 139,28 153,27" stroke="#68A357" stroke-width="1"/>
    <!-- Grappe de baies de houx (gauche) -->
    <circle cx="24" cy="18" r="4.6" fill="#C62828" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="22.6" cy="16.5" r="1.4" fill="#FFCDD2"/>
    <circle cx="31" cy="24" r="4.6" fill="#D32F2F" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="29.6" cy="22.5" r="1.4" fill="#FFCDD2"/>
    <circle cx="21" cy="26" r="4.3" fill="#B71C1C" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="19.7" cy="24.6" r="1.3" fill="#FFCDD2"/>
    <!-- Grappe de baies de houx (droite) -->
    <circle cx="96" cy="18" r="4.3" fill="#D32F2F" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="94.7" cy="16.7" r="1.3" fill="#FFCDD2"/>
    <circle cx="103" cy="24" r="4.3" fill="#C62828" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="101.7" cy="22.7" r="1.3" fill="#FFCDD2"/>
    <circle cx="94" cy="25" r="3.9" fill="#B71C1C" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="92.8" cy="23.8" r="1.2" fill="#FFCDD2"/>
  </g>
</svg>"##;

/// Rameau de houx droit (miroir horizontal).
pub const HOLLY_BRANCH_RIGHT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 180 42">
  <g transform="translate(180,0) scale(-1,1)" fill="none" stroke-linecap="round" stroke-linejoin="round">
    <path d="M8,22 C45,20 95,22 168,20" stroke="#3B5323" stroke-width="2.2"/>
    <path d="M26,21 C20,11 32,4 44,7 C48,3 58,4 64,10 C71,12 72,18 65,21 C54,24 38,24 26,21 Z" fill="#1E5631" stroke="#133A20" stroke-width="1.2"/>
    <path d="M29,20 C42,15 54,13 64,12" stroke="#68A357" stroke-width="1"/>
    <path d="M26,22 C22,31 34,38 46,35 C52,39 62,37 67,30 C72,27 71,22 63,21 C51,19 37,20 26,22 Z" fill="#2A6F3F" stroke="#133A20" stroke-width="1.2"/>
    <path d="M30,23 C43,27 54,29 65,29" stroke="#7BB661" stroke-width="1"/>
    <path d="M98,21 C102,11 114,5 126,9 C133,5 144,8 148,14 C156,16 156,21 146,22 C131,24 114,23 98,21 Z" fill="#2A6F3F" stroke="#133A20" stroke-width="1.2"/>
    <path d="M103,20 C118,16 132,14 146,15" stroke="#7BB661" stroke-width="1"/>
    <path d="M106,22 C110,32 123,37 134,33 C141,37 151,34 156,28 C163,25 162,21 152,21 C138,20 122,20 106,22 Z" fill="#1E5631" stroke="#133A20" stroke-width="1.2"/>
    <path d="M111,23 C125,27 139,28 153,27" stroke="#68A357" stroke-width="1"/>
    <circle cx="24" cy="18" r="4.6" fill="#C62828" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="22.6" cy="16.5" r="1.4" fill="#FFCDD2"/>
    <circle cx="31" cy="24" r="4.6" fill="#D32F2F" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="29.6" cy="22.5" r="1.4" fill="#FFCDD2"/>
    <circle cx="21" cy="26" r="4.3" fill="#B71C1C" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="19.7" cy="24.6" r="1.3" fill="#FFCDD2"/>
    <circle cx="96" cy="18" r="4.3" fill="#D32F2F" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="94.7" cy="16.7" r="1.3" fill="#FFCDD2"/>
    <circle cx="103" cy="24" r="4.3" fill="#C62828" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="101.7" cy="22.7" r="1.3" fill="#FFCDD2"/>
    <circle cx="94" cy="25" r="3.9" fill="#B71C1C" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="92.8" cy="23.8" r="1.2" fill="#FFCDD2"/>
  </g>
</svg>"##;

/// Ornement spécial Noël (25 décembre) : houx + étoile dorée à 8 branches (Stella Bethleem) + ruban d'or.
pub const CHRISTMAS_ORNAMENT_LEFT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 44">
  <g fill="none" stroke-linecap="round" stroke-linejoin="round">
    <path d="M10,22 C58,18 118,26 190,22" stroke="#D4AF37" stroke-width="2"/>
    <!-- Etoile de Bethleem doree -->
    <polygon points="24,6 27,18 39,22 27,26 24,38 21,26 9,22 21,18" fill="#E6B84C" stroke="#9A6B16" stroke-width="1"/>
    <polygon points="24,13 26,20 33,22 26,24 24,31 22,24 15,22 22,20" fill="#FFF3C4"/>
    <!-- Feuilles de houx -->
    <path d="M56,22 C52,11 65,4 78,8 C85,4 96,7 101,14 C109,16 108,22 98,22 C84,24 69,23 56,22 Z" fill="#1E5631" stroke="#133A20" stroke-width="1.2"/>
    <path d="M61,20 C75,16 87,14 98,15" stroke="#7BB661" stroke-width="1"/>
    <path d="M58,23 C55,33 69,39 81,35 C89,39 100,36 104,29 C110,26 109,22 99,22 C85,21 71,21 58,23 Z" fill="#2A6F3F" stroke="#133A20" stroke-width="1.2"/>
    <path d="M63,24 C77,28 89,29 101,28" stroke="#7BB661" stroke-width="1"/>
    <!-- Baies rouges -->
    <circle cx="54" cy="18" r="4.6" fill="#D32F2F" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="52.6" cy="16.6" r="1.4" fill="#FFCDD2"/>
    <circle cx="61" cy="24" r="4.6" fill="#C62828" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="59.6" cy="22.6" r="1.4" fill="#FFCDD2"/>
    <circle cx="52" cy="26" r="4.2" fill="#B71C1C" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="50.7" cy="24.7" r="1.2" fill="#FFCDD2"/>
    <!-- Seconde petite etoile doree et feuilles -->
    <polygon points="134,11 136,19 144,22 136,25 134,33 132,25 124,22 132,19" fill="#E6B84C" stroke="#9A6B16" stroke-width="0.9"/>
    <circle cx="166" cy="19" r="3.8" fill="#D32F2F" stroke="#7F1515" stroke-width="0.8"/>
    <circle cx="173" cy="24" r="3.8" fill="#C62828" stroke="#7F1515" stroke-width="0.8"/>
    <circle cx="165" cy="26" r="3.5" fill="#B71C1C" stroke="#7F1515" stroke-width="0.8"/>
  </g>
</svg>"##;

/// Ornement spécial Noël droit (miroir horizontal).
pub const CHRISTMAS_ORNAMENT_RIGHT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 44">
  <g transform="translate(200,0) scale(-1,1)" fill="none" stroke-linecap="round" stroke-linejoin="round">
    <path d="M10,22 C58,18 118,26 190,22" stroke="#D4AF37" stroke-width="2"/>
    <polygon points="24,6 27,18 39,22 27,26 24,38 21,26 9,22 21,18" fill="#E6B84C" stroke="#9A6B16" stroke-width="1"/>
    <polygon points="24,13 26,20 33,22 26,24 24,31 22,24 15,22 22,20" fill="#FFF3C4"/>
    <path d="M56,22 C52,11 65,4 78,8 C85,4 96,7 101,14 C109,16 108,22 98,22 C84,24 69,23 56,22 Z" fill="#1E5631" stroke="#133A20" stroke-width="1.2"/>
    <path d="M61,20 C75,16 87,14 98,15" stroke="#7BB661" stroke-width="1"/>
    <path d="M58,23 C55,33 69,39 81,35 C89,39 100,36 104,29 C110,26 109,22 99,22 C85,21 71,21 58,23 Z" fill="#2A6F3F" stroke="#133A20" stroke-width="1.2"/>
    <path d="M63,24 C77,28 89,29 101,28" stroke="#7BB661" stroke-width="1"/>
    <circle cx="54" cy="18" r="4.6" fill="#D32F2F" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="52.6" cy="16.6" r="1.4" fill="#FFCDD2"/>
    <circle cx="61" cy="24" r="4.6" fill="#C62828" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="59.6" cy="22.6" r="1.4" fill="#FFCDD2"/>
    <circle cx="52" cy="26" r="4.2" fill="#B71C1C" stroke="#7F1515" stroke-width="0.9"/>
    <circle cx="50.7" cy="24.7" r="1.2" fill="#FFCDD2"/>
    <polygon points="134,11 136,19 144,22 136,25 134,33 132,25 124,22 132,19" fill="#E6B84C" stroke="#9A6B16" stroke-width="0.9"/>
    <circle cx="166" cy="19" r="3.8" fill="#D32F2F" stroke="#7F1515" stroke-width="0.8"/>
    <circle cx="173" cy="24" r="3.8" fill="#C62828" stroke="#7F1515" stroke-width="0.8"/>
    <circle cx="165" cy="26" r="3.5" fill="#B71C1C" stroke="#7F1515" stroke-width="0.8"/>
  </g>
</svg>"##;

/// Ornement spécial 1er janvier (Kalendae Ianuariae) : rameaux de laurier doré et pièces d'or (*strenae*).
pub const NEW_YEAR_LAUREL_LEFT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 44">
  <g fill="none" stroke-linecap="round" stroke-linejoin="round">
    <!-- Rameau dore -->
    <path d="M12,24 C65,20 125,22 188,22" stroke="#B8860B" stroke-width="2.2"/>
    <!-- Piece romaine doree (strena / aureus) -->
    <circle cx="26" cy="22" r="12" fill="#E6B84C" stroke="#8C6208" stroke-width="1.5"/>
    <circle cx="26" cy="22" r="8.5" fill="none" stroke="#FFF3C4" stroke-width="1"/>
    <polygon points="26,15 28,20 33,22 28,24 26,29 24,24 19,22 24,20" fill="#8E2B1D"/>
    <!-- Paires de feuilles de laurier dore -->
    <path d="M54,21 C60,10 74,7 84,12 C76,19 65,22 54,21 Z" fill="#D4AF37" stroke="#8C6208" stroke-width="1"/>
    <path d="M54,23 C60,34 74,37 84,32 C76,25 65,22 54,23 Z" fill="#C59B27" stroke="#8C6208" stroke-width="1"/>
    <path d="M90,21 C96,10 110,7 120,12 C112,19 101,22 90,21 Z" fill="#E6B84C" stroke="#8C6208" stroke-width="1"/>
    <path d="M90,23 C96,34 110,37 120,32 C112,25 101,22 90,23 Z" fill="#D4AF37" stroke="#8C6208" stroke-width="1"/>
    <path d="M126,21 C132,10 146,7 156,12 C148,19 137,22 126,21 Z" fill="#D4AF37" stroke="#8C6208" stroke-width="1"/>
    <path d="M126,23 C132,34 146,37 156,32 C148,25 137,22 126,23 Z" fill="#C59B27" stroke="#8C6208" stroke-width="1"/>
    <!-- Baies de laurier pourpre -->
    <circle cx="88" cy="22" r="3.4" fill="#8E2B1D" stroke="#5A1A11" stroke-width="0.8"/>
    <circle cx="124" cy="22" r="3.4" fill="#8E2B1D" stroke="#5A1A11" stroke-width="0.8"/>
    <circle cx="164" cy="22" r="4" fill="#E6B84C" stroke="#8C6208" stroke-width="1"/>
    <polygon points="182,13 184,20 191,22 184,24 182,31 180,24 173,22 180,20" fill="#E6B84C" stroke="#8C6208" stroke-width="0.8"/>
  </g>
</svg>"##;

/// Ornement spécial 1er janvier droit (miroir horizontal).
pub const NEW_YEAR_LAUREL_RIGHT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 200 44">
  <g transform="translate(200,0) scale(-1,1)" fill="none" stroke-linecap="round" stroke-linejoin="round">
    <path d="M12,24 C65,20 125,22 188,22" stroke="#B8860B" stroke-width="2.2"/>
    <circle cx="26" cy="22" r="12" fill="#E6B84C" stroke="#8C6208" stroke-width="1.5"/>
    <circle cx="26" cy="22" r="8.5" fill="none" stroke="#FFF3C4" stroke-width="1"/>
    <polygon points="26,15 28,20 33,22 28,24 26,29 24,24 19,22 24,20" fill="#8E2B1D"/>
    <path d="M54,21 C60,10 74,7 84,12 C76,19 65,22 54,21 Z" fill="#D4AF37" stroke="#8C6208" stroke-width="1"/>
    <path d="M54,23 C60,34 74,37 84,32 C76,25 65,22 54,23 Z" fill="#C59B27" stroke="#8C6208" stroke-width="1"/>
    <path d="M90,21 C96,10 110,7 120,12 C112,19 101,22 90,21 Z" fill="#E6B84C" stroke="#8C6208" stroke-width="1"/>
    <path d="M90,23 C96,34 110,37 120,32 C112,25 101,22 90,23 Z" fill="#D4AF37" stroke="#8C6208" stroke-width="1"/>
    <path d="M126,21 C132,10 146,7 156,12 C148,19 137,22 126,21 Z" fill="#D4AF37" stroke="#8C6208" stroke-width="1"/>
    <path d="M126,23 C132,34 146,37 156,32 C148,25 137,22 126,23 Z" fill="#C59B27" stroke="#8C6208" stroke-width="1"/>
    <circle cx="88" cy="22" r="3.4" fill="#8E2B1D" stroke="#5A1A11" stroke-width="0.8"/>
    <circle cx="124" cy="22" r="3.4" fill="#8E2B1D" stroke="#5A1A11" stroke-width="0.8"/>
    <circle cx="164" cy="22" r="4" fill="#E6B84C" stroke="#8C6208" stroke-width="1"/>
    <polygon points="182,13 184,20 191,22 184,24 182,31 180,24 173,22 180,20" fill="#E6B84C" stroke="#8C6208" stroke-width="0.8"/>
  </g>
</svg>"##;

fn ornament_handles(theme: SeasonalTheme) -> (svg::Handle, svg::Handle) {
    match theme {
        SeasonalTheme::DecemberHolly => (
            svg::Handle::from_memory(HOLLY_BRANCH_LEFT_SVG),
            svg::Handle::from_memory(HOLLY_BRANCH_RIGHT_SVG),
        ),
        SeasonalTheme::ChristmasDay => (
            svg::Handle::from_memory(CHRISTMAS_ORNAMENT_LEFT_SVG),
            svg::Handle::from_memory(CHRISTMAS_ORNAMENT_RIGHT_SVG),
        ),
        SeasonalTheme::NewYearsDay => (
            svg::Handle::from_memory(NEW_YEAR_LAUREL_LEFT_SVG),
            svg::Handle::from_memory(NEW_YEAR_LAUREL_RIGHT_SVG),
        ),
        SeasonalTheme::None => (
            svg::Handle::from_memory(HOLLY_BRANCH_LEFT_SVG),
            svg::Handle::from_memory(HOLLY_BRANCH_RIGHT_SVG),
        ),
    }
}

fn festive_strip_colors(theme: SeasonalTheme, mode: ThemeMode) -> (Color, Color, Color) {
    match (theme, mode) {
        (SeasonalTheme::DecemberHolly, ThemeMode::ParchmentLight) => (
            Color::from_rgb8(0xEC, 0xF3, 0xEA),
            Color::from_rgb8(0x2A, 0x6F, 0x3F),
            Color::from_rgb8(0x1E, 0x56, 0x31),
        ),
        (SeasonalTheme::DecemberHolly, ThemeMode::CopperDark) => (
            Color::from_rgb8(0x1A, 0x26, 0x1C),
            Color::from_rgb8(0x3E, 0x7A, 0x4A),
            Color::from_rgb8(0x9C, 0xD1, 0xA2),
        ),
        (SeasonalTheme::ChristmasDay, ThemeMode::ParchmentLight) => (
            Color::from_rgb8(0xFD, 0xF3, 0xE1),
            Color::from_rgb8(0xC9, 0x97, 0x2C),
            Color::from_rgb8(0x8E, 0x2B, 0x1D),
        ),
        (SeasonalTheme::ChristmasDay, ThemeMode::CopperDark) => (
            Color::from_rgb8(0x2B, 0x1D, 0x18),
            Color::from_rgb8(0xD4, 0xAF, 0x37),
            Color::from_rgb8(0xF6, 0xD3, 0x65),
        ),
        (SeasonalTheme::NewYearsDay, ThemeMode::ParchmentLight) => (
            Color::from_rgb8(0xFA, 0xF1, 0xDC),
            Color::from_rgb8(0xC5, 0x9B, 0x27),
            Color::from_rgb8(0x7B, 0x56, 0x0A),
        ),
        (SeasonalTheme::NewYearsDay, ThemeMode::CopperDark) => (
            Color::from_rgb8(0x26, 0x20, 0x14),
            Color::from_rgb8(0xE6, 0xB8, 0x4C),
            Color::from_rgb8(0xF5, 0xD7, 0x7F),
        ),
        (SeasonalTheme::None, _) => (Color::TRANSPARENT, Color::TRANSPARENT, Color::TRANSPARENT),
    }
}

/// Frise supérieure décorant le haut de la fenêtre en décembre, à Noël (25 déc.) et au 1er janvier.
pub fn view_seasonal_top_border<'a>(
    theme: SeasonalTheme,
    show_banner: bool,
    mode: ThemeMode,
    palette: Palette,
) -> Option<Element<'a, Message>> {
    if !theme.has_window_decoration() {
        return None;
    }

    let (left_svg, right_svg) = ornament_handles(theme);
    let (bg_col, border_col, title_col) = festive_strip_colors(theme, mode);

    let center_label = match theme {
        SeasonalTheme::DecemberHolly => "Mensis December  •  Folia et Bacae Ilicis",
        SeasonalTheme::ChristmasDay => "★  FELIX AC FAUSTUS NATALIS DOMINI  ★",
        SeasonalTheme::NewYearsDay => "✦  KALENDAE IANUARIAE  •  FELIX ANNUS NOVUS  ✦",
        SeasonalTheme::None => "",
    };

    let mut center_row = row![text(center_label)
        .font(SERIF_BOLD)
        .size(13)
        .color(title_col)
        .shaping(text::Shaping::Advanced),]
    .spacing(12)
    .align_y(Alignment::Center);

    if theme.greeting_latin().is_some() {
        let toggle_txt = if show_banner {
            "Occultare Nuntium"
        } else {
            "Legere Nuntium Festivum"
        };
        center_row = center_row.push(
            button(
                text(toggle_txt)
                    .font(SANS_SEMIBOLD)
                    .size(11)
                    .shaping(text::Shaping::Advanced),
            )
            .on_press(Message::ToggleSeasonalBanner)
            .style(btn_secondary(palette))
            .padding([3, 10]),
        );
    }

    let bar = container(
        row![
            svg(left_svg)
                .width(Length::Fixed(160.0))
                .height(Length::Fixed(32.0)),
            horizontal_space(),
            center_row,
            horizontal_space(),
            svg(right_svg)
                .width(Length::Fixed(160.0))
                .height(Length::Fixed(32.0)),
        ]
        .align_y(Alignment::Center)
        .padding([2, 14]),
    )
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(bg_col)),
        border: Border {
            color: border_col,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    });

    Some(bar.into())
}

/// Frise inférieure décorant le bas de la fenêtre en décembre, à Noël et au 1er janvier.
pub fn view_seasonal_bottom_border<'a>(
    theme: SeasonalTheme,
    mode: ThemeMode,
) -> Option<Element<'a, Message>> {
    if !theme.has_window_decoration() {
        return None;
    }

    let (left_svg, right_svg) = ornament_handles(theme);
    let (bg_col, border_col, title_col) = festive_strip_colors(theme, mode);

    let center_motto = match theme {
        SeasonalTheme::DecemberHolly => "Hiems et Bruma  •  Linguae Magister",
        SeasonalTheme::ChristmasDay => "Gloria in excelsis Deo, et in terra pax hominibus bonae voluntatis",
        SeasonalTheme::NewYearsDay => "Bona verba, strenae et fausta omina in annum novum",
        SeasonalTheme::None => "",
    };

    let bar = container(
        row![
            svg(left_svg)
                .width(Length::Fixed(130.0))
                .height(Length::Fixed(24.0)),
            horizontal_space(),
            text(center_motto)
                .font(SERIF_ITALIC)
                .size(12)
                .color(title_col)
                .shaping(text::Shaping::Advanced),
            horizontal_space(),
            svg(right_svg)
                .width(Length::Fixed(130.0))
                .height(Length::Fixed(24.0)),
        ]
        .align_y(Alignment::Center)
        .padding([1, 14]),
    )
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(bg_col)),
        border: Border {
            color: border_col,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    });

    Some(bar.into())
}

/// Carte festive affichée le 25 décembre (Noël aux IVe–VIe s.) et le 1er janvier (Kalendes de janvier au Ier s.)
/// avec vœux et court récit historique rédigés en latin classique.
pub fn view_seasonal_greeting_banner<'a>(
    theme: SeasonalTheme,
    show_banner: bool,
    mode: ThemeMode,
    palette: Palette,
) -> Option<Element<'a, Message>> {
    if !show_banner {
        return None;
    }
    let greeting = theme.greeting_latin()?;
    let subtitle = theme.subtitle_latin()?;
    let essay = theme.historical_essay_latin()?;

    let (left_svg, right_svg) = ornament_handles(theme);
    let (bg_col, border_col, title_col) = festive_strip_colors(theme, mode);

    let header_row = row![
        svg(left_svg)
            .width(Length::Fixed(120.0))
            .height(Length::Fixed(28.0)),
        column![
            text(greeting)
                .font(SERIF_BOLD)
                .size(22)
                .color(title_col)
                .shaping(text::Shaping::Advanced),
            text(subtitle)
                .font(SANS_SEMIBOLD)
                .size(11)
                .color(palette.text_muted)
                .shaping(text::Shaping::Advanced),
        ]
        .spacing(2)
        .align_x(Alignment::Center)
        .width(Length::Fill),
        svg(right_svg)
            .width(Length::Fixed(120.0))
            .height(Length::Fixed(28.0)),
        button(
            text("×")
                .font(SANS_SEMIBOLD)
                .size(15)
                .shaping(text::Shaping::Advanced),
        )
        .on_press(Message::ToggleSeasonalBanner)
        .style(btn_secondary(palette))
        .padding([2, 8]),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let card = container(
        column![
            header_row,
            text(essay)
                .font(SANS_REGULAR)
                .size(13)
                .color(palette.text_main)
                .shaping(text::Shaping::Advanced),
        ]
        .spacing(8)
        .max_width(1140),
    )
    .width(Length::Fill)
    .center_x(Length::Fill)
    .padding([12, 24])
    .style(move |_| container::Style {
        background: Some(Background::Color(bg_col)),
        text_color: Some(palette.text_main),
        border: Border {
            color: border_col,
            width: 1.5,
            radius: 0.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.08),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 6.0,
        },
    });

    Some(card.into())
}
