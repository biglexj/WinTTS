use crate::models::{SystemVoice, VoiceProvider};
use crate::theme::Palette;
use crate::theme::adapter::{hex, hexa};
use crate::ui::app::WinTtsApp;
use crate::ui::widgets::icon;
use gpui_kit::assets::IconName;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub fn render_voice_trigger(
    id: impl Into<ElementId>,
    provider: VoiceProvider,
    voices: &[SystemVoice],
    selected_name: Option<&str>,
    is_active: bool,
    disabled: bool,
    placeholder: &str,
    is_open: bool,
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Stateful<Div> {
    let current = selected_name.and_then(|name| voices.iter().find(|v| v.name == name));
    let can_open = !disabled && !voices.is_empty();
    let lead_icon = match provider {
        VoiceProvider::Piper => IconName::Brain,
        VoiceProvider::System => IconName::Mic,
    };
    let lead_color = match provider {
        VoiceProvider::Piper => p.piper_accent,
        VoiceProvider::System => p.accent_foreground,
    };

    div()
        .id(id)
        .w_full()
        .h(px(38.0))
        .px_2p5()
        .rounded(px(8.0))
        .bg(hex(p.surface_raised))
        .border_1()
        .border_color(if is_open || is_active {
            hex(p.accent_foreground)
        } else {
            hex(p.control_border)
        })
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .when(can_open, |d| {
            d.cursor_pointer()
                .hover(move |s| s.bg(hex(p.surface_raised_hover)))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.toggle_voice_dropdown(provider, window, cx);
                }))
        })
        .when(!can_open, |d| d.opacity(0.55))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .flex_1()
                .min_w_0()
                .child(icon(lead_icon, lead_color, 15.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .truncate()
                        .text_color(if current.is_some() {
                            hex(p.foreground)
                        } else {
                            hex(p.secondary_foreground)
                        })
                        .child(
                            current
                                .map(|v| v.name.clone())
                                .unwrap_or_else(|| placeholder.to_string()),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_1p5()
                .flex_shrink_0()
                .when_some(current, |d, v| {
                    let short: String = v.culture.chars().take(5).collect();
                    d.child(
                        div()
                            .px_1p5()
                            .py_0p5()
                            .rounded(px(4.0))
                            .bg(hex(p.surface))
                            .text_size(px(10.0))
                            .text_color(hex(p.secondary_foreground))
                            .child(short),
                    )
                })
                .child(icon(
                    if is_open {
                        IconName::ChevronUp
                    } else {
                        IconName::ChevronDown
                    },
                    p.secondary_foreground,
                    14.0,
                )),
        )
}

pub fn render_voice_dropdown_overlay(
    provider: VoiceProvider,
    voices: &[SystemVoice],
    selected_name: Option<&str>,
    search_input: &Entity<InputState>,
    query: &str,
    p: Palette,
    cx: &mut Context<WinTtsApp>,
) -> Stateful<Div> {
    let q = query.trim().to_lowercase();
    let filtered: Vec<&SystemVoice> = voices
        .iter()
        .filter(|v| v.provider == provider)
        .filter(|v| {
            q.is_empty()
                || v.name.to_lowercase().contains(&q)
                || v.culture.to_lowercase().contains(&q)
                || v.gender.to_lowercase().contains(&q)
        })
        .collect();

    let top_offset = match provider {
        VoiceProvider::System => 270.0,
        VoiceProvider::Piper => 340.0,
    };

    div()
        .id("voice-dropdown-backdrop")
        .absolute()
        .inset_0()
        .on_click(cx.listener(|this, _, _, cx| {
            this.open_voice_dropdown = None;
            cx.notify();
        }))
        .child(
            div()
                .id("voice-dropdown-panel")
                .absolute()
                .top(px(top_offset))
                .left(px(40.0))
                .w(px(300.0))
                .max_h(px(340.0))
                .rounded(px(10.0))
                .bg(hex(p.surface_raised))
                .border_1()
                .border_color(hex(p.control_border))
                .p_2()
                .flex()
                .flex_col()
                .gap_2()
                .on_click(|_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .px_2()
                        .py_1()
                        .rounded(px(6.0))
                        .bg(hex(p.surface))
                        .border_1()
                        .border_color(hex(p.border_subtle))
                        .child(icon(IconName::Search, p.secondary_foreground, 14.0))
                        .child(
                            div().flex_1().min_w_0().child(
                                Input::new(search_input)
                                    .appearance(false)
                                    .cleanable(true),
                            ),
                        ),
                )
                .child({
                    let list_h = if filtered.is_empty() {
                        110.0
                    } else {
                        ((filtered.len() as f32) * 48.0).min(240.0)
                    };
                    div()
                        .id("voice-dropdown-scroll")
                        .flex()
                        .flex_col()
                        .gap_1()
                        .w_full()
                        .h(px(list_h))
                        .pr_2()
                        .overflow_y_scrollbar()
                        .when(filtered.is_empty(), |d| {
                            d.child(
                                div()
                                    .py_6()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_2()
                                    .child(icon(IconName::Globe, p.secondary_foreground, 22.0))
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .text_color(hex(p.secondary_foreground))
                                            .child("No se encontraron voces que coincidan."),
                                    ),
                            )
                        })
                        .children(filtered.into_iter().enumerate().map(|(idx, voice)| {
                            let is_selected = selected_name == Some(voice.name.as_str());
                            let voice_name = voice.name.clone();
                            let accent_row = if provider == VoiceProvider::Piper {
                                p.piper_accent
                            } else {
                                p.accent_foreground
                            };
                            div()
                                .id(("voice-opt", idx))
                                .w_full()
                                .px_2p5()
                                .py_2()
                                .rounded(px(6.0))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .when(is_selected, |d| {
                                    d.bg(hex(p.selection))
                                        .border_1()
                                        .border_color(hexa(accent_row, 0.35))
                                })
                                .when(!is_selected, |d| {
                                    d.hover(move |s| s.bg(hex(p.surface_raised_hover)))
                                })
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.select_voice(voice_name.clone(), cx);
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_0p5()
                                        .flex_1()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_size(px(13.0))
                                                .font_weight(if is_selected {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::NORMAL
                                                })
                                                .text_color(hex(p.foreground))
                                                .truncate()
                                                .child(voice.name.clone()),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap_1p5()
                                                .child(
                                                    div()
                                                        .text_size(px(10.5))
                                                        .text_color(hex(p.secondary_foreground))
                                                        .child(format!(
                                                            "{} · {}",
                                                            voice.culture, voice.gender
                                                        )),
                                                ),
                                        ),
                                )
                                .when(is_selected, |d| {
                                    d.child(icon(IconName::Check, accent_row, 14.0))
                                })
                        }))
                }),
        )
}
