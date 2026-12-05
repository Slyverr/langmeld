//! `langmeld check`.

use std::path::Path;
use std::process::ExitCode;

use langmeld_meta::{Loaded, Source, load_language, render_styled};
use langmeld_syntax::Severity;

use langmeld_cli::{CARE, Failure, GOOD, error_line, paint, status};

use crate::exhaustive;
use crate::project::{self, shown};

/// What the grammar looks ahead for, as text.
fn explanation(loaded: &Loaded) -> String {
    let ahead = loaded.language.lookahead();
    if ahead.is_empty() {
        return "Lookahead: the next token settles every choice.\n".to_owned();
    }
    let mut out = format!(
        "Lookahead: the most tokens looked at to choose is {}. These choices need more than \
         one:\n",
        loaded.language.max_lookahead()
    );
    for place in &ahead {
        out.push_str(&format!(
            "  in `{}`, a choice that starts with `{}` looks {} tokens ahead\n",
            place.rule, place.starts, place.tokens
        ));
    }
    out
}

pub(crate) fn run(path: &Path, explain: bool, exhaustive: bool) -> ExitCode {
    let found = match project::find(path) {
        Ok(found) => found,
        Err(refused) => {
            error_line(refused.0.trim_end());
            return ExitCode::from(2);
        }
    };
    let root = shown(&found.root);
    match load_language(Source::path(&found.root).generic()) {
        Ok(loaded) => {
            let warnings: Vec<_> = (loaded.language.warnings().iter())
                .filter(|found| found.severity == Severity::Warning)
                .cloned()
                .collect();
            anstream::eprint!("{}", render_styled(&loaded.files, &warnings));
            let count = loaded.language.warnings().len();
            let warned = format!("{count} warning{}", if count == 1 { "" } else { "s" });
            status(&format!(
                "{root}: language {} is {} ({} nodes, {})",
                loaded.language.name(),
                paint(GOOD, "valid"),
                loaded.language.schema().nodes().count(),
                if count == 0 {
                    warned
                } else {
                    paint(CARE, &warned)
                }
            ));
            if explain {
                print!("{}", explanation(&loaded));
            }
            if exhaustive {
                return match exhaustive::run(&loaded.language, &found.dir) {
                    Ok(()) => ExitCode::SUCCESS,
                    Err(failure) => {
                        if let Failure::Unable(reason) = &failure {
                            error_line(&format!("error: {reason}"));
                        }
                        ExitCode::from(failure.code())
                    }
                };
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            anstream::eprint!("{}", render_styled(&error.files, &error.diagnostics));
            let count = error
                .diagnostics
                .iter()
                .filter(|found| found.severity == Severity::Error)
                .count();
            let noun = if count == 1 { "problem" } else { "problems" };
            error_line(&format!(
                "error: {root} has {count} {noun}, so the language cannot be used"
            ));
            ExitCode::FAILURE
        }
    }
}
