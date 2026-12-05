//! `langmeld parse`.

use std::path::Path;
use std::process::ExitCode;

use langmeld_meta::corpus::render_parse;
use langmeld_meta::{Source, load_language, render_styled};
use langmeld_syntax::{FileId, Severity, SourceFile, parse};

use langmeld_cli::error_line;

use crate::project::{self, shown};

pub(crate) fn run(grammar: &Path, file: &Path) -> ExitCode {
    let root = match project::find(grammar) {
        Ok(found) => found.root,
        Err(refused) => {
            error_line(refused.0.trim_end());
            return ExitCode::from(2);
        }
    };
    let loaded = match load_language(Source::path(&root).generic()) {
        Ok(loaded) => loaded,
        Err(error) => {
            anstream::eprint!("{}", render_styled(&error.files, &error.diagnostics));
            error_line(&format!(
                "error: {} has problems, so it cannot parse files",
                shown(&root)
            ));
            return ExitCode::FAILURE;
        }
    };
    let text = match std::fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) => {
            error_line(&format!("error: cannot read `{}`: {error}", shown(file)));
            return ExitCode::from(2);
        }
    };
    let source = match SourceFile::new(FileId::new(0), shown(file), text) {
        Ok(source) => source,
        Err(error) => {
            error_line(&format!("error: `{}`: {error}", shown(file)));
            return ExitCode::from(2);
        }
    };
    let parsed = parse(&loaded.language, &source);
    println!("{}", render_parse(&loaded.language, &parsed));
    if parsed
        .diagnostics
        .iter()
        .any(|found| found.severity == Severity::Error)
    {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
