//! Diagnostics as text, with the line of the file they point at.

use std::fmt::Write;

use langmeld_syntax::{Diagnostic, Severity, SourceFile, TextRange};

/// Where a byte offset is: the one-based line and column, and the text of the line.
fn find(text: &str, offset: usize) -> (usize, usize, &str, usize) {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let start = text[..offset].rfind('\n').map_or(0, |at| at + 1);
    let end = text[offset..]
        .find('\n')
        .map_or(text.len(), |at| offset + at);
    let line = text[start..end].trim_end_matches('\r');
    let number = text[..start].matches('\n').count() + 1;
    let column = text[start..offset].chars().count();
    (number, column, line, offset - start)
}

/// `file:line:column` of a place in a file.
pub fn place(file: &SourceFile, offset: usize) -> String {
    let (line, column, _, _) = find(file.text(), offset);
    format!("{}:{line}:{}", file.name(), column + 1)
}

/// The escape sequences of each part of a diagnostic; all empty for plain text.
#[derive(Clone, Copy, Default)]
struct Style {
    error: &'static str,
    warning: &'static str,
    info: &'static str,
    bold: &'static str,
    frame: &'static str,
    reset: &'static str,
}

/// The colours `rustc` uses.
const COLOURED: Style = Style {
    error: "\x1b[1;31m",
    warning: "\x1b[1;33m",
    info: "\x1b[1;36m",
    bold: "\x1b[1m",
    frame: "\x1b[1;34m",
    reset: "\x1b[0m",
};

/// Writes the line a range starts on, with carets under the range. Gives the width of the
/// line number, which the notes that follow are indented by.
fn snippet(
    out: &mut String,
    file: &SourceFile,
    range: TextRange,
    style: Style,
    mark: &str,
) -> usize {
    let start = usize::try_from(u32::from(range.start())).unwrap_or(0);
    let end = usize::try_from(u32::from(range.end())).unwrap_or(start);
    let (number, column, line, byte) = find(file.text(), start);
    let width = number.to_string().len();
    let shown = line.replace('\t', " ");
    let reach = end
        .saturating_sub(start)
        .min(line.len().saturating_sub(byte));
    let carets = line
        .get(byte..byte + reach)
        .map_or(1, |covered| covered.chars().count())
        .max(1);
    let gutter = " ".repeat(width);
    let Style { frame, reset, .. } = style;
    writeln!(
        out,
        "{gutter}{frame}-->{reset} {}:{number}:{}\n{gutter} {frame}|{reset}\n\
         {frame}{number} |{reset} {shown}\n{gutter} {frame}|{reset} {}{mark}{}{reset}",
        file.name(),
        column + 1,
        " ".repeat(column),
        "^".repeat(carets)
    )
    .expect("writes to a string");
    width
}

/// Writes each diagnostic as a headline, the place and line it points at, the other places
/// it names, its notes and the fixes it offers, with a blank line between diagnostics. A
/// fix is left out when a note that starts "To fix this" says it already.
pub fn render(files: &[SourceFile], diagnostics: &[Diagnostic]) -> String {
    write(files, diagnostics, Style::default())
}

/// Like [`render`], coloured with ANSI escape sequences, for a terminal. Writing it through
/// a stream such as `anstream`'s removes them where colour is not wanted.
pub fn render_styled(files: &[SourceFile], diagnostics: &[Diagnostic]) -> String {
    write(files, diagnostics, COLOURED)
}

fn write(files: &[SourceFile], diagnostics: &[Diagnostic], style: Style) -> String {
    let mut out = String::new();
    for diagnostic in diagnostics {
        let (kind, mark) = match diagnostic.severity {
            Severity::Error => ("error", style.error),
            Severity::Warning => ("warning", style.warning),
            _ => ("info", style.info),
        };
        let Style {
            bold, frame, reset, ..
        } = style;
        writeln!(
            out,
            "{mark}{kind}[{}]{reset}{bold}: {}{reset}",
            diagnostic.code, diagnostic.message
        )
        .expect("writes to a string");
        let find_file = |id| files.iter().find(|file| file.id() == id);
        let mut width = 1;
        if let Some(file) = find_file(diagnostic.file) {
            width = snippet(&mut out, file, diagnostic.range, style, mark);
        }
        for label in &diagnostic.labels {
            if let Some(file) = find_file(label.file) {
                writeln!(out, "note: {}", label.message).expect("writes to a string");
                width = width.max(snippet(&mut out, file, label.range, style, style.frame));
            }
        }
        for note in &diagnostic.notes {
            let gutter = " ".repeat(width);
            writeln!(out, "{gutter} {frame}={reset} {bold}note{reset}: {note}")
                .expect("writes to a string");
        }
        // A note that starts "To fix this" already says what the fix does.
        let said = diagnostic
            .notes
            .iter()
            .any(|note| note.starts_with("To fix this"));
        for fix in diagnostic.fixes.iter().filter(|_| !said) {
            let (gutter, title) = (" ".repeat(width), &fix.title);
            writeln!(out, "{gutter} {frame}={reset} {bold}fix{reset}: {title}")
                .expect("writes to a string");
        }
        out.push('\n');
    }
    out
}
