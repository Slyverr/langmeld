//! The command line: the standard commands, `run`, and the stages `test` can check.

use std::path::PathBuf;

use langmeld::bind::{Bindings, Member, MemberAccess, Project, Resolver};
use langmeld::cli::clap::{self, Command};
use langmeld::cli::{App, Failure, line, read, report};
use langmeld::{Diagnostic, FileId, Parse, SourceFile};

use crate::ir::{self, Program};
use crate::{check, load, vm};

/// What Mill knows without being told, and how it treats members.
#[derive(Clone, Copy, Debug, Default)]
pub struct Builtins;

impl Resolver for Builtins {
    fn predefined(&self) -> &[(&str, &str)] {
        &[
            ("type", "Int"),
            ("type", "Text"),
            ("type", "Bool"),
            ("value", "print"),
            ("value", "len"),
        ]
    }

    // Which field `a.b` means takes the type of `a`; the type checker reports a field
    // that does not exist, so nothing is said here.
    fn member(&self, _access: &MemberAccess<'_>) -> Member {
        Member::Unknown
    }
}

/// The type problems of one file, whose records and functions may be in the files it uses.
fn types(project: &Project<'_>, _names: &Bindings, file: FileId) -> Vec<Diagnostic> {
    check::file(project, file)
}

/// A checked and lowered program, or what is wrong with it and the sources to show it in.
fn compile(name: &str, text: &str) -> Result<Program, (Vec<SourceFile>, Vec<Diagnostic>)> {
    let Some((project, root)) = load::project(name, text) else {
        return Err((Vec::new(), Vec::new()));
    };
    let files = load::order(&project, root);
    let sources = load::sources(&project);
    let mut problems = load::parse_problems(&project, &files);
    if problems.is_empty() {
        let bindings = Builtins.resolve(&project);
        problems.extend(bindings.diagnostics().iter().cloned());
        for &id in &files {
            problems.extend(check::file(&project, id));
        }
    }
    if !problems.is_empty() {
        return Err((sources, problems));
    }
    ir::lower::program(&project, root).map_err(|problems| (sources, problems))
}

/// What `run` takes.
#[derive(clap::Args)]
struct Run {
    /// The program to run
    file: PathBuf,
}

fn run_command(arguments: &Run) -> Result<(), Failure> {
    let path = &arguments.file;
    let name = path.display().to_string().replace('\\', "/");
    let text = read(path)?;
    let program = compile(&name, &text).map_err(|(sources, problems)| {
        report(&sources, &problems);
        Failure::Found
    })?;
    vm::run(&program, &mut line).map_err(|problem| {
        let sources = load::project(&name, &text)
            .map_or_else(Vec::new, |(project, _)| load::sources(&project));
        report(&sources, std::slice::from_ref(&*problem));
        Failure::Found
    })
}

fn ir_stage(source: &SourceFile, _parsed: &Parse) -> Result<String, Vec<Diagnostic>> {
    compile(source.name(), source.text())
        .map(|program| program.listing())
        .map_err(|(_, problems)| problems)
}

fn output_stage(source: &SourceFile, _parsed: &Parse) -> Result<String, Vec<Diagnostic>> {
    let program = compile(source.name(), source.text()).map_err(|(_, problems)| problems)?;
    let mut shown = String::new();
    vm::run(&program, &mut |line| {
        shown.push_str(line);
        shown.push('\n');
    })
    .map_err(|problem| vec![*problem])?;
    Ok(shown)
}

/// The `mill` program.
pub fn app() -> App<'static> {
    let app = App::new(crate::syntax::loaded())
        .name("mill")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Mill, a statically typed example language built with Langmeld")
        .resolver(Builtins)
        .check_project_with(types)
        .standard()
        .stage("ir", ir_stage)
        .stage("output", output_stage)
        .command_with_args(
            Command::new("run").about("Run a program"),
            |arguments: Run| run_command(&arguments),
        );
    check::EXPLANATIONS
        .into_iter()
        .chain(vm::EXPLANATIONS)
        .fold(app, |app, (code, text)| app.explanation(code, text))
}
