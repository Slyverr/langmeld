//! Running the corpus files of a language.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use langmeld_meta::corpus::{self, CaseResult, Outcome, parse_cases, rewrite, run_with};
use langmeld_syntax::{FileId, Language, SourceFile, parse};

use crate::app::Stage;
use crate::{BAD, Failure, GOOD, NAME, error_line, line, paint, status};

/// A path as it is shown: with `/`, and without a leading `./`.
fn shown(path: &Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    text.strip_prefix("./").map_or(text.clone(), str::to_owned)
}

/// Every `.txt` file under `folder`, in order.
fn corpus_files(folder: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            corpus_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "txt") {
            found.push(path);
        }
    }
}

/// How the cases of one file came out, as text, and how many failed.
fn report(name: &str, results: &[CaseResult]) -> (String, usize) {
    let count = |wanted: Outcome| results.iter().filter(|r| r.outcome == wanted).count();
    let (passed, failed) = (count(Outcome::Passed), count(Outcome::Failed));
    let (expected, surprising) = (
        count(Outcome::ExpectedFailure),
        count(Outcome::UnexpectedPass),
    );
    let mut out = format!("{name}: {passed} passed");
    if failed + surprising > 0 {
        write!(out, ", {} failed", failed + surprising).expect("writes to a string");
    }
    if expected > 0 {
        write!(out, ", {expected} expected to fail").expect("writes to a string");
    }
    out.push('\n');
    for result in results {
        let case = &result.case;
        match result.outcome {
            Outcome::Failed => {
                writeln!(out, "  FAIL {} (line {})", case.name, case.line).expect("writes");
                for (label, text) in [("expected", &case.expected), ("actual", &result.actual)] {
                    writeln!(out, "    {label}:").expect("writes to a string");
                    for line in text.lines() {
                        writeln!(out, "      {line}").expect("writes to a string");
                    }
                }
            }
            Outcome::UnexpectedPass => {
                writeln!(
                    out,
                    "  FAIL {} (line {}) passes now: remove `[expected-failure]` from its name",
                    case.name, case.line
                )
                .expect("writes to a string");
            }
            _ => {}
        }
    }
    (out, failed + surprising)
}

/// A line of the report of a corpus file, with its outcome in colour.
fn coloured(line: &str) -> String {
    if let Some(rest) = line.strip_prefix("  FAIL ") {
        format!("  {} {rest}", paint(BAD, "FAIL"))
    } else if matches!(line, "    expected:" | "    actual:") {
        paint(NAME, line)
    } else if !line.starts_with(' ') && line.contains(" failed") {
        paint(BAD, line)
    } else if !line.starts_with(' ') {
        paint(GOOD, line)
    } else {
        line.to_owned()
    }
}

/// Runs the corpus files under `folder` and shows how each came out, with file names
/// relative to `base`. With `update`, the expectations of failing cases are rewritten to
/// what the language gives.
fn run_corpus_in(
    actual: &dyn Fn(&str) -> String,
    folder: &Path,
    base: &Path,
    update: bool,
) -> Result<(), Failure> {
    let mut files = Vec::new();
    corpus_files(folder, &mut files);
    if files.is_empty() {
        return Err(Failure::Unable(format!(
            "there are no corpus files in `{}`; add `.txt` files of cases there",
            shown(folder)
        )));
    }
    let (mut failures, mut cases) = (0, 0);
    for file in files {
        let name = file.strip_prefix(base).map_or_else(|_| shown(&file), shown);
        let text = std::fs::read_to_string(&file)
            .map_err(|error| Failure::Unable(format!("cannot read `{name}`: {error}")))?;
        let parsed = match parse_cases(&text) {
            Ok(parsed) => parsed,
            Err(error) => {
                error_line(&format!("error: `{name}`, {error}"));
                return Err(Failure::Found);
            }
        };
        let results = run_with(parsed, actual);
        cases += results.len();
        if update {
            let changed = results
                .iter()
                .filter(|r| r.outcome == Outcome::Failed)
                .count();
            if changed > 0 {
                std::fs::write(&file, rewrite(&results))
                    .map_err(|error| Failure::Unable(format!("cannot write `{name}`: {error}")))?;
                line(&format!("{name}: updated {changed} cases"));
            } else {
                line(&format!("{name}: nothing to update"));
            }
            continue;
        }
        let (text, failed) = report(&name, &results);
        for text in text.lines() {
            status(&coloured(text));
        }
        failures += failed;
    }
    if update {
        return Ok(());
    }
    if failures > 0 {
        status(&format!(
            "test result: {}. {failures} of {cases} cases failed",
            paint(BAD, "FAILED")
        ));
        Err(Failure::Found)
    } else {
        status(&format!(
            "test result: {}. {cases} cases",
            paint(GOOD, "ok")
        ));
        Ok(())
    }
}

/// Runs the corpus files under `folder` and shows how each came out. With `update`, the
/// expectations of failing cases are rewritten to what the language gives.
///
/// Fails when a case fails (exit code 1), and when there are no corpus files (exit
/// code 2).
pub fn run_corpus(language: &Language, folder: &Path, update: bool) -> Result<(), Failure> {
    let base = folder.parent().unwrap_or_else(|| Path::new(""));
    run_corpus_in(
        &|source| corpus::actual(language, source),
        folder,
        base,
        update,
    )
}

/// What a stage gives for one source, as corpus files write it: its text, or the
/// problems of the parser or of the stage.
fn staged(language: &Language, stage: &Stage<'_>, text: &str) -> String {
    let file = match SourceFile::new(FileId::new(0), "case", text) {
        Ok(file) => file,
        Err(error) => return format!("! the source cannot be read: {error}"),
    };
    let parsed = parse(language, &file);
    let result = if parsed.diagnostics.is_empty() {
        stage(&file, &parsed)
    } else {
        Err(parsed.diagnostics)
    };
    match result {
        Ok(text) => text.replace("\r\n", "\n").trim_end_matches('\n').to_owned(),
        Err(problems) => problems
            .iter()
            .map(|d| {
                let (start, end) = (u32::from(d.range.start()), u32::from(d.range.end()));
                format!("! {} {start}..{end} {}", d.code, d.message)
            })
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// Runs the corpus files of one stage of a language.
pub(crate) fn run_stage(
    language: &Language,
    stage: &Stage<'_>,
    folder: &Path,
    update: bool,
) -> Result<(), Failure> {
    let base = folder.parent().unwrap_or_else(|| Path::new(""));
    run_corpus_in(
        &|source| staged(language, stage, source),
        folder,
        base,
        update,
    )
}
