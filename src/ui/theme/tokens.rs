//! Roles de color estandarizados para WinTTS.
//!
//! **Aurora** consume la copia empaquetada de `biglex-app-base.json` (`1.0.0`).
//! **Clásico** conserva la paleta original de WinTTS (`#0F172A` / `#2DD4BF`).

use serde::{Deserialize, Serialize};

const VENDORED_TOKENS: &str = include_str!("../../../assets/tokens/biglex-app-base.json");

pub fn palette_version() -> &'static str {
    const KEY: &str = "\"version\": \"";
    let Some(start) = VENDORED_TOKENS.find(KEY) else {
        return "desconocida";
    };
    let start = start + KEY.len();
    let Some(end) = VENDORED_TOKENS[start..].find('"') else {
        return "desconocida";
    };
    &VENDORED_TOKENS[start..start + end]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeName {
    Aurora,
    Classic,
}

impl ThemeName {
    pub fn label(self) -> &'static str {
        match self {
            ThemeName::Aurora => "Aurora",
            ThemeName::Classic => "Clásico",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ThemeName::Aurora => "Tema compartido del ecosistema con fondos matizados y acento Ely turquesa.",
            ThemeName::Classic => "La paleta original de WinTTS con fondos pizarra oscuros y acento turquesa.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::System => "Sistema",
            ThemeMode::Light => "Claro",
            ThemeMode::Dark => "Oscuro",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub theme: ThemeName,
    pub mode: ThemeMode,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: ThemeName::Aurora,
            mode: ThemeMode::System,
        }
    }
}

impl Appearance {
    pub fn resolved_dark(&self, system_dark: bool) -> bool {
        match self.mode {
            ThemeMode::System => system_dark,
            ThemeMode::Light => false,
            ThemeMode::Dark => true,
        }
    }

    pub fn palette(&self, system_dark: bool) -> Palette {
        palette(self.theme, self.resolved_dark(system_dark))
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    pub background: u32,
    pub surface: u32,
    pub surface_raised: u32,
    pub foreground: u32,
    pub secondary_foreground: u32,
    pub border_subtle: u32,
    pub control_border: u32,
    pub accent: u32,
    pub on_accent: u32,
    pub accent_foreground: u32,
    pub accent_hover: u32,
    pub accent_pressed: u32,
    pub surface_hover: u32,
    pub surface_raised_hover: u32,
    pub surface_pressed: u32,
    pub selection: u32,
    pub focus_ring: u32,
    pub disabled_surface: u32,
    pub disabled_foreground: u32,
    pub danger: u32,
    pub danger_bg: u32,
    pub skipped: u32,
    pub skipped_bg: u32,
    pub piper_accent: u32,
    pub scrim: u32,
}

pub const fn aurora(dark: bool) -> Palette {
    if dark {
        Palette {
            dark: true,
            background: 0x020908,
            surface: 0x071512,
            surface_raised: 0x0B1D18,
            foreground: 0xFFFFFF,
            secondary_foreground: 0xFFFFFF,
            border_subtle: 0x28453E,
            control_border: 0x5A8377,
            accent: 0x00C9B9,
            on_accent: 0x000000,
            accent_foreground: 0x00C9B9,
            accent_hover: 0x40DFD1,
            accent_pressed: 0x00AB9D,
            surface_hover: 0x10211C,
            surface_raised_hover: 0x142923,
            surface_pressed: 0x091713,
            selection: 0x12352D,
            focus_ring: 0x00C9B9,
            disabled_surface: 0x142723,
            disabled_foreground: 0x93AAA3,
            danger: 0xFB7185,
            danger_bg: 0x35141D,
            skipped: 0xFBBF24,
            skipped_bg: 0x332709,
            piper_accent: 0xF472B6,
            scrim: 0x0000008F,
        }
    } else {
        Palette {
            dark: false,
            background: 0xFAFFFD,
            surface: 0xF6FBF9,
            surface_raised: 0xEAF6F1,
            foreground: 0x000000,
            secondary_foreground: 0x000000,
            border_subtle: 0xC3DAD3,
            control_border: 0x69877E,
            accent: 0x00C9B9,
            on_accent: 0x000000,
            accent_foreground: 0x00695F,
            accent_hover: 0x40DFD1,
            accent_pressed: 0x00AB9D,
            surface_hover: 0xFBFEFC,
            surface_raised_hover: 0xF2FAF6,
            surface_pressed: 0xDEEEE7,
            selection: 0xD4EFE8,
            focus_ring: 0x00695F,
            disabled_surface: 0xE2EBE7,
            disabled_foreground: 0x51665E,
            danger: 0xDC2626,
            danger_bg: 0xFEE2E2,
            skipped: 0xB45309,
            skipped_bg: 0xFEF3C7,
            piper_accent: 0xDB2777,
            scrim: 0x00000052,
        }
    }
}

/// Paleta clásica de WinTTS (`src/styles/colors.css`).
/// Si el modo resuelto es claro (el clásico original solo definía oscuro),
/// se usa Aurora claro conservando la selección del clásico según `theme-management.md`.
pub const fn classic(dark: bool) -> Palette {
    if !dark {
        return aurora(false);
    }
    Palette {
        dark: true,
        background: 0x0F172A,
        surface: 0x1E293B,
        surface_raised: 0x273449,
        foreground: 0xF8FAFC,
        secondary_foreground: 0xA8B4C7,
        border_subtle: 0x3A4A63,
        control_border: 0x3A4A63,
        accent: 0x2DD4BF,
        on_accent: 0x0F172A,
        accent_foreground: 0x2DD4BF,
        accent_hover: 0x5EEAD4,
        accent_pressed: 0x14B8A6,
        surface_hover: 0x475569,
        surface_raised_hover: 0x334155,
        surface_pressed: 0x1E293B,
        selection: 0x164E63,
        focus_ring: 0x2DD4BF,
        disabled_surface: 0x1E293B,
        disabled_foreground: 0x64748B,
        danger: 0xFB7185,
        danger_bg: 0x3B1824,
        skipped: 0xFBBF24,
        skipped_bg: 0x3A2E12,
        piper_accent: 0xF472B6,
        scrim: 0x000000B2,
    }
}

pub const fn palette(theme: ThemeName, dark: bool) -> Palette {
    match theme {
        ThemeName::Aurora => aurora(dark),
        ThemeName::Classic => classic(dark),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(value: u32) -> String {
        format!("#{:06X}", value)
    }

    fn assert_token(tokens: &str, key: &str, value: u32) {
        let expected = format!("\"{key}\": \"{}\"", hex(value));
        assert!(tokens.contains(&expected), "Falta token {expected}");
    }

    #[test]
    fn aurora_matches_vendored_tokens() {
        for dark in [false, true] {
            let p = aurora(dark);
            let mode = if dark { "dark" } else { "light" };
            let tokens = VENDORED_TOKENS
                .split_once(&format!("\"{mode}\""))
                .expect("El modo debe existir")
                .1;
            assert_token(tokens, "background", p.background);
            assert_token(tokens, "surface", p.surface);
            assert_token(tokens, "surfaceRaised", p.surface_raised);
            assert_token(tokens, "foreground", p.foreground);
            assert_token(tokens, "borderSubtle", p.border_subtle);
            assert_token(tokens, "accent", p.accent);
            assert_token(tokens, "onAccent", p.on_accent);
            assert_token(tokens, "accentForeground", p.accent_foreground);
            assert_token(tokens, "accentHover", p.accent_hover);
            assert_token(tokens, "accentPressed", p.accent_pressed);
            assert_token(tokens, "surfaceHover", p.surface_hover);
            assert_token(tokens, "surfaceRaisedHover", p.surface_raised_hover);
            assert_token(tokens, "surfacePressed", p.surface_pressed);
            assert_token(tokens, "selection", p.selection);
            assert_token(tokens, "controlBorder", p.control_border);
            assert_token(tokens, "focusRing", p.focus_ring);
            assert_token(tokens, "disabledSurface", p.disabled_surface);
            assert_token(tokens, "disabledForeground", p.disabled_foreground);
        }
    }

    #[test]
    fn aurora_text_is_not_dimmed() {
        assert_eq!(aurora(false).secondary_foreground, aurora(false).foreground);
        assert_eq!(aurora(true).secondary_foreground, aurora(true).foreground);
    }

    #[test]
    fn classic_preserves_wintts_colors_and_new_installs_start_aurora() {
        assert_eq!(Appearance::default().theme, ThemeName::Aurora);
        assert_eq!(Appearance::default().mode, ThemeMode::System);
        assert_eq!(classic(true).background, 0x0F172A);
        assert_eq!(classic(true).accent, 0x2DD4BF);
        assert_eq!(palette_version(), "1.0.0");
    }
}
