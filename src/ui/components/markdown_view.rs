use crate::features::document::SkippedRange;
use crate::features::document::markdown::{
    BlockLine, InlineKind, classify_line, split_wrap_words, tokenize_inline,
};
use crate::ui::theme::Palette;
use crate::ui::theme::adapter::{hex, hexa};
use gpui_kit::base::SelectableText;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub fn render_markdown_preview(markdown: &str, skipped: &[SkippedRange], p: Palette) -> Div {
    if markdown.trim().is_empty() {
        return div()
            .w_full()
            .py_16()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(hex(p.secondary_foreground))
                    .child("No hay contenido. Escribe aquí o arrastra un archivo .md / .txt."),
            );
    }

    let mut container = div().w_full().min_w_0().flex().flex_col().gap_1();
    let mut offset = 0usize;
    let mut in_code = false;
    let mut code_lang = String::new();
    let mut code_lines: Vec<String> = Vec::new();

    for (line_idx, raw_line) in markdown.split('\n').enumerate() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let line_start = offset;
        offset += raw_line.len() + 1;

        match classify_line(line, in_code) {
            BlockLine::CodeFenceOpen { lang } => {
                in_code = true;
                code_lang = lang.to_string();
                code_lines.clear();
            }
            BlockLine::CodeFenceClose => {
                in_code = false;
                container = container.child(render_code_block(&code_lang, &code_lines, line_idx, p));
                code_lang.clear();
                code_lines.clear();
            }
            BlockLine::CodeLine(code) => code_lines.push(code.to_string()),
            BlockLine::Rule => {
                container = container.child(div().h(px(1.0)).w_full().my_2().bg(hex(p.border_subtle)));
            }
            BlockLine::Heading { level, text, content_offset } => {
                container = container.child(render_heading(level, text, line_start + content_offset, skipped, line_idx, p));
            }
            BlockLine::Quote { text, content_offset } => {
                container = container.child(
                    div()
                        .w_full()
                        .min_w_0()
                        .my_1()
                        .pl_3()
                        .py_1()
                        .border_l_3()
                        .border_color(hex(p.accent_foreground))
                        .bg(hex(p.surface))
                        .rounded_r(px(6.0))
                        .text_size(px(14.5))
                        .text_color(hex(p.secondary_foreground))
                        .child(render_line_segments(text, line_start + content_offset, skipped, line_idx, p)),
                );
            }
            BlockLine::Task { indent, checked, text, content_offset } => {
                let marker = div()
                    .text_color(hex(if checked { p.accent_foreground } else { p.secondary_foreground }))
                    .child(if checked { "☑" } else { "☐" });
                container = container.child(render_list_row(indent, marker, checked, text, line_start + content_offset, skipped, line_idx, p));
            }
            BlockLine::Bullet { indent, text, content_offset } => {
                let marker = div().text_color(hex(p.accent_foreground)).child("•");
                container = container.child(render_list_row(indent, marker, false, text, line_start + content_offset, skipped, line_idx, p));
            }
            BlockLine::Ordered { indent, prefix, text, content_offset } => {
                let marker = div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(hex(p.accent_foreground))
                    .child(prefix.trim_end().to_string());
                container = container.child(render_list_row(indent, marker, false, text, line_start + content_offset, skipped, line_idx, p));
            }
            BlockLine::Blank => container = container.child(div().h(px(8.0))),
            BlockLine::Paragraph { text, content_offset } => {
                container = container.child(
                    div()
                        .w_full()
                        .min_w_0()
                        .mb_1p5()
                        .text_size(px(15.0))
                        .text_color(hex(p.foreground))
                        .child(render_line_segments(text, line_start + content_offset, skipped, line_idx, p)),
                );
            }
        }
    }

    if in_code && !code_lines.is_empty() {
        container = container.child(render_code_block(&code_lang, &code_lines, 999_999, p));
    }

    container
}

fn render_list_row(
    indent: usize,
    marker: Div,
    struck: bool,
    text: &str,
    start_offset: usize,
    skipped: &[SkippedRange],
    line_idx: usize,
    p: Palette,
) -> Div {
    let pad_left = px(12.0 + (indent.min(4) as f32) * 16.0);
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_row()
        .items_start()
        .gap_2()
        .pl(pad_left)
        .mb_1()
        .text_size(px(15.0))
        .text_color(hex(p.foreground))
        .child(marker)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .when(struck, |d| d.line_through().opacity(0.72))
                .child(render_line_segments(text, start_offset, skipped, line_idx, p)),
        )
}

fn render_heading(
    level: u8,
    text: &str,
    start_offset: usize,
    skipped: &[SkippedRange],
    line_idx: usize,
    p: Palette,
) -> Div {
    let size = match level {
        1 => 24.0,
        2 => 20.0,
        3 => 16.5,
        4 => 15.0,
        _ => 14.0,
    };
    let color = if level == 3 { p.accent_foreground } else { p.foreground };
    let mut heading = div()
        .w_full()
        .min_w_0()
        .text_size(px(size))
        .font_weight(if level == 1 { FontWeight::BOLD } else { FontWeight::SEMIBOLD })
        .text_color(hex(color))
        .mt_2()
        .mb_1();
    if level <= 2 {
        heading = heading.pb_1().border_b_1().border_color(hex(p.border_subtle));
    }
    heading.child(render_line_segments(text, start_offset, skipped, line_idx, p))
}

fn render_code_block(lang: &str, lines: &[String], line_idx: usize, p: Palette) -> Div {
    let mut card = div()
        .w_full()
        .min_w_0()
        .my_1p5()
        .p_3()
        .rounded(px(8.0))
        .bg(hex(p.surface_raised))
        .border_1()
        .border_color(hex(p.border_subtle))
        .flex()
        .flex_col()
        .gap_1p5();
    if !lang.is_empty() {
        card = card.child(
            div()
                .text_size(px(10.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(hex(p.accent_foreground))
                .child(lang.to_string()),
        );
    }
    card.child(
        div()
            .w_full()
            .min_w_0()
            .font_family("Consolas")
            .text_size(px(13.0))
            .text_color(hex(p.foreground))
            .child(SelectableText::new(("md-codeblock", line_idx), lines.join("\n"))),
    )
}

fn render_line_segments(
    text: &str,
    start_offset: usize,
    skipped: &[SkippedRange],
    line_idx: usize,
    p: Palette,
) -> Div {
    let end_offset = start_offset + text.len();
    let mut relevant: Vec<&SkippedRange> = skipped
        .iter()
        .filter(|r| r.end > start_offset && r.start < end_offset)
        .collect();
    relevant.sort_by_key(|r| r.start);

    if relevant.is_empty() {
        return render_inline_markdown(text, line_idx, 0, p);
    }

    let mut row = div().w_full().min_w_0().flex().flex_row().flex_wrap().items_baseline().gap_0p5();
    let mut current = start_offset;
    let mut seg_idx = 0usize;

    for skip in relevant {
        let s = skip.start.max(current);
        let e = skip.end.min(end_offset);
        if s > current {
            let slice = &text[current - start_offset..s - start_offset];
            row = row.child(render_inline_markdown(slice, line_idx, seg_idx, p));
            seg_idx += 1;
        }
        if e > s {
            let slice = &text[s - start_offset..e - start_offset];
            row = row.child(
                div()
                    .px_1()
                    .rounded(px(4.0))
                    .bg(hex(p.skipped_bg))
                    .border_b_2()
                    .border_color(hex(p.skipped))
                    .text_color(hex(p.skipped))
                    .line_through()
                    .child(SelectableText::new(("md-skip", line_idx * 1000 + seg_idx), slice.to_string())),
            );
            seg_idx += 1;
            current = e;
        }
    }

    if current < end_offset {
        row = row.child(render_inline_markdown(&text[current - start_offset..], line_idx, seg_idx, p));
    }

    row
}

fn render_inline_markdown(text: &str, line_idx: usize, seg_idx: usize, p: Palette) -> Div {
    let tokens = tokenize_inline(text);
    if tokens.len() == 1 && matches!(tokens[0].0, InlineKind::Plain) {
        return div()
            .w_full()
            .min_w_0()
            .child(SelectableText::new(("md-plain", line_idx * 1000 + seg_idx), tokens[0].1.clone()));
    }

    let mut row = div().w_full().min_w_0().flex().flex_row().flex_wrap().items_baseline();
    let mut word_counter = 0usize;
    for (kind, content) in tokens {
        if matches!(kind, InlineKind::Code) {
            let el_id = ("md-tok", line_idx * 1_000_000 + seg_idx * 10_000 + word_counter);
            word_counter += 1;
            row = row.child(
                div()
                    .px_1p5()
                    .mx_0p5()
                    .rounded(px(4.0))
                    .bg(hexa(p.accent, 0.10))
                    .border_1()
                    .border_color(hexa(p.accent_foreground, 0.25))
                    .text_color(hex(p.accent_foreground))
                    .font_family("Consolas")
                    .child(SelectableText::new(el_id, content)),
            );
            continue;
        }
        for chunk in split_wrap_words(&content) {
            let el_id = ("md-tok", line_idx * 1_000_000 + seg_idx * 10_000 + word_counter);
            word_counter += 1;
            let item = match kind {
                InlineKind::Plain => div().child(SelectableText::new(el_id, chunk)),
                InlineKind::Bold => div().font_weight(FontWeight::BOLD).child(SelectableText::new(el_id, chunk)),
                InlineKind::Italic => div().italic().child(SelectableText::new(el_id, chunk)),
                InlineKind::BoldItalic => div().font_weight(FontWeight::BOLD).italic().child(SelectableText::new(el_id, chunk)),
                InlineKind::Strike => div().line_through().opacity(0.65).child(SelectableText::new(el_id, chunk)),
                InlineKind::Link => div().text_color(hex(p.accent_foreground)).underline().child(SelectableText::new(el_id, chunk)),
                InlineKind::Code => div(),
            };
            row = row.child(item);
        }
    }
    row
}
