use crate::models::SkippedRange;
use crate::theme::Palette;
use crate::theme::adapter::hex;
use gpui_kit::base::SelectableText;
use gpui_kit::*;

#[derive(Clone, Copy)]
enum InlineKind {
    Plain,
    Bold,
    Italic,
    Code,
    Strike,
    Link,
}

pub fn render_markdown_preview(
    markdown: &str,
    skipped: &[SkippedRange],
    p: Palette,
) -> Div {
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

    let mut container = div().w_full().flex().flex_col().gap_1();
    let mut offset = 0usize;

    for (line_idx, raw_line) in markdown.split('\n').enumerate() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let line_start = offset;
        offset += raw_line.len() + 1;

        if let Some(rest) = line.strip_prefix("# ") {
            container = container.child(
                div()
                    .text_size(px(24.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(hex(p.foreground))
                    .pb_1p5()
                    .mt_2()
                    .mb_1p5()
                    .border_b_1()
                    .border_color(hex(p.border_subtle))
                    .child(render_line_segments(
                        rest,
                        line_start + 2,
                        skipped,
                        line_idx,
                        p,
                    )),
            );
        } else if let Some(rest) = line.strip_prefix("## ") {
            container = container.child(
                div()
                    .text_size(px(20.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(hex(p.foreground))
                    .mt_2()
                    .mb_1()
                    .child(render_line_segments(
                        rest,
                        line_start + 3,
                        skipped,
                        line_idx,
                        p,
                    )),
            );
        } else if let Some(rest) = line.strip_prefix("### ") {
            container = container.child(
                div()
                    .text_size(px(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(hex(p.accent_foreground))
                    .mt_1p5()
                    .mb_1()
                    .child(render_line_segments(
                        rest,
                        line_start + 4,
                        skipped,
                        line_idx,
                        p,
                    )),
            );
        } else if let Some(rest) = line.strip_prefix("> ") {
            container = container.child(
                div()
                    .my_1()
                    .pl_3()
                    .py_1()
                    .border_l_3()
                    .border_color(hex(p.accent_foreground))
                    .bg(hex(p.surface))
                    .rounded_r(px(6.0))
                    .text_size(px(15.0))
                    .text_color(hex(p.secondary_foreground))
                    .child(render_line_segments(
                        rest,
                        line_start + 2,
                        skipped,
                        line_idx,
                        p,
                    )),
            );
        } else if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            container = container.child(
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap_2()
                    .pl_3()
                    .mb_1()
                    .text_size(px(15.0))
                    .text_color(hex(p.foreground))
                    .child(div().text_color(hex(p.accent_foreground)).child("•"))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(render_line_segments(
                                rest,
                                line_start + 2,
                                skipped,
                                line_idx,
                                p,
                            )),
                    ),
            );
        } else if let Some((prefix, rest)) = split_ordered_list(line) {
            let prefix_len = prefix.len();
            container = container.child(
                div()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap_2()
                    .pl_3()
                    .mb_1()
                    .text_size(px(15.0))
                    .text_color(hex(p.foreground))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(hex(p.accent_foreground))
                            .child(prefix.trim_end().to_string()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(render_line_segments(
                                rest,
                                line_start + prefix_len,
                                skipped,
                                line_idx,
                                p,
                            )),
                    ),
            );
        } else if line.trim().is_empty() {
            container = container.child(div().h(px(8.0)));
        } else {
            container = container.child(
                div()
                    .mb_1p5()
                    .text_size(px(15.0))
                    .text_color(hex(p.foreground))
                    .child(render_line_segments(line, line_start, skipped, line_idx, p)),
            );
        }
    }

    container
}

fn split_ordered_list(line: &str) -> Option<(&str, &str)> {
    let dot_idx = line.find(". ")?;
    if dot_idx == 0 || !line[..dot_idx].chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((&line[..dot_idx + 2], &line[dot_idx + 2..]))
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

    let mut row = div().flex().flex_row().flex_wrap().items_baseline().gap_0p5();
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
                    .child(SelectableText::new(
                        ("md-skip", line_idx * 1000 + seg_idx),
                        slice.to_string(),
                    )),
            );
            seg_idx += 1;
            current = e;
        }
    }

    if current < end_offset {
        let slice = &text[current - start_offset..];
        row = row.child(render_inline_markdown(slice, line_idx, seg_idx, p));
    }

    row
}

fn render_inline_markdown(text: &str, line_idx: usize, seg_idx: usize, p: Palette) -> Div {
    let tokens = tokenize_inline(text);
    if tokens.len() == 1 && matches!(tokens[0].0, InlineKind::Plain) {
        return div().child(SelectableText::new(
            ("md-plain", line_idx * 1000 + seg_idx),
            tokens[0].1.clone(),
        ));
    }

    let mut row = div().flex().flex_row().flex_wrap().items_baseline();
    for (tok_idx, (kind, content)) in tokens.into_iter().enumerate() {
        let el_id = ("md-tok", line_idx * 100_000 + seg_idx * 100 + tok_idx);
        let item = match kind {
            InlineKind::Plain => div().child(SelectableText::new(el_id, content)),
            InlineKind::Bold => div()
                .font_weight(FontWeight::BOLD)
                .child(SelectableText::new(el_id, content)),
            InlineKind::Italic => div()
                .italic()
                .child(SelectableText::new(el_id, content)),
            InlineKind::Code => div()
                .px_1p5()
                .mx_0p5()
                .rounded(px(4.0))
                .bg(hex(p.surface_raised))
                .border_1()
                .border_color(hex(p.border_subtle))
                .text_color(hex(p.accent_foreground))
                .font_family("Consolas")
                .child(SelectableText::new(el_id, content)),
            InlineKind::Strike => div()
                .line_through()
                .opacity(0.65)
                .child(SelectableText::new(el_id, content)),
            InlineKind::Link => div()
                .text_color(hex(p.accent_foreground))
                .underline()
                .child(SelectableText::new(el_id, content)),
        };
        row = row.child(item);
    }
    row
}

fn tokenize_inline(text: &str) -> Vec<(InlineKind, String)> {
    let mut out = Vec::new();
    let mut rest = text;

    while !rest.is_empty() {
        if let Some((before, inner, after)) = find_delim(rest, "`", "`") {
            push_plain(&mut out, before);
            out.push((InlineKind::Code, inner.to_string()));
            rest = after;
        } else if let Some((before, inner, after)) = find_delim(rest, "**", "**") {
            push_plain(&mut out, before);
            out.push((InlineKind::Bold, inner.to_string()));
            rest = after;
        } else if let Some((before, inner, after)) = find_delim(rest, "~~", "~~") {
            push_plain(&mut out, before);
            out.push((InlineKind::Strike, inner.to_string()));
            rest = after;
        } else if let Some((before, inner, after)) = find_link(rest) {
            push_plain(&mut out, before);
            out.push((InlineKind::Link, inner.to_string()));
            rest = after;
        } else if let Some((before, inner, after)) = find_delim(rest, "*", "*") {
            push_plain(&mut out, before);
            out.push((InlineKind::Italic, inner.to_string()));
            rest = after;
        } else {
            push_plain(&mut out, rest);
            break;
        }
    }

    if out.is_empty() {
        out.push((InlineKind::Plain, String::new()));
    }
    out
}

fn push_plain(out: &mut Vec<(InlineKind, String)>, text: &str) {
    if !text.is_empty() {
        out.push((InlineKind::Plain, text.to_string()));
    }
}

fn find_delim<'a>(text: &'a str, open: &str, close: &str) -> Option<(&'a str, &'a str, &'a str)> {
    let start = text.find(open)?;
    let after_open = &text[start + open.len()..];
    let end = after_open.find(close)?;
    if end == 0 {
        return None;
    }
    Some((
        &text[..start],
        &after_open[..end],
        &after_open[end + close.len()..],
    ))
}

fn find_link(text: &str) -> Option<(&str, &str, &str)> {
    let open = text.find('[')?;
    let after_open = &text[open + 1..];
    let mid = after_open.find("](")?;
    let label = &after_open[..mid];
    let after_mid = &after_open[mid + 2..];
    let close = after_mid.find(')')?;
    Some((&text[..open], label, &after_mid[close + 1..]))
}
