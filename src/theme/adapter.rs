use super::Palette;
use gpui_kit::{App, Hsla, px, rgb};

pub fn hex(value: u32) -> Hsla {
    Hsla::from(rgb(value))
}

pub fn hexa(value: u32, alpha: f32) -> Hsla {
    let mut color = hex(value);
    color.a = alpha;
    color
}

pub fn apply_theme(palette: Palette, cx: &mut App) {
    {
        use gpui_kit::base::{Theme as BaseTheme, ThemeAppearance};
        let theme = BaseTheme::global_mut(cx);
        theme.appearance = if palette.dark {
            ThemeAppearance::Dark
        } else {
            ThemeAppearance::Light
        };
        let colors = &mut theme.tokens.colors;
        colors.background = hex(palette.background);
        colors.foreground = hex(palette.foreground);
        colors.surface = hex(palette.surface);
        colors.surface_foreground = hex(palette.foreground);
        colors.primary = hex(palette.accent);
        colors.primary_foreground = hex(palette.on_accent);
        colors.secondary = hex(palette.surface_raised);
        colors.secondary_foreground = hex(palette.foreground);
        colors.muted = hex(palette.surface_raised);
        colors.muted_foreground = hex(palette.secondary_foreground);
        colors.accent = hex(palette.selection);
        colors.accent_foreground = hex(palette.foreground);
        colors.destructive = hex(palette.danger);
        colors.destructive_foreground = hex(0xFFFFFF);
        colors.border = hex(palette.control_border);
        colors.input = hex(palette.surface_raised);
        colors.ring = hex(palette.focus_ring);
        colors.selection = hex(palette.selection);

        let radius = &mut theme.tokens.radius;
        radius.sm = px(6.0);
        radius.md = px(8.0);
        radius.lg = px(12.0);
        radius.xl = px(16.0);
    }
    {
        use gpui_kit::component::{Theme as ComponentTheme, ThemeMode};
        let tokens = gpui_kit::base::Theme::global(cx).tokens;
        let theme = ComponentTheme::global_mut(cx);
        theme.mode = if palette.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        theme.apply_semantic_tokens(&tokens);
        theme.font_size = px(14.0);
        theme.slider_bar = hex(palette.accent);
        theme.slider_thumb = hex(palette.accent);
        theme.title_bar = hex(palette.background);
        theme.title_bar_border = hex(palette.border_subtle);
    }
}
