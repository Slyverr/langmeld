//! The Calc language server for a browser: a web worker gives it each message as
//! JSON and posts the replies back to the page.

use calc::syntax::File;
use calc::{checks, interp};
use langmeld::ast::AstNode;
use langmeld::ide::{LanguageHooks, Server};
use langmeld::{Diagnostic, FileId, Parse, SourceFile, parse};
use langmeld_ide::kit::source_map::Origin;
use wasm_bindgen::prelude::wasm_bindgen;

struct Checks;

impl LanguageHooks for Checks {
    fn diagnostics(&self, file: &SourceFile, parsed: &Parse) -> Vec<Diagnostic> {
        if parsed.diagnostics.is_empty() {
            checks::divisions_by_zero(file, parsed)
        } else {
            Vec::new()
        }
    }

    fn resolver(&self) -> Option<&dyn langmeld::bind::Resolver> {
        Some(&calc::Builtins)
    }
}

/// A language server for one page.
#[wasm_bindgen]
pub struct CalcServer(Server<'static, Checks>);

#[wasm_bindgen]
impl CalcServer {
    /// A server waiting to be initialized.
    #[wasm_bindgen(constructor)]
    #[allow(clippy::new_without_default)] // JavaScript calls `new`.
    pub fn new() -> Self {
        let loaded = calc::syntax::loaded();
        Self(Server::new(loaded, Checks))
    }

    /// Takes a message of the protocol and gives the messages to post back.
    pub fn handle(&mut self, message: &str) -> Vec<String> {
        self.0.handle_json(message)
    }
}

/// What running a program showed, and where it stopped if it did.
#[wasm_bindgen(getter_with_clone)]
pub struct Run {
    /// The lines the program printed.
    pub output: String,
    /// What stopped the program, empty when it ran to its end.
    pub error: String,
    /// Where the error starts, in UTF-16 units from the start of the text.
    pub start: u32,
    /// Where the error ends, counted the same way.
    pub end: u32,
}

/// Runs a program. A program with syntax errors is not run: the language server
/// shows those.
#[wasm_bindgen]
pub fn run(text: &str) -> Run {
    let mut result = Run {
        output: String::new(),
        error: String::new(),
        start: 0,
        end: 0,
    };
    let Ok(source) = SourceFile::new(FileId::new(0), "main.calc", text) else {
        result.error = "the program is too large".to_owned();
        return result;
    };
    let parsed = parse(calc::language(), &source);
    let program = File::cast(parsed.syntax()).filter(|_| parsed.diagnostics.is_empty());
    let Some(program) = program else {
        return result;
    };
    let mut show = |line: &str| {
        result.output.push_str(line);
        result.output.push('\n');
    };
    if let Err(problem) = interp::run(&program, source.id(), &mut show) {
        (result.start, result.end) = Origin::new(problem.file, problem.range).utf16(&source);
        result.error = format!("{}: {}", problem.code, problem.message);
    }
    result
}
