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
        colors.input = hex(palette.control_border);
        colors.ring = hex(palette.focus_ring);
        colors.selection = hex(palette.selection);

        let radius = &mut theme.tokens.radius;
        radius.sm = px(6.0);
        radius.md = px(8.0);
        radius.lg = px(12.0);
        radius.xl = px(16.0);

        let thumb = hexa(palette.secondary_foreground, if palette.dark { 0.34 } else { 0.28 });
        let thumb_hover = hexa(palette.accent_foreground, 0.72);
        let thumb_active = hex(palette.accent);
        theme.scrollbar = gpui_kit::base::ScrollbarTheme::new()
            .with_mode(gpui_kit::base::ScrollbarMode::Always)
            .with_styles(
                gpui_kit::base::ScrollbarStyles::default()
                    .track(|style| style.bg(gpui_kit::transparent_black()).width(px(10.0)))
                    .track_hover(|style| style.bg(gpui_kit::transparent_black()).width(px(10.0)))
                    .track_active(|style| style.bg(gpui_kit::transparent_black()).width(px(10.0)))
                    .thumb(|style| {
                        style
                            .bg(thumb)
                            .width(px(5.0))
                            .inset(px(2.5))
                            .radius(px(999.0))
                    })
                    .thumb_hover(|style| {
                        style
                            .bg(thumb_hover)
                            .width(px(6.0))
                            .inset(px(2.0))
                            .radius(px(999.0))
                    })
                    .thumb_active(|style| {
                        style
                            .bg(thumb_active)
                            .width(px(6.5))
                            .inset(px(1.75))
                            .radius(px(999.0))
                    }),
            );
    }
    {
        use gpui_kit::component::{Theme as ComponentTheme, ThemeMode, scroll::ScrollbarMode};
        let tokens = gpui_kit::base::Theme::global(cx).tokens;
        let theme = ComponentTheme::global_mut(cx);
        theme.mode = if palette.dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        theme.apply_semantic_tokens(&tokens);
        theme.font_size = px(14.0);
        let slider_thumb = hex(if palette.dark { 0xF8FAFC } else { 0xFFFFFF });
        theme.slider_bar = hex(palette.accent);
        theme.slider_thumb = slider_thumb;
        theme.tokens.slider_bar = hex(palette.accent).into();
        theme.tokens.slider_thumb = slider_thumb.into();
        theme.input = hex(palette.control_border);
        theme.border = hex(palette.control_border);
        theme.ring = hexa(palette.accent, 0.45);
        theme.title_bar = hex(palette.background);
        theme.title_bar_border = hex(palette.border_subtle);
        theme.secondary_hover = hex(palette.surface_hover);
        theme.secondary_active = hex(palette.surface_raised_hover);
        theme.danger_active = hexa(palette.danger, 0.85);
        theme.danger_foreground = hex(0xFFFFFF);

        let thumb = hexa(palette.secondary_foreground, if palette.dark { 0.38 } else { 0.30 });
        let thumb_hover = hexa(palette.accent_foreground, 0.72);
        theme.scrollbar = gpui_kit::transparent_black();
        theme.scrollbar_thumb = thumb;
        theme.scrollbar_thumb_hover = thumb_hover;
        theme.tokens.scrollbar_thumb = thumb.into();
        theme.tokens.scrollbar_thumb_hover = thumb_hover.into();
        theme.scrollbar_mode = ScrollbarMode::Always;
    }
}
