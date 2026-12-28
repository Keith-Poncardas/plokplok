//! Horological Minimalism Light & Dark palettes (`docs/design/tokens.json`) and `iced` styles.

use iced::border::Radius;
use iced::widget::{button, container, rule, slider, toggler};
use iced::{Background, Border, Color, Shadow, Theme, theme};

use crate::state::{NoticeKind, UiThemeMode};

/// Standard uniform button height across the management GUI (`docs/design/design-system.md` §6).
pub const BUTTON_HEIGHT: f32 = 36.0;

/// Control corner radius (`docs/design/tokens.json`: `radii.control`).
pub const RADIUS_CONTROL: f32 = 8.0;

/// Card and preview container corner radius (`docs/design/tokens.json`: `radii.card`).
pub const RADIUS_CARD: f32 = 12.0;

/// Exact RGB triplet matching `docs/design/tokens.json` for deterministic parity testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenRgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl TokenRgb {
    /// Creates an exact 8-bit sRGB color triplet.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Formats as uppercase `#RRGGBB` hex string matching `docs/design/tokens.json`.
    pub fn to_hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Converts to an opaque `iced::Color`.
    pub fn to_color(self) -> Color {
        Color::from_rgb8(self.r, self.g, self.b)
    }

    /// Converts to a translucent `iced::Color` with explicit alpha `0.0..=1.0`.
    pub fn with_alpha(self, alpha: f32) -> Color {
        Color::from_rgba8(self.r, self.g, self.b, alpha.clamp(0.0, 1.0))
    }
}

/// All 15 semantic UI tokens mapped 1:1 from `docs/design/tokens.json` (`ui.dark` & `ui.light`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiPalette {
    pub surface_canvas: TokenRgb,
    pub surface_card: TokenRgb,
    pub surface_elevated: TokenRgb,
    pub border_subtle: TokenRgb,
    pub border_strong: TokenRgb,
    pub text_primary: TokenRgb,
    pub text_secondary: TokenRgb,
    pub text_muted: TokenRgb,
    pub accent_primary: TokenRgb,
    pub accent_primary_fg: TokenRgb,
    pub action_primary_bg: TokenRgb,
    pub action_primary_fg: TokenRgb,
    pub status_success: TokenRgb,
    pub status_warning: TokenRgb,
    pub status_danger: TokenRgb,
}

impl UiPalette {
    /// Horological Minimalism Dark Mode palette (`ui.dark` in `docs/design/tokens.json`).
    pub const DARK: Self = Self {
        surface_canvas: TokenRgb::new(0x09, 0x09, 0x0B),
        surface_card: TokenRgb::new(0x12, 0x12, 0x15),
        surface_elevated: TokenRgb::new(0x1A, 0x1A, 0x1F),
        border_subtle: TokenRgb::new(0x24, 0x24, 0x29),
        border_strong: TokenRgb::new(0x36, 0x36, 0x3D),
        text_primary: TokenRgb::new(0xF4, 0xF4, 0xF5),
        text_secondary: TokenRgb::new(0xA1, 0xA1, 0xAA),
        text_muted: TokenRgb::new(0x71, 0x71, 0x7A),
        accent_primary: TokenRgb::new(0xF5, 0x9E, 0x0B),
        accent_primary_fg: TokenRgb::new(0x09, 0x09, 0x0B),
        action_primary_bg: TokenRgb::new(0xF4, 0xF4, 0xF5),
        action_primary_fg: TokenRgb::new(0x09, 0x09, 0x0B),
        status_success: TokenRgb::new(0x22, 0xC5, 0x5E),
        status_warning: TokenRgb::new(0xF5, 0x9E, 0x0B),
        status_danger: TokenRgb::new(0xEF, 0x44, 0x44),
    };

    /// Horological Minimalism Light Mode palette (`ui.light` in `docs/design/tokens.json`).
    pub const LIGHT: Self = Self {
        surface_canvas: TokenRgb::new(0xFA, 0xFA, 0xFA),
        surface_card: TokenRgb::new(0xFF, 0xFF, 0xFF),
        surface_elevated: TokenRgb::new(0xF4, 0xF4, 0xF5),
        border_subtle: TokenRgb::new(0xE4, 0xE4, 0xE7),
        border_strong: TokenRgb::new(0xD4, 0xD4, 0xD8),
        text_primary: TokenRgb::new(0x18, 0x18, 0x1B),
        text_secondary: TokenRgb::new(0x52, 0x52, 0x5B),
        text_muted: TokenRgb::new(0x71, 0x71, 0x7A),
        accent_primary: TokenRgb::new(0xD9, 0x77, 0x06),
        accent_primary_fg: TokenRgb::new(0xFF, 0xFF, 0xFF),
        action_primary_bg: TokenRgb::new(0x18, 0x18, 0x1B),
        action_primary_fg: TokenRgb::new(0xFA, 0xFA, 0xFA),
        status_success: TokenRgb::new(0x16, 0xA3, 0x4A),
        status_warning: TokenRgb::new(0xD9, 0x77, 0x06),
        status_danger: TokenRgb::new(0xDC, 0x26, 0x26),
    };

    /// Returns the palette matching `mode`.
    pub const fn for_mode(mode: UiThemeMode) -> Self {
        match mode {
            UiThemeMode::Dark => Self::DARK,
            UiThemeMode::Light => Self::LIGHT,
        }
    }

    /// Builds a custom `iced::Theme` configured with this palette's core colors.
    pub fn to_iced_theme(self, mode: UiThemeMode) -> Theme {
        let name = match mode {
            UiThemeMode::Dark => "PlokPlok Dark".to_owned(),
            UiThemeMode::Light => "PlokPlok Light".to_owned(),
        };
        Theme::custom(
            name,
            theme::Palette {
                background: self.surface_canvas.to_color(),
                text: self.text_primary.to_color(),
                primary: self.accent_primary.to_color(),
                success: self.status_success.to_color(),
                danger: self.status_danger.to_color(),
            },
        )
    }
}

/// Root window canvas container style.
pub fn canvas_container(palette: UiPalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.surface_canvas.to_color())),
        text_color: Some(palette.text_primary.to_color()),
        ..container::Style::default()
    }
}

/// Header and footer bar surface style (`surface.card`).
pub fn chrome_bar_container(palette: UiPalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.surface_card.to_color())),
        text_color: Some(palette.text_primary.to_color()),
        ..container::Style::default()
    }
}

/// Primary rounded card panel (`surface.card`, `border.subtle`, `12px` radius).
pub fn card_container(palette: UiPalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.surface_card.to_color())),
        text_color: Some(palette.text_primary.to_color()),
        border: Border {
            color: palette.border_subtle.to_color(),
            width: 1.0,
            radius: Radius::from(RADIUS_CARD),
        },
        shadow: Shadow::default(),
    }
}

/// Dark/framed embedded preview viewport bezel inside the preview card.
pub fn preview_stage_container(palette: UiPalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::BLACK)),
        border: Border {
            color: palette.border_subtle.to_color(),
            width: 1.0,
            radius: Radius::from(RADIUS_CONTROL),
        },
        ..container::Style::default()
    }
}

/// Pill track wrapping segmented controls (`surface.elevated`, `8px` radius, `3px` inner pad).
pub fn segmented_track_container(palette: UiPalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.surface_elevated.to_color())),
        border: Border {
            color: palette.border_subtle.to_color(),
            width: 1.0,
            radius: Radius::from(RADIUS_CONTROL),
        },
        ..container::Style::default()
    }
}

/// Status pill (`Active` in semantic green tint or `Not Set` in calm elevated neutral).
pub fn status_pill_container(palette: UiPalette, is_active: bool) -> container::Style {
    let (bg, border_color, text_color) = if is_active {
        (
            palette.status_success.with_alpha(0.14),
            palette.status_success.with_alpha(0.42),
            palette.status_success.to_color(),
        )
    } else {
        (
            palette.surface_elevated.to_color(),
            palette.border_subtle.to_color(),
            palette.text_secondary.to_color(),
        )
    };

    container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(text_color),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: Radius::from(999.0),
        },
        shadow: Shadow::default(),
    }
}

/// Small solid circular indicator dot (`8px` diameter).
pub fn status_dot_container(color: Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: Radius::from(999.0),
        },
        ..container::Style::default()
    }
}

/// Semantic inline notice banner container for success, info, warning, and error messages.
pub fn notice_container(palette: UiPalette, kind: NoticeKind) -> container::Style {
    let (bg, border_color, text_color) = match kind {
        NoticeKind::Success => (
            palette.status_success.with_alpha(0.14),
            palette.status_success.with_alpha(0.45),
            palette.status_success.to_color(),
        ),
        NoticeKind::Info => (
            palette.surface_elevated.to_color(),
            palette.border_strong.to_color(),
            palette.text_primary.to_color(),
        ),
        NoticeKind::Warning => (
            palette.status_warning.with_alpha(0.14),
            palette.status_warning.with_alpha(0.45),
            palette.status_warning.to_color(),
        ),
        NoticeKind::Error => (
            palette.status_danger.with_alpha(0.14),
            palette.status_danger.with_alpha(0.45),
            palette.status_danger.to_color(),
        ),
    };

    container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(text_color),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: Radius::from(RADIUS_CONTROL),
        },
        shadow: Shadow::default(),
    }
}

/// Compact dismiss action button styled cleanly inside a semantic inline notice banner.
pub fn notice_dismiss_button(
    palette: UiPalette,
    kind: NoticeKind,
    status: button::Status,
) -> button::Style {
    let tone = match kind {
        NoticeKind::Success => palette.status_success,
        NoticeKind::Info => palette.text_secondary,
        NoticeKind::Warning => palette.status_warning,
        NoticeKind::Error => palette.status_danger,
    };

    match status {
        button::Status::Hovered | button::Status::Pressed => button::Style {
            background: Some(Background::Color(tone.with_alpha(0.18))),
            text_color: palette.text_primary.to_color(),
            border: Border {
                color: tone.with_alpha(0.45),
                width: 1.0,
                radius: Radius::from(6.0),
            },
            shadow: Shadow::default(),
        },
        _ => button::Style {
            background: Some(Background::Color(Color::TRANSPARENT)),
            text_color: tone.to_color(),
            border: Border {
                color: tone.with_alpha(0.30),
                width: 1.0,
                radius: Radius::from(6.0),
            },
            shadow: Shadow::default(),
        },
    }
}

/// Hairline horizontal divider (`1px`, `border.subtle`).
pub fn hairline_rule(palette: UiPalette) -> rule::Style {
    rule::Style {
        color: palette.border_subtle.to_color(),
        width: 1,
        radius: Radius::from(0.0),
        fill_mode: rule::FillMode::Full,
    }
}

/// High-contrast solid primary CTA (`Save & Apply`).
pub fn primary_button(palette: UiPalette, status: button::Status) -> button::Style {
    match status {
        button::Status::Active => button::Style {
            background: Some(Background::Color(palette.action_primary_bg.to_color())),
            text_color: palette.action_primary_fg.to_color(),
            border: Border {
                color: palette.action_primary_bg.to_color(),
                width: 1.0,
                radius: Radius::from(RADIUS_CONTROL),
            },
            shadow: Shadow::default(),
        },
        button::Status::Hovered | button::Status::Pressed => button::Style {
            background: Some(Background::Color(
                palette.action_primary_bg.with_alpha(0.88),
            )),
            text_color: palette.action_primary_fg.to_color(),
            border: Border {
                color: palette.accent_primary.to_color(),
                width: 1.5,
                radius: Radius::from(RADIUS_CONTROL),
            },
            shadow: Shadow::default(),
        },
        button::Status::Disabled => button::Style {
            background: Some(Background::Color(palette.surface_elevated.to_color())),
            text_color: palette.text_muted.to_color(),
            border: Border {
                color: palette.border_subtle.to_color(),
                width: 1.0,
                radius: Radius::from(RADIUS_CONTROL),
            },
            shadow: Shadow::default(),
        },
    }
}

/// Secondary outline action button (`Fullscreen Preview`, `Open OS Settings`, `Reset`).
pub fn secondary_button(palette: UiPalette, status: button::Status) -> button::Style {
    match status {
        button::Status::Active => button::Style {
            background: Some(Background::Color(palette.surface_card.to_color())),
            text_color: palette.text_primary.to_color(),
            border: Border {
                color: palette.border_strong.to_color(),
                width: 1.0,
                radius: Radius::from(RADIUS_CONTROL),
            },
            shadow: Shadow::default(),
        },
        button::Status::Hovered | button::Status::Pressed => button::Style {
            background: Some(Background::Color(palette.surface_elevated.to_color())),
            text_color: palette.text_primary.to_color(),
            border: Border {
                color: palette.accent_primary.to_color(),
                width: 1.0,
                radius: Radius::from(RADIUS_CONTROL),
            },
            shadow: Shadow::default(),
        },
        button::Status::Disabled => button::Style {
            background: Some(Background::Color(palette.surface_card.to_color())),
            text_color: palette.text_muted.to_color(),
            border: Border {
                color: palette.border_subtle.to_color(),
                width: 1.0,
                radius: Radius::from(RADIUS_CONTROL),
            },
            shadow: Shadow::default(),
        },
    }
}

/// Compact ghost utility button (header Light/Dark theme switch).
pub fn ghost_button(palette: UiPalette, status: button::Status) -> button::Style {
    match status {
        button::Status::Active => button::Style {
            background: Some(Background::Color(palette.surface_elevated.to_color())),
            text_color: palette.text_secondary.to_color(),
            border: Border {
                color: palette.border_subtle.to_color(),
                width: 1.0,
                radius: Radius::from(RADIUS_CONTROL),
            },
            shadow: Shadow::default(),
        },
        button::Status::Hovered | button::Status::Pressed => button::Style {
            background: Some(Background::Color(palette.surface_elevated.to_color())),
            text_color: palette.text_primary.to_color(),
            border: Border {
                color: palette.border_strong.to_color(),
                width: 1.0,
                radius: Radius::from(RADIUS_CONTROL),
            },
            shadow: Shadow::default(),
        },
        button::Status::Disabled => button::Style {
            background: Some(Background::Color(Color::TRANSPARENT)),
            text_color: palette.text_muted.to_color(),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: Radius::from(RADIUS_CONTROL),
            },
            shadow: Shadow::default(),
        },
    }
}

/// Equal-width segmented control option button inside a `segmented_track_container`.
pub fn segmented_option_button(
    palette: UiPalette,
    selected: bool,
    status: button::Status,
) -> button::Style {
    if selected {
        return button::Style {
            background: Some(Background::Color(palette.surface_card.to_color())),
            text_color: palette.text_primary.to_color(),
            border: Border {
                color: palette.border_strong.to_color(),
                width: 1.0,
                radius: Radius::from(6.0),
            },
            shadow: Shadow::default(),
        };
    }

    match status {
        button::Status::Hovered | button::Status::Pressed => button::Style {
            background: Some(Background::Color(palette.surface_card.with_alpha(0.45))),
            text_color: palette.text_primary.to_color(),
            border: Border {
                color: Color::TRANSPARENT,
                width: 1.0,
                radius: Radius::from(6.0),
            },
            shadow: Shadow::default(),
        },
        _ => button::Style {
            background: Some(Background::Color(Color::TRANSPARENT)),
            text_color: palette.text_secondary.to_color(),
            border: Border {
                color: Color::TRANSPARENT,
                width: 1.0,
                radius: Radius::from(6.0),
            },
            shadow: Shadow::default(),
        },
    }
}

/// Skin swatch card button (`2px` warm amber border when selected, subtle/strong border otherwise).
pub fn skin_card_button(
    palette: UiPalette,
    selected: bool,
    status: button::Status,
) -> button::Style {
    if selected {
        return button::Style {
            background: Some(Background::Color(palette.accent_primary.with_alpha(0.10))),
            text_color: palette.text_primary.to_color(),
            border: Border {
                color: palette.accent_primary.to_color(),
                width: 2.0,
                radius: Radius::from(10.0),
            },
            shadow: Shadow::default(),
        };
    }

    match status {
        button::Status::Hovered | button::Status::Pressed => button::Style {
            background: Some(Background::Color(palette.surface_elevated.to_color())),
            text_color: palette.text_primary.to_color(),
            border: Border {
                color: palette.border_strong.to_color(),
                width: 1.0,
                radius: Radius::from(10.0),
            },
            shadow: Shadow::default(),
        },
        _ => button::Style {
            background: Some(Background::Color(palette.surface_card.to_color())),
            text_color: palette.text_secondary.to_color(),
            border: Border {
                color: palette.border_subtle.to_color(),
                width: 1.0,
                radius: Radius::from(10.0),
            },
            shadow: Shadow::default(),
        },
    }
}

/// Tactile slider style for `Clock Size` and `Brightness`.
pub fn custom_slider(palette: UiPalette, status: slider::Status) -> slider::Style {
    let active_ring = matches!(status, slider::Status::Hovered | slider::Status::Dragged);
    slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(palette.accent_primary.to_color()),
                Background::Color(palette.surface_elevated.to_color()),
            ),
            width: 4.0,
            border: Border {
                color: palette.border_subtle.to_color(),
                width: 0.5,
                radius: Radius::from(999.0),
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 6.5 },
            background: Background::Color(palette.text_primary.to_color()),
            border_width: if active_ring { 2.0 } else { 1.0 },
            border_color: if active_ring {
                palette.accent_primary.to_color()
            } else {
                palette.border_strong.to_color()
            },
        },
    }
}

/// Accessible pill toggle switch style for `Show Seconds`, `Show Date`, and `OLED Pixel Shift`.
pub fn custom_toggler(palette: UiPalette, status: toggler::Status) -> toggler::Style {
    match status {
        toggler::Status::Active { is_toggled } => {
            if is_toggled {
                toggler::Style {
                    background: palette.accent_primary.to_color(),
                    background_border_width: 1.0,
                    background_border_color: palette.accent_primary.to_color(),
                    foreground: palette.accent_primary_fg.to_color(),
                    foreground_border_width: 0.0,
                    foreground_border_color: Color::TRANSPARENT,
                }
            } else {
                toggler::Style {
                    background: palette.surface_elevated.to_color(),
                    background_border_width: 1.0,
                    background_border_color: palette.border_strong.to_color(),
                    foreground: palette.text_secondary.to_color(),
                    foreground_border_width: 0.0,
                    foreground_border_color: Color::TRANSPARENT,
                }
            }
        }
        toggler::Status::Hovered { is_toggled } => {
            if is_toggled {
                toggler::Style {
                    background: palette.accent_primary.with_alpha(0.90),
                    background_border_width: 1.0,
                    background_border_color: palette.text_primary.to_color(),
                    foreground: palette.accent_primary_fg.to_color(),
                    foreground_border_width: 0.0,
                    foreground_border_color: Color::TRANSPARENT,
                }
            } else {
                toggler::Style {
                    background: palette.surface_elevated.to_color(),
                    background_border_width: 1.0,
                    background_border_color: palette.accent_primary.to_color(),
                    foreground: palette.text_primary.to_color(),
                    foreground_border_width: 0.0,
                    foreground_border_color: Color::TRANSPARENT,
                }
            }
        }
        toggler::Status::Disabled => toggler::Style {
            background: palette.surface_elevated.to_color(),
            background_border_width: 1.0,
            background_border_color: palette.border_subtle.to_color(),
            foreground: palette.text_muted.to_color(),
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
        },
    }
}
