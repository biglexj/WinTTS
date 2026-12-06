use crate::ui::app::WinTtsApp;
use crate::ui::components::widgets::icon;
use crate::ui::theme::Palette;
use crate::ui::theme::adapter::{hex, hexa};
use gpui_kit::assets::IconName;
use gpui_kit::base::InteractiveElementExt as _;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::sync::Arc;

pub fn render_title_bar(
    app_icon: &Arc<gpui::Image>,
    settings_open: bool,
    about_open: bool,
    p: Palette,
    window: &Window,
    cx: &mut Context<WinTtsApp>,
) -> impl IntoElement {
    let is_windows = cfg!(target_os = "windows");
    let is_maximized = window.is_maximized();

    div()
        .id("wintts-titlebar")
        .h(px(46.0))
        .w_full()
        .flex_shrink_0()
        .bg(hex(p.background))
        .border_b_1()
        .border_color(hex(p.border_subtle))
        .flex()
        .flex_row()
        .items_center()
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            gpui_kit::base::GlobalState::suppress_text_selection(cx);
        })
        // Zona de arrastre aislada de los botones para que HTCAPTION no bloquee los clics.
        .child(
            div()
                .id("titlebar-drag-area")
                .flex_1()
                .min_w_0()
                .h_full()
                .pl_3p5()
                .pr_2()
                .flex()
                .flex_row()
                .items_center()
                .gap_2p5()
                .window_control_area(WindowControlArea::Drag)
                .on_double_click(|_, window, _| {
                    window.zoom_window();
                })
                .child(img(app_icon.clone()).size(px(20.0)))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(hex(p.foreground))
                        .child("WinTTS"),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(hex(p.secondary_foreground))
                        .truncate()
                        .child("· Local Speech & Neural Reader"),
                ),
        )
        .child(
            div()
                .h_full()
                .flex()
                .flex_row()
                .items_center()
                .child(
                    div()
                        .px_2()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(
                            div()
                                .id("titlebar-settings")
                                .w(px(34.0))
                                .h(px(28.0))
                                .rounded(px(7.0))
                                .border_1()
                                .border_color(if settings_open {
                                    hex(p.accent_foreground)
                                } else {
                                    hex(p.border_subtle)
                                })
                                .bg(if settings_open {
                                    hex(p.selection)
                                } else {
                                    hex(p.surface)
                                })
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| {
                                    s.bg(hex(if settings_open {
                                        p.selection
                                    } else {
                                        p.surface_hover
                                    }))
                                    .border_color(hex(if settings_open {
                                        p.accent_foreground
                                    } else {
                                        p.control_border
                                    }))
                                })
                                .active(move |s| s.bg(hexa(p.accent, 0.22)))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_settings(window, cx);
                                }))
                                .child(icon(
                                    IconName::Settings,
                                    if settings_open {
                                        p.accent_foreground
                                    } else {
                                        p.foreground
                                    },
                                    15.0,
                                )),
                        )
                        .child(
                            div()
                                .id("titlebar-about")
                                .w(px(34.0))
                                .h(px(28.0))
                                .rounded(px(7.0))
                                .border_1()
                                .border_color(if about_open {
                                    hex(p.accent_foreground)
                                } else {
                                    hex(p.border_subtle)
                                })
                                .bg(if about_open {
                                    hex(p.selection)
                                } else {
                                    hex(p.surface)
                                })
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .hover(move |s| {
                                    s.bg(hex(if about_open {
                                        p.selection
                                    } else {
                                        p.surface_hover
                                    }))
                                    .border_color(hex(if about_open {
                                        p.accent_foreground
                                    } else {
                                        p.control_border
                                    }))
                                })
                                .active(move |s| s.bg(hexa(p.accent, 0.22)))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_about(window, cx);
                                }))
                                .child(icon(
                                    IconName::Info,
                                    if about_open {
                                        p.accent_foreground
                                    } else {
                                        p.secondary_foreground
                                    },
                                    15.0,
                                )),
                        ),
                )
                .child(div().w(px(1.0)).h(px(16.0)).bg(hex(p.border_subtle)))
                .child(window_control_btn(
                    "titlebar-minimize",
                    IconName::WindowMinimize,
                    WindowControlArea::Min,
                    false,
                    is_windows,
                    p,
                    |_, window, _| window.minimize_window(),
                ))
                .child(window_control_btn(
                    "titlebar-maximize",
                    if is_maximized {
                        IconName::WindowRestore
                    } else {
                        IconName::WindowMaximize
                    },
                    WindowControlArea::Max,
                    false,
                    is_windows,
                    p,
                    |_, window, _| window.zoom_window(),
                ))
                .child(window_control_btn(
                    "titlebar-close",
                    IconName::WindowClose,
                    WindowControlArea::Close,
                    true,
                    is_windows,
                    p,
                    |_, window, _| window.remove_window(),
                )),
        )
}

fn window_control_btn(
    id: &'static str,
    icon_name: IconName,
    control_area: WindowControlArea,
    is_close: bool,
    is_windows: bool,
    p: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(44.0))
        .h_full()
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .text_color(hex(p.foreground))
        .hover(move |s| {
            if is_close {
                s.bg(hex(p.danger)).text_color(hex(0xFFFFFF))
            } else {
                s.bg(hex(p.surface_hover))
            }
        })
        .active(move |s| {
            if is_close {
                s.bg(hexa(p.danger, 0.85)).text_color(hex(0xFFFFFF))
            } else {
                s.bg(hex(p.surface_raised_hover))
            }
        })
        .when(is_windows, |this| this.window_control_area(control_area))
        .when(!is_windows, |this| this.on_click(on_click))
        .child(icon(icon_name, p.foreground, 14.0))
}
