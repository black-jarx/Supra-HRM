use gpui::{px, rgb, Pixels, Rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeMode {
    Light,
    #[default]
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Density {
    #[default]
    Comfortable,
    Compact,
}

/// Design tokens for Supra HRM native GPUI interface.
#[derive(Debug, Clone, Copy)]
pub struct ThemeTokens {
    pub bg_app: Rgba,
    pub bg_sidebar: Rgba,
    pub bg_surface: Rgba,
    pub bg_elevated: Rgba,
    pub bg_hover: Rgba,
    pub border: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub accent: Rgba,
    pub accent_soft: Rgba,
    pub success: Rgba,
    pub warning: Rgba,
    pub danger: Rgba,
    pub row_py: Pixels,
    pub card_pad: Pixels,
}

impl ThemeTokens {
    pub fn from_mode(mode: ThemeMode, density: Density) -> Self {
        let (row_py, card_pad) = match density {
            Density::Comfortable => (px(10.0), px(16.0)),
            Density::Compact => (px(6.0), px(12.0)),
        };

        match mode {
            ThemeMode::Dark => Self {
                bg_app: rgb(0x0B0F17),
                bg_sidebar: rgb(0x0F1521),
                bg_surface: rgb(0x131B2B),
                bg_elevated: rgb(0x1A2438),
                bg_hover: rgb(0x22304A),
                border: rgb(0x263248),
                text_primary: rgb(0xF1F5F9),
                text_secondary: rgb(0xCBD5E1),
                text_muted: rgb(0x7C8BA1),
                accent: rgb(0x3B82F6),
                accent_soft: rgb(0x1E3A5F),
                success: rgb(0x10B981),
                warning: rgb(0xF59E0B),
                danger: rgb(0xEF4444),
                row_py,
                card_pad,
            },
            ThemeMode::Light => Self {
                bg_app: rgb(0xF5F7FB),
                bg_sidebar: rgb(0xFFFFFF),
                bg_surface: rgb(0xFFFFFF),
                bg_elevated: rgb(0xF8FAFC),
                bg_hover: rgb(0xEFF4FC),
                border: rgb(0xE2E8F0),
                text_primary: rgb(0x0F172A),
                text_secondary: rgb(0x334155),
                text_muted: rgb(0x64748B),
                accent: rgb(0x2563EB),
                accent_soft: rgb(0xDBEAFE),
                success: rgb(0x059669),
                warning: rgb(0xD97706),
                danger: rgb(0xDC2626),
                row_py,
                card_pad,
            },
        }
    }
}
