//! {{Name}} for the web: `check`, `compile` and a language server for a web worker.
//! `wasm-bindgen` writes the TypeScript types from what is declared here.

use langmeld::ide::{LanguageHooks, Server};
use langmeld::kit::source_map::Origin;
use langmeld::{Diagnostic, FileId, Parse, Severity, SourceFile, parse};
use wasm_bindgen::prelude::wasm_bindgen;
use {{crate}}::syntax;

struct Hooks;

impl LanguageHooks for Hooks {}

/// A language server for one page.
#[wasm_bindgen]
pub struct LanguageServer(Server<'static, Hooks>);

#[wasm_bindgen]
impl LanguageServer {
    /// A server waiting to be initialized.
    #[wasm_bindgen(constructor)]
    #[allow(clippy::new_without_default)] // JavaScript calls `new`.
    pub fn new() -> Self {
        Self(Server::new(syntax::loaded(), Hooks))
    }

    /// Takes a message of the protocol and gives the messages to post back.
    pub fn handle(&mut self, message: &str) -> Vec<String> {
        self.0.handle_json(message)
    }
}

/// A problem in a program.
#[wasm_bindgen(getter_with_clone)]
pub struct Problem {
    /// Its code, such as `LM-P001`.
    pub code: String,
    /// What is wrong.
    pub message: String,
    /// Whether it is a warning, not an error.
    pub warning: bool,
    /// Where it starts, in UTF-16 units from the start of the text.
    pub start: u32,
    /// Where it ends, counted the same way.
    pub end: u32,
}

/// What compiling a program gave, and where it stopped if it did.
#[wasm_bindgen(getter_with_clone)]
pub struct Output {
    /// What the program gave.
    pub output: String,
    /// What stopped it, empty when nothing did.
    pub error: String,
    /// Where the error starts, in UTF-16 units from the start of the text.
    pub start: u32,
    /// Where the error ends, counted the same way.
    pub end: u32,
}

fn read(text: &str) -> Option<(SourceFile, Parse)> {
    let source = SourceFile::new(FileId::new(0), "main.{{extension}}", text).ok()?;
    let parsed = parse(syntax::language(), &source);
    Some((source, parsed))
}

fn problem(source: &SourceFile, found: &Diagnostic) -> Problem {
    let (start, end) = Origin::new(found.file, found.range).utf16(source);
    Problem {
        code: found.code.to_string(),
        message: found.message.clone(),
        warning: found.severity != Severity::Error,
        start,
        end,
    }
}

/// The problems of a program.
#[wasm_bindgen]
pub fn check(text: &str) -> Vec<Problem> {
    let Some((source, parsed)) = read(text) else {
        return Vec::new();
    };
    let found = parsed.diagnostics.iter();
    found.map(|found| problem(&source, found)).collect()
}

/// Compiles a program. A program with syntax errors gives nothing: `check` tells them.
#[wasm_bindgen]
pub fn compile(text: &str) -> Output {
    let mut result = Output {
        output: String::new(),
        error: String::new(),
        start: 0,
        end: 0,
    };
    let Some((source, parsed)) = read(text) else {
        result.error = "the program is too large".to_owned();
        return result;
    };
    if parsed.diagnostics.is_empty() {
        evaluate(&source, &parsed, &mut result);
    }
    result
}

{{evaluate}}