//! Writing to the terminal. A closed pipe ends output quietly.

use std::io::Write;

use clap::builder::Styles;
use clap::builder::styling::{AnsiColor, Style};
use langmeld_syntax::{Diagnostic, SourceFile};

/// The colours of help and of mistakes in how a program was called.
pub const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Green.on_default().bold())
    .usage(AnsiColor::Green.on_default().bold())
    .literal(AnsiColor::Cyan.on_default().bold())
    .placeholder(AnsiColor::Cyan.on_default())
    .error(AnsiColor::Red.on_default().bold())
    .valid(AnsiColor::Cyan.on_default().bold())
    .invalid(AnsiColor::Yellow.on_default().bold());

/// Writes a line to the output.
pub fn line(text: &str) {
    let _ = writeln!(std::io::stdout().lock(), "{text}");
}

/// Writes a line to the error output. Colours in it are removed where they are not wanted.
pub fn error_line(text: &str) {
    let mut out = anstream::stderr().lock();
    let _ = match text.strip_prefix("error:") {
        Some(rest) => writeln!(out, "{}{rest}", paint(BAD, "error:")),
        None => writeln!(out, "{text}"),
    };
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

/// What went well.
pub const GOOD: Style = AnsiColor::Green.on_default().bold();
/// What went wrong.
pub const BAD: Style = AnsiColor::Red.on_default().bold();
/// What to look at.
pub const CARE: Style = AnsiColor::Yellow.on_default().bold();
/// What a message is about.
pub const NAME: Style = AnsiColor::Cyan.on_default().bold();

/// `text` in `style`, to be written with [`status`] or [`error_line`].
pub fn paint(style: Style, text: &str) -> String {
    format!("{style}{text}{style:#}")
}

/// Writes a line of the framework's own to the output, without its colours where they
/// are not wanted. [`line`] leaves what it is given as it is.
pub fn status(text: &str) {
    let _ = writeln!(anstream::stdout().lock(), "{text}");
}
