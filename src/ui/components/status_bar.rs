use crate::features::speech::PlaybackState;
use crate::ui::theme::Palette;
use crate::ui::theme::adapter::hex;
use gpui_kit::*;

pub fn render_status_bar(
    status_text: &str,
    playback_state: PlaybackState,
    progress_percent: u8,
    p: Palette,
) -> Div {
    let led_color = match playback_state {
        PlaybackState::Speaking | PlaybackState::Exporting => p.accent,
        PlaybackState::Paused => p.skipped,
        PlaybackState::Error => p.danger,
        PlaybackState::Idle | PlaybackState::Stopping => p.disabled_foreground,
    };
    let ratio = (progress_percent.min(100) as f32) / 100.0;

    div()
        .h(px(40.0))
        .w_full()
        .px_5()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2p5()
                .flex_1()
                .min_w_0()
                .child(div().size(px(8.0)).rounded_full().bg(hex(led_color)))
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(hex(p.secondary_foreground))
                        .truncate()
                        .child(status_text.to_string()),
                ),
        )
        .child(
            div()
                .w(px(220.0))
                .h(px(5.0))
                .rounded(px(3.0))
                .bg(hex(p.surface_raised))
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(relative(ratio))
                        .rounded(px(3.0))
                        .bg(hex(p.accent)),
                ),
        )
}
