//! Writing to the terminal. A closed pipe ends output quietly.

use std::io::Write;

use langmeld_syntax::{Diagnostic, SourceFile};

/// Writes a line to the output.
pub fn line(text: &str) {
    let _ = writeln!(std::io::stdout().lock(), "{text}");
}

/// Writes a line to the error output. Colours in it are removed where they are not wanted.
pub fn error_line(text: &str) {
    let _ = writeln!(anstream::stderr().lock(), "{text}");
}

/// Shows diagnostics with the source they are about, in colour on a terminal unless
/// `NO_COLOR` is set. `files` holds the files by the
/// number of their [`FileId`](langmeld_syntax::FileId).
pub fn report(files: &[SourceFile], diagnostics: &[Diagnostic]) {
    let _ = write!(
        anstream::stderr().lock(),
        "{}",
        langmeld_meta::render_styled(files, diagnostics)
    );
}
