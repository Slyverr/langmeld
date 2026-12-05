//! The `calc` program: the standard commands of a language, and `run` and `eval`.

use std::path::PathBuf;

use langmeld::ast::AstNode;
use langmeld::bind::Project;
use langmeld::cli::clap::{self, Command};
use langmeld::cli::{App, Failure, line, read, report};
use langmeld::project::DiskFiles;
use langmeld::{Diagnostic, FileId, Parse, SourceFile, parse};

use crate::checks::divisions_by_zero;
use crate::interp::{self, EXPLANATIONS};
use crate::syntax::{File, language, loaded};

/// Runs a parsed file, showing what it shows, or why it cannot.
fn run_source(source: &SourceFile) -> Result<(), Failure> {
    let parsed = parse(language(), source);
    let files = std::slice::from_ref(source);
    if !parsed.diagnostics.is_empty() {
        report(files, &parsed.diagnostics);
        return Err(Failure::Found);
    }
    let program = File::cast(parsed.syntax())
        .ok_or_else(|| Failure::Unable("the file could not be read".to_owned()))?;
    interp::run(&program, source.id(), &mut line).map_err(|problem| {
        report(files, std::slice::from_ref(&*problem));
        Failure::Found
    })
}

/// What a program shows, which `test --stage output` checks.
fn output_of(source: &SourceFile, parsed: &Parse) -> Result<String, Vec<Diagnostic>> {
    let Some(program) = File::cast(parsed.syntax()) else {
        return Ok(String::new());
    };
    let mut shown = String::new();
    let ended = interp::run(&program, source.id(), &mut |line| {
        shown.push_str(line);
        shown.push('\n');
    });
    match ended {
        Ok(()) => Ok(shown),
        Err(problem) => Err(vec![*problem]),
    }
}

/// What `run` takes.
#[derive(clap::Args)]
struct Run {
    /// The file to run
    file: PathBuf,
}

/// What `eval` takes.
#[derive(clap::Args)]
struct Eval {
    /// Such as "1 + 2 * 3"
    expression: String,
}

fn run_command(arguments: &Run) -> Result<(), Failure> {
    let path = &arguments.file;
    let name = path.display().to_string().replace('\\', "/");
    let mut project = Project::new(loaded());
    let id = project
        .set(&name, read(path)?)
        .ok_or_else(|| Failure::Unable(format!("{name}: the file is too large")))?;
    // The files it uses are read too, whatever they use in turn.
    project.open(&name, &DiskFiles);
    let sources: Vec<SourceFile> = project.files().map(|file| file.source().clone()).collect();
    let problems = project.file(id).map(|file| &file.parse().diagnostics);
    if let Some(problems) = problems.filter(|problems| !problems.is_empty()) {
        report(&sources, problems);
        return Err(Failure::Found);
    }
    interp::run_project(&project, id, &mut line).map_err(|problem| {
        report(&sources, std::slice::from_ref(&*problem));
        Failure::Found
    })
}

fn eval_command(arguments: &Eval) -> Result<(), Failure> {
    let text = &arguments.expression;
    // The last expression may leave its `;` out, and what it gives is shown.
    let text = text.trim().trim_end_matches(';');
    let source = SourceFile::new(FileId::new(0), "<expression>", format!("{text};\n"))
        .map_err(|problem| Failure::Unable(problem.to_string()))?;
    run_source(&source)
}

/// The program, with every command.
pub fn app() -> App<'static> {
    let program = App::new(loaded())
        .resolver(crate::Builtins)
        .name("calc")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Calc, a small calculator language built with Langmeld")
        .check_with(divisions_by_zero)
        .standard()
        .stage("output", output_of)
        .command_with_args(
            Command::new("run").about("Run a Calc file and show what it shows"),
            |arguments: Run| run_command(&arguments),
        )
        .command_with_args(
            Command::new("eval").about("Work out an expression, such as \"1 + 2 * 3\""),
            |arguments: Eval| eval_command(&arguments),
        );
    EXPLANATIONS
        .into_iter()
        .fold(program, |program, (code, text)| {
            program.explanation(code, text)
        })
}
