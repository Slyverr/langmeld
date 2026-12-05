//! The command line: the standard commands, `run`, and the stages `test` can check.

use std::path::PathBuf;

use langmeld::bind::{Member, MemberAccess, Resolver};
use langmeld::cli::clap::{Arg, ArgMatches, Command, value_parser};
use langmeld::cli::{App, Failure, line, read, report};
use langmeld::{Diagnostic, Parse, SourceFile};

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

/// The type problems of one file. `App::check_with` gives one file at a time, so the
/// files it uses are read again here.
fn types(source: &SourceFile, _parsed: &Parse) -> Vec<Diagnostic> {
    load::project(source.name(), source.text()).map_or_else(Vec::new, |(project, id)| {
        let mut problems = check::file(&project, id);
        // The ids of this project are not those of the program that asked, which shows a
        // problem in whichever of its files has the same number.
        for problem in &mut problems {
            problem.file = source.id();
        }
        problems
    })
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

fn run_command(matches: &ArgMatches) -> Result<(), Failure> {
    let path = matches
        .get_one::<PathBuf>("file")
        .ok_or_else(|| Failure::Unable("name a file to run".to_owned()))?;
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
    let file = Arg::new("file")
        .required(true)
        .value_parser(value_parser!(PathBuf));
    let app = App::new(crate::syntax::loaded())
        .name("mill")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Mill, a statically typed example language built with Langmeld")
        .resolver(Builtins)
        .check_with(types)
        .standard()
        .stage("ir", ir_stage)
        .stage("output", output_stage)
        .command(
            Command::new("run").about("Run a program").arg(file),
            run_command,
        );
    check::EXPLANATIONS
        .into_iter()
        .chain(vm::EXPLANATIONS)
        .fold(app, |app, (code, text)| app.explanation(code, text))
}
