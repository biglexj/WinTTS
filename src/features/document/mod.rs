pub mod markdown;
pub mod preprocessor;

use preprocessor::prepare_text;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileImportResult {
    pub filename: String,
    pub path: Option<String>,
    pub content: String,
    pub word_count: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DocumentStats {
    pub word_count: usize,
    pub char_count: usize,
    pub estimated_minutes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedRange {
    pub id: String,
    pub start: usize,
    pub end: usize,
    pub text: String,
}

pub const INITIAL_SAMPLE_MARKDOWN: &str = r#"# WinTTS — Local Speech

Bienvenido al lector de voz sintética local y multiplataforma.

Puedes **arrastrar y soltar** cualquier archivo de texto `.md` o `.txt` directamente sobre esta ventana.

### Características Principales
1. **Privacidad Total**: Tu texto no se envía a servidores externos.
2. **Soporte Markdown**: Renderizado enriquecido y código fuente limpio.
3. **Omisión de Selección**: Selecciona cualquier fragmento y márcalo para no leerlo ni exportarlo.
4. **Exportación WAV**: Guarda narraciones de audio directamente en tu disco.
"#;

pub fn rebase_skipped_ranges(
    ranges: &[SkippedRange],
    previous_text: &str,
    next_text: &str,
) -> Vec<SkippedRange> {
    if ranges.is_empty() || previous_text == next_text {
        return ranges.to_vec();
    }

    let common = previous_text
        .char_indices()
        .zip(next_text.char_indices())
        .take_while(|((_, a), (_, b))| a == b)
        .map(|((idx, ch), _)| idx + ch.len_utf8())
        .last()
        .unwrap_or(0);

    let delta = next_text.len() as isize - previous_text.len() as isize;

    ranges
        .iter()
        .filter_map(|range| {
            let start = range.start;
            let end = range.end;
            let (new_start, new_end) = if start >= common {
                let ns = (start as isize + delta).clamp(0, next_text.len() as isize) as usize;
                let ne = (end as isize + delta).clamp(ns as isize, next_text.len() as isize) as usize;
                (ns, ne)
            } else if end <= common {
                (start, end)
            } else {
                let ne = (end as isize + delta).clamp(start as isize, next_text.len() as isize) as usize;
                (start, ne)
            };
            if new_end > new_start && next_text.is_char_boundary(new_start) && next_text.is_char_boundary(new_end) {
                Some(SkippedRange {
                    id: range.id.clone(),
                    start: new_start,
                    end: new_end,
                    text: next_text[new_start..new_end].to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

pub fn mark_range_skipped(
    ranges: &mut Vec<SkippedRange>,
    source: &str,
    start: usize,
    end: usize,
) -> bool {
    let (start, end) = (start.min(end), start.max(end));
    if start >= end || end > source.len() || !source.is_char_boundary(start) || !source.is_char_boundary(end) {
        return false;
    }
    if source[start..end].trim().is_empty() {
        return false;
    }

    let mut non_overlapping = Vec::new();
    let mut merged_start = start;
    let mut merged_end = end;
    for r in ranges.drain(..) {
        if r.end < start || r.start > end {
            non_overlapping.push(r);
        } else {
            merged_start = merged_start.min(r.start);
            merged_end = merged_end.max(r.end);
        }
    }

    non_overlapping.push(SkippedRange {
        id: format!("{merged_start}-{merged_end}"),
        start: merged_start,
        end: merged_end,
        text: source[merged_start..merged_end].to_string(),
    });
    non_overlapping.sort_by_key(|r| r.start);
    *ranges = non_overlapping;
    true
}

pub fn include_range(
    ranges: &mut Vec<SkippedRange>,
    source: &str,
    start: usize,
    end: usize,
) -> bool {
    let (start, end) = (start.min(end), start.max(end));
    if start >= end || end > source.len() {
        return false;
    }
    let mut changed = false;
    let mut next = Vec::new();
    for r in ranges.drain(..) {
        if r.end <= start || r.start >= end {
            next.push(r);
        } else {
            changed = true;
            if r.start < start && source.is_char_boundary(r.start) && source.is_char_boundary(start) {
                next.push(SkippedRange {
                    id: format!("{}-{start}", r.start),
                    start: r.start,
                    end: start,
                    text: source[r.start..start].to_string(),
                });
            }
            if r.end > end && source.is_char_boundary(end) && source.is_char_boundary(r.end) {
                next.push(SkippedRange {
                    id: format!("{end}-{}", r.end),
                    start: end,
                    end: r.end,
                    text: source[end..r.end].to_string(),
                });
            }
        }
    }
    next.sort_by_key(|r| r.start);
    *ranges = next;
    changed
}

pub fn readable_text(source: &str, skipped: &[SkippedRange]) -> String {
    if skipped.is_empty() {
        return source.to_string();
    }
    let mut out = String::with_capacity(source.len());
    let mut last = 0;
    for r in skipped {
        if r.start > last && r.start <= source.len() {
            out.push_str(&source[last..r.start]);
        }
        last = last.max(r.end.min(source.len()));
    }
    if last < source.len() {
        out.push_str(&source[last..]);
    }
    out
}

pub fn readable_selection(source: &str, start: usize, end: usize, skipped: &[SkippedRange]) -> String {
    let (start, end) = (start.min(end), start.max(end));
    if start >= end || end > source.len() {
        return String::new();
    }
    let mut out = String::new();
    let mut curr = start;
    for r in skipped {
        if r.end <= start || r.start >= end {
            continue;
        }
        if r.start > curr {
            out.push_str(&source[curr..r.start]);
        }
        curr = curr.max(r.end);
    }
    if curr < end {
        out.push_str(&source[curr..end]);
    }
    out.trim().to_string()
}

pub fn compute_stats(text: &str) -> DocumentStats {
    let clean = prepare_text(text);
    let words = clean.split_whitespace().count();
    let chars = clean.chars().count();
    let estimated_minutes = if words == 0 {
        0
    } else {
        ((words as f64) / 160.0).ceil().max(1.0) as usize
    };
    DocumentStats {
        word_count: words,
        char_count: chars,
        estimated_minutes,
    }
}

pub fn read_text_file(file_path: &str) -> Result<FileImportResult, String> {
    let path = Path::new(file_path);
    if !path.exists() {
        return Err(format!("El archivo no existe: {file_path}"));
    }
    let bytes = fs::read(path).map_err(|e| format!("Error al leer '{file_path}': {e}"))?;
    let content = String::from_utf8_lossy(&bytes).to_string();
    let filename = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("documento")
        .to_string();
    let word_count = content.split_whitespace().count();
    Ok(FileImportResult {
        filename,
        path: Some(file_path.to_string()),
        content,
        word_count,
    })
}

pub fn save_text_file(file_path: &str, content: &str) -> Result<(), String> {
    if let Some(parent) = Path::new(file_path).parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("No se pudo crear la carpeta '{}': {e}", parent.display()))?;
        }
    }
    fs::write(file_path, content).map_err(|e| format!("Error al guardar '{file_path}': {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skip_and_include_ranges() {
        let source = "Hola mundo bonito de pruebas";
        let mut ranges = Vec::new();
        assert!(mark_range_skipped(&mut ranges, source, 5, 17));
        assert_eq!(readable_text(source, &ranges), "Hola  de pruebas");
        assert!(include_range(&mut ranges, source, 10, 17));
        assert_eq!(readable_text(source, &ranges), "Hola  bonito de pruebas");
    }
}
