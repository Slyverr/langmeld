//! The command line: the standard commands and `run`.

use std::path::PathBuf;

use langmeld::ast::AstNode;
use langmeld::cli::clap::{self, Command};
use langmeld::cli::{App, Failure, line, parse_file, report};
use langmeld::{FileId, Language};

use crate::checks;
use crate::interp;
use crate::syntax::{self, File};

/// What `run` takes. Add fields here for more arguments and options.
#[derive(clap::Args)]
struct Run {
    /// The program to run
    file: PathBuf,
}

fn run_command(language: &Language, arguments: &Run) -> Result<(), Failure> {
    let (source, parsed) = parse_file(language, &arguments.file, FileId::new(0))?;
    let files = std::slice::from_ref(&source);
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

/// A program with the commands added to it so far: none.
fn program(name: &str) -> App<'static> {
    let app = App::new(syntax::loaded())
        .name(name)
        .version(env!("CARGO_PKG_VERSION"))
        .about("{{Name}}, a language built with Langmeld")
        .check_with(checks::divisions_by_zero);
    interp::EXPLANATIONS
        .into_iter()
        .chain(checks::EXPLANATIONS)
        .fold(app, |app, (code, text)| app.explanation(code, text))
}

/// Adds `run`.
fn running(app: App<'static>) -> App<'static> {
    app.command_with_args(
        Command::new("run").about("Run a program"),
        |arguments: Run| run_command(syntax::language(), &arguments),
    )
}

/// The program with every command.
pub fn app() -> App<'static> {
    running(program("{{binary}}").standard())
}

/// A program that only runs programs.
pub fn runner() -> App<'static> {
    running(program("{{binary}}"))
}

/// A program with the commands for working on programs.
pub fn tools() -> App<'static> {
    program("{{binary}}c").standard()
}
