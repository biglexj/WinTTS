#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InlineKind {
    Plain,
    Bold,
    Italic,
    BoldItalic,
    Code,
    Strike,
    Link,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BlockLine<'a> {
    CodeFenceOpen { lang: &'a str },
    CodeFenceClose,
    CodeLine(&'a str),
    Rule,
    Heading { level: u8, text: &'a str, content_offset: usize },
    Quote { text: &'a str, content_offset: usize },
    Task { indent: usize, checked: bool, text: &'a str, content_offset: usize },
    Bullet { indent: usize, text: &'a str, content_offset: usize },
    Ordered { indent: usize, prefix: &'a str, text: &'a str, content_offset: usize },
    Blank,
    Paragraph { text: &'a str, content_offset: usize },
}

pub fn classify_line<'a>(line: &'a str, in_code: bool) -> BlockLine<'a> {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix("```").or_else(|| trimmed.strip_prefix("~~~")) {
        return if in_code {
            BlockLine::CodeFenceClose
        } else {
            BlockLine::CodeFenceOpen { lang: rest.trim() }
        };
    }
    if in_code {
        return BlockLine::CodeLine(line);
    }
    if trimmed.is_empty() {
        return BlockLine::Blank;
    }
    if is_horizontal_rule(trimmed) {
        return BlockLine::Rule;
    }
    if let Some((level, rest, offset)) = parse_heading(line) {
        return BlockLine::Heading {
            level,
            text: rest,
            content_offset: offset,
        };
    }
    if let Some(rest) = line.strip_prefix("> ") {
        return BlockLine::Quote {
            text: rest,
            content_offset: 2,
        };
    }
    if line == ">" {
        return BlockLine::Quote {
            text: "",
            content_offset: 1,
        };
    }

    let indent_bytes = line.len() - line.trim_start_matches([' ', '\t']).len();
    let indent = indent_bytes / 2;
    let body = &line[indent_bytes..];

    for prefix in ["- [x] ", "- [X] ", "* [x] ", "* [X] "] {
        if let Some(rest) = body.strip_prefix(prefix) {
            return BlockLine::Task {
                indent,
                checked: true,
                text: rest,
                content_offset: indent_bytes + prefix.len(),
            };
        }
    }
    for prefix in ["- [ ] ", "* [ ] "] {
        if let Some(rest) = body.strip_prefix(prefix) {
            return BlockLine::Task {
                indent,
                checked: false,
                text: rest,
                content_offset: indent_bytes + prefix.len(),
            };
        }
    }
    for marker in ["- ", "* ", "+ "] {
        if let Some(rest) = body.strip_prefix(marker) {
            return BlockLine::Bullet {
                indent,
                text: rest,
                content_offset: indent_bytes + marker.len(),
            };
        }
    }
    if let Some((prefix, rest)) = split_ordered_list(body) {
        return BlockLine::Ordered {
            indent,
            prefix,
            text: rest,
            content_offset: indent_bytes + prefix.len(),
        };
    }

    BlockLine::Paragraph {
        text: line,
        content_offset: 0,
    }
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    let chars: Vec<char> = trimmed.chars().filter(|c| !c.is_whitespace()).collect();
    chars.len() >= 3
        && matches!(chars[0], '-' | '*' | '_')
        && chars.iter().all(|&c| c == chars[0])
}

fn parse_heading(line: &str) -> Option<(u8, &str, usize)> {
    let hashes = line.bytes().take_while(|&b| b == b'#').count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let after = &line[hashes..];
    let rest = after.strip_prefix(' ')?;
    Some((hashes as u8, rest, hashes + 1))
}

fn split_ordered_list(line: &str) -> Option<(&str, &str)> {
    let dot_idx = line.find(". ")?;
    if dot_idx == 0 || !line[..dot_idx].chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some((&line[..dot_idx + 2], &line[dot_idx + 2..]))
}

pub fn tokenize_inline(text: &str) -> Vec<(InlineKind, String)> {
    let mut out = Vec::new();
    let mut rest = text;

    while !rest.is_empty() {
        let mut best: Option<(usize, InlineKind, &str, usize)> = None;

        if let Some((s, inner, total)) = find_delim_span(rest, "`", "`") {
            pick_best(&mut best, s, InlineKind::Code, inner, total);
        }
        if let Some((s, inner, total)) = find_delim_span(rest, "***", "***") {
            pick_best(&mut best, s, InlineKind::BoldItalic, inner, total);
        }
        if let Some((s, inner, total)) = find_delim_span(rest, "**", "**") {
            pick_best(&mut best, s, InlineKind::Bold, inner, total);
        }
        if let Some((s, inner, total)) = find_delim_span(rest, "__", "__") {
            pick_best(&mut best, s, InlineKind::Bold, inner, total);
        }
        if let Some((s, inner, total)) = find_delim_span(rest, "~~", "~~") {
            pick_best(&mut best, s, InlineKind::Strike, inner, total);
        }
        if let Some((s, inner, total)) = find_link_span(rest) {
            pick_best(&mut best, s, InlineKind::Link, inner, total);
        }
        if let Some((s, inner, total)) = find_single_delim_span(rest, '*') {
            pick_best(&mut best, s, InlineKind::Italic, inner, total);
        }
        if let Some((s, inner, total)) = find_single_delim_span(rest, '_') {
            pick_best(&mut best, s, InlineKind::Italic, inner, total);
        }

        if let Some((start, kind, inner, end_pos)) = best {
            push_plain(&mut out, &rest[..start]);
            out.push((kind, inner.to_string()));
            rest = &rest[end_pos..];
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

fn pick_best<'a>(
    best: &mut Option<(usize, InlineKind, &'a str, usize)>,
    start: usize,
    kind: InlineKind,
    inner: &'a str,
    end_pos: usize,
) {
    let replace = match best {
        None => true,
        Some((best_start, _, _, best_end)) => {
            start < *best_start || (start == *best_start && end_pos > *best_end)
        }
    };
    if replace {
        *best = Some((start, kind, inner, end_pos));
    }
}

fn push_plain(out: &mut Vec<(InlineKind, String)>, text: &str) {
    if !text.is_empty() {
        out.push((InlineKind::Plain, text.to_string()));
    }
}

fn find_delim_span<'a>(
    text: &'a str,
    open: &str,
    close: &str,
) -> Option<(usize, &'a str, usize)> {
    let start = text.find(open)?;
    let content_start = start + open.len();
    let after_open = &text[content_start..];
    let rel_end = after_open.find(close)?;
    if rel_end == 0 {
        return None;
    }
    Some((
        start,
        &after_open[..rel_end],
        content_start + rel_end + close.len(),
    ))
}

fn find_single_delim_span(text: &str, marker: char) -> Option<(usize, &str, usize)> {
    let mut search_from = 0usize;
    while let Some(rel) = text[search_from..].find(marker) {
        let start = search_from + rel;
        let next_char = text[start + 1..].chars().next();
        let prev_char = text[..start].chars().next_back();
        if next_char == Some(marker)
            || (marker == '_' && prev_char.is_some_and(|c| c.is_alphanumeric()))
        {
            search_from = start + 1;
            continue;
        }
        let content_start = start + 1;
        let mut end_search = content_start;
        while let Some(end_rel) = text[end_search..].find(marker) {
            let close = end_search + end_rel;
            let after_close = text[close + 1..].chars().next();
            if after_close == Some(marker)
                || (marker == '_' && after_close.is_some_and(|c| c.is_alphanumeric()))
            {
                end_search = close + 1;
                continue;
            }
            if close > content_start {
                return Some((start, &text[content_start..close], close + 1));
            }
            break;
        }
        search_from = start + 1;
    }
    None
}

fn find_link_span(text: &str) -> Option<(usize, &str, usize)> {
    let open = text.find('[')?;
    let after_open = &text[open + 1..];
    let mid = after_open.find("](")?;
    let label = &after_open[..mid];
    let after_mid = &after_open[mid + 2..];
    let close = after_mid.find(')')?;
    let end_pos = open + 1 + mid + 2 + close + 1;
    Some((open, label, end_pos))
}

pub fn split_wrap_words(text: &str) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    let mut saw_non_space = false;

    for ch in text.chars() {
        if ch.is_whitespace() {
            current.push(ch);
            if saw_non_space {
                chunks.push(std::mem::take(&mut current));
                saw_non_space = false;
            }
        } else {
            current.push(ch);
            saw_non_space = true;
        }
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_parses_bold_before_inline_code_on_same_line() {
        let line = "Puedes **arrastrar y soltar** cualquier archivo de texto `.md` o `.txt` aquí.";
        let tokens = tokenize_inline(line);
        assert_eq!(
            tokens,
            vec![
                (InlineKind::Plain, "Puedes ".to_string()),
                (InlineKind::Bold, "arrastrar y soltar".to_string()),
                (InlineKind::Plain, " cualquier archivo de texto ".to_string()),
                (InlineKind::Code, ".md".to_string()),
                (InlineKind::Plain, " o ".to_string()),
                (InlineKind::Code, ".txt".to_string()),
                (InlineKind::Plain, " aquí.".to_string()),
            ]
        );
    }

    #[test]
    fn inline_supports_italic_strike_link_and_snake_case() {
        let tokens = tokenize_inline("Hola *uno* y _dos_ con var_name ~~viejo~~ [sitio](https://a.b)");
        assert_eq!(
            tokens,
            vec![
                (InlineKind::Plain, "Hola ".to_string()),
                (InlineKind::Italic, "uno".to_string()),
                (InlineKind::Plain, " y ".to_string()),
                (InlineKind::Italic, "dos".to_string()),
                (InlineKind::Plain, " con var_name ".to_string()),
                (InlineKind::Strike, "viejo".to_string()),
                (InlineKind::Plain, " ".to_string()),
                (InlineKind::Link, "sitio".to_string()),
            ]
        );
    }

    #[test]
    fn block_classifier_handles_headings_tasks_code_and_rules() {
        assert_eq!(
            classify_line("- [x] Hecho", false),
            BlockLine::Task {
                indent: 0,
                checked: true,
                text: "Hecho",
                content_offset: 6,
            }
        );
        assert_eq!(classify_line("---", false), BlockLine::Rule);
        assert_eq!(
            classify_line("```rust", false),
            BlockLine::CodeFenceOpen { lang: "rust" }
        );
        assert_eq!(
            classify_line("let x = 1;", true),
            BlockLine::CodeLine("let x = 1;")
        );
    }
}
