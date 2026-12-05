//! Runs Calc programs by walking their trees.
//!
//! A program is a list of `let` declarations, function declarations and expressions.
//! Whole numbers, numbers with a fraction, text and booleans are its values, and
//! functions can be called before they are declared. At the top of a file, each
//! expression that has a value shows it; `print` shows what it is given.
//!
//! Every mistake a program can make is a [`Diagnostic`] with a code that
//! [`EXPLANATIONS`] explains, and a program that runs too long or calls too deeply is
//! stopped by a [`Budget`] and reported the same way.
//!
//! - `statements`: declarations, `use` and blocks.
//! - `expressions`: literals, names and `if`.
//! - `operators`: arithmetic and comparison.
//! - `calls`: functions, declared and built in.
//! - `explanations`: what each code means.

mod calls;
mod explanations;
mod expressions;
mod operators;
mod statements;

use std::fmt;

use langmeld::ast::AstNode;
use langmeld::bind::Project;
use langmeld::kit::interp::{Budget, Env, Exhausted, Value};
use langmeld::{Diagnostic, FileId, TextRange};

use crate::syntax::{File, FnDecl};

pub use explanations::EXPLANATIONS;

/// How many steps a program may take before it is stopped.
pub const MOST_STEPS: u64 = 5_000_000;

/// How deep a program's calls may go before it is stopped.
pub const MOST_DEPTH: u32 = 128;

/// A function the program declared.
#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    name: String,
    decl: FnDecl,
    /// The file that declares it, which problems in its body are in.
    file: FileId,
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<function {}>", self.name)
    }
}

/// What Calc expressions give.
pub type Val = Value<Function>;

/// A problem found while running; there is at most one.
type Result<T> = std::result::Result<T, Box<Diagnostic>>;

struct Interpreter<'o> {
    /// The file whose statements are running.
    file: FileId,
    /// The files that `use` can name.
    project: Option<&'o Project<'o>>,
    /// The files being run, each of which used the next.
    running: Vec<FileId>,
    env: Env<Val>,
    budget: Budget,
    output: &'o mut dyn FnMut(&str),
}

impl Interpreter<'_> {
    fn fail(
        &self,
        code: &'static str,
        range: TextRange,
        message: impl Into<String>,
    ) -> Box<Diagnostic> {
        Box::new(Diagnostic::error(code, self.file, range, message))
    }

    fn exhausted(&self, reached: Exhausted, range: TextRange) -> Box<Diagnostic> {
        let code = match reached {
            Exhausted::Steps => "CALC007",
            _ => "CALC008",
        };
        Box::new(reached.diagnostic(code, self.file, range))
    }

    fn step(&mut self, range: TextRange) -> Result<()> {
        self.budget
            .step()
            .map_err(|reached| self.exhausted(reached, range))
    }

    /// A part the grammar requires. Trees with errors may lack it.
    fn part<T>(&self, part: Option<T>, range: TextRange) -> Result<T> {
        part.ok_or_else(|| self.fail("CALC009", range, "this part of the program is missing"))
    }

    fn too_large(&self, range: TextRange) -> Box<Diagnostic> {
        self.fail("CALC003", range, "the number is too large")
    }
}

/// The text of a node, without the space around it.
fn node_text(node: &langmeld::SyntaxNode) -> String {
    node.text().to_string().trim().to_owned()
}

fn number(value: &Val) -> f64 {
    match value {
        Value::Int(whole) => *whole as f64,
        Value::Float(number) => *number,
        _ => f64::NAN,
    }
}

/// Runs a program that parsed without errors, giving what it shows to `output`, with
/// the most steps and calls Calc allows.
pub fn run(file: &File, id: FileId, output: &mut dyn FnMut(&str)) -> Result<()> {
    run_within(file, id, Budget::new(MOST_STEPS, MOST_DEPTH), output)
}

/// Like [`run`], with a budget of your own.
pub fn run_within(
    file: &File,
    id: FileId,
    budget: Budget,
    output: &mut dyn FnMut(&str),
) -> Result<()> {
    execute(file, id, None, budget, output)
}

/// Runs the file `id` of a project, in which `use` can name the other files, with the most
/// steps and calls Calc allows.
///
/// ```
/// use calc::interp::run_project;
/// use langmeld::bind::Project;
/// use langmeld::project::MemoryFiles;
///
/// let mut files = MemoryFiles::default();
/// files.insert("main.calc", "use \"lib.calc\"; print(twice(4));");
/// files.insert("lib.calc", "fn twice(n) { n * 2 }");
/// let mut project = Project::new(calc::syntax::loaded());
/// let main = project.open("main.calc", &files).expect("there");
/// let mut shown = Vec::new();
/// run_project(&project, main, &mut |line| shown.push(line.to_owned()))?;
/// assert_eq!(shown, ["8"]);
/// # Ok::<(), Box<langmeld::Diagnostic>>(())
/// ```
pub fn run_project<'p>(
    project: &'p Project<'p>,
    id: FileId,
    output: &'p mut dyn FnMut(&str),
) -> Result<()> {
    let found = project
        .file(id)
        .and_then(|file| File::cast(file.parse().syntax()));
    let Some(file) = found else {
        let message = "there is no such file in the project";
        return Err(Box::new(Diagnostic::error(
            "CALC011",
            id,
            TextRange::default(),
            message,
        )));
    };
    let budget = Budget::new(MOST_STEPS, MOST_DEPTH);
    execute(&file, id, Some(project), budget, output)
}

fn execute<'o>(
    file: &File,
    id: FileId,
    project: Option<&'o Project<'o>>,
    budget: Budget,
    output: &'o mut dyn FnMut(&str),
) -> Result<()> {
    let mut interpreter = Interpreter {
        file: id,
        project,
        running: vec![id],
        env: Env::new(),
        budget,
        output,
    };
    interpreter.items(file.items().collect(), true)?;
    Ok(())
}
