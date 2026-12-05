//! Giving everything a type. Names that nothing defines are reported by Langmeld from the
//! `bind` rules of the grammar, so they are left alone here.
//!
//! - `declarations`: records and functions of every file.
//! - `statements`: what statements ask of their parts.
//! - `expressions`: the type of each expression.

mod declarations;
mod expressions;
mod statements;

pub(crate) use expressions::outermost;

use langmeld::ast::AstNode;
use langmeld::bind::Project;
use langmeld::kit::interp::Env;
use langmeld::{Diagnostic, FileId, TextRange};

use crate::load;
use crate::types::{Declarations, Type};

/// What `explain` says about each code of the checks.
pub const EXPLANATIONS: [(&str, &str); 7] = [
    (
        "MILL001",
        "A value of one type is used where another is wanted.",
    ),
    (
        "MILL002",
        "A record has no field of this name, or a field is given twice or left out.",
    ),
    (
        "MILL003",
        "A function is called with the wrong number of arguments.",
    ),
    ("MILL004", "Something that is not a function is called."),
    (
        "MILL005",
        "A function that gives a value can end without a `return`.",
    ),
    ("MILL006", "`return` is written outside a function."),
    (
        "MILL007",
        "Only a name can be assigned to, and only one that holds a value.",
    ),
];

/// The state of checking one file.
struct Checker<'d> {
    declared: &'d Declarations,
    file: FileId,
    names: Env<Type>,
    /// What the function being checked gives, if one is.
    result: Option<Type>,
    problems: Vec<Diagnostic>,
}

impl Checker<'_> {
    fn error(&mut self, code: &'static str, at: TextRange, message: impl Into<String>) {
        self.problems
            .push(Diagnostic::error(code, self.file, at, message));
    }

    fn expect(&mut self, wanted: &Type, given: &Type, at: TextRange) {
        if !wanted.accepts(given) {
            let message = format!("expected {wanted}, found {given}");
            self.error("MILL001", at, message);
        }
    }
}

/// The text of a node, without the space around it.
pub(crate) fn text(node: &impl AstNode) -> String {
    node.syntax().text().to_string().trim().to_owned()
}

/// What a program declares.
pub fn declarations(project: &Project<'_>, root: FileId) -> Declarations {
    declarations::collect(project, &load::order(project, root))
}

/// The type problems of the file `id`, which parses without problems. The files it uses
/// give it their records and functions.
pub fn file(project: &Project<'_>, id: FileId) -> Vec<Diagnostic> {
    let declared = declarations(project, id);
    let Some(tree) = load::tree(project, id) else {
        return Vec::new();
    };
    let mut checker = Checker {
        declared: &declared,
        file: id,
        names: Env::new(),
        result: None,
        problems: Vec::new(),
    };
    for item in tree.items() {
        checker.item(item);
    }
    checker.problems
}
