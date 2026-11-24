use crate::ui::theme::Palette;
use crate::ui::theme::adapter::{hex, hexa};
use gpui_kit::assets::IconName;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub fn icon(name: IconName, color: u32, size_px: f32) -> Icon {
    Icon::new(name)
        .size(px(size_px))
        .text_color(hex(color))
}

pub fn primary_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: Option<IconName>,
    disabled: bool,
    p: Palette,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    div()
        .id(id)
        .overflow_hidden()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_2()
        .px_3()
        .rounded(px(8.0))
        .border_1()
        .font_weight(FontWeight::SEMIBOLD)
        .when(!disabled, |d| {
            d.cursor_pointer()
                .bg(hex(p.accent))
                .border_color(hex(p.accent))
                .text_color(hex(p.on_accent))
                .hover(move |s| s.bg(hex(p.accent_hover)).border_color(hex(p.accent_hover)))
                .active(move |s| s.bg(hex(p.accent_pressed)).border_color(hex(p.accent_pressed)))
        })
        .when(disabled, |d| {
            d.bg(hex(p.disabled_surface))
                .border_color(hex(p.border_subtle))
                .text_color(hex(p.disabled_foreground))
        })
        .when_some(icon_name, |d, ic| {
            let ic_color = if disabled { p.disabled_foreground } else { p.on_accent };
            d.child(icon(ic, ic_color, 16.0))
        })
        .child(label)
}

pub fn base_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: Option<IconName>,
    disabled: bool,
    p: Palette,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    div()
        .id(id)
        .overflow_hidden()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_2()
        .px_3()
        .py_1p5()
        .rounded(px(8.0))
        .border_1()
        .border_color(hex(p.control_border))
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .when(!disabled, |d| {
            d.cursor_pointer()
                .bg(hex(p.surface_raised))
                .text_color(hex(p.foreground))
                .hover(move |s| s.bg(hex(p.surface_hover)).border_color(hex(p.accent_foreground)))
                .active(move |s| s.bg(hex(p.surface_pressed)))
        })
        .when(disabled, |d| {
            d.bg(hex(p.disabled_surface))
                .text_color(hex(p.disabled_foreground))
        })
        .when_some(icon_name, |d, ic| {
            let ic_color = if disabled { p.disabled_foreground } else { p.foreground };
            d.child(icon(ic, ic_color, 14.0))
        })
        .child(label)
}

pub fn danger_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: Option<IconName>,
    disabled: bool,
    p: Palette,
) -> Stateful<Div> {
    let label: SharedString = label.into();
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_2()
        .px_3()
        .rounded(px(8.0))
        .border_1()
        .text_size(px(14.0))
        .font_weight(FontWeight::MEDIUM)
        .when(!disabled, |d| {
            d.cursor_pointer()
                .border_color(hex(p.danger))
                .text_color(hex(p.danger))
                .hover(move |s| s.bg(hex(p.danger_bg)))
        })
        .when(disabled, |d| {
            d.border_color(hex(p.border_subtle))
                .text_color(hex(p.disabled_foreground))
        })
        .when_some(icon_name, |d, ic| {
            let ic_color = if disabled { p.disabled_foreground } else { p.danger };
            d.child(icon(ic, ic_color, 15.0))
        })
        .child(label)
}

pub fn pill(label: impl Into<SharedString>, color: u32, p: Palette) -> Div {
    let label: SharedString = label.into();
    div()
        .px_2()
        .py_0p5()
        .rounded(px(4.0))
        .bg(hexa(color, if p.dark { 0.16 } else { 0.14 }))
        .border_1()
        .border_color(hexa(color, 0.35))
        .text_size(px(10.0))
        .font_weight(FontWeight::BOLD)
        .text_color(if p.dark { hex(color) } else { hex(p.foreground) })
        .child(label)
}

pub fn section_label(label: impl Into<SharedString>, p: Palette) -> Div {
    let label: SharedString = label.into();
    div()
        .text_size(px(11.0))
        .font_weight(FontWeight::BOLD)
        .text_color(hex(p.secondary_foreground))
        .child(label)
}
