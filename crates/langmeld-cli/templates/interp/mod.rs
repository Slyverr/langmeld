//! Runs programs by walking their trees. Change this to give the language its own
//! meaning; the compiler shows what to update when the grammar changes.
//!
//! - `statements`: what each kind of statement does.
//! - `expressions`: what each kind of expression gives.

mod expressions;
mod statements;

use langmeld::ast::AstNode;
use langmeld::kit::interp::Env;
use langmeld::{Diagnostic, FileId, TextRange};

use crate::syntax::File;

/// A problem found while running.
type Result<T> = std::result::Result<T, Box<Diagnostic>>;

struct Interpreter<'o> {
    file: FileId,
    names: Env<i64>,
    output: &'o mut dyn FnMut(&str),
}

impl Interpreter<'_> {
    fn fail(&self, code: &'static str, range: TextRange, message: String) -> Box<Diagnostic> {
        Box::new(Diagnostic::error(code, self.file, range, message))
    }

    /// A part the grammar requires. Trees with errors may lack it.
    fn part<T>(&self, part: Option<T>, of: &impl AstNode) -> Result<T> {
        part.ok_or_else(|| self.fail("{{CODE}}000", of.range(), "this is incomplete".into()))
    }
}

/// Runs a program that parsed without errors, writing what it prints to `output`.
pub fn run(file: &File, id: FileId, output: &mut dyn FnMut(&str)) -> Result<()> {
    let mut interpreter = Interpreter {
        file: id,
        names: Env::new(),
        output,
    };
    file.statements()
        .try_for_each(|statement| interpreter.statement(statement))
}

/// What `explain` says about each code of the language.
pub const EXPLANATIONS: [(&str, &str); 4] = [
    ("{{CODE}}000", "A statement is incomplete."),
    ("{{CODE}}001", "A name is used that no `let` defines before it."),
    ("{{CODE}}002", "A number is divided by zero, which has no result."),
    ("{{CODE}}003", "A number does not fit in 64 bits."),
];
