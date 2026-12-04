//! Turning a tree into a language's own representation, keeping where each part came
//! from and collecting every problem on the way.
//!
//! A step returns `None` when it cannot go on, having recorded why;
//! [`Lower::finish`] gives the result, or all the problems.

use langmeld_syntax::ast::AstNode;
use langmeld_syntax::{Diagnostic, FileId, SyntaxElement, TextRange};

use super::literal::LiteralError;
use super::source_map::{Located, Origin};

/// The lowering of one file.
#[derive(Debug)]
pub struct Lower {
    file: FileId,
    problems: Vec<Diagnostic>,
}

impl Lower {
    /// Starts lowering the file `file`.
    pub fn new(file: FileId) -> Self {
        Self {
            file,
            problems: Vec::new(),
        }
    }

    /// Where a node is.
    pub fn origin(&self, node: &impl AstNode) -> Origin {
        Origin::of(self.file, node)
    }

    /// Records a problem.
    pub fn report(&mut self, problem: Diagnostic) {
        self.problems.push(problem);
    }

    /// Records an error about the place `at`.
    pub fn error(&mut self, at: Origin, code: &'static str, message: impl Into<String>) {
        self.report(at.error(code, message));
    }

    /// A part the grammar requires of `of`, called `what`. A tree of broken source
    /// may lack it, which is recorded.
    pub fn part<P: AstNode>(
        &mut self,
        part: Option<P>,
        of: &impl AstNode,
        what: &str,
    ) -> Option<P> {
        let found = part.filter(|part| !part.range().is_empty());
        if found.is_none() {
            let message = format!("the {what} is missing");
            self.error(self.origin(of), "LM-K001", message);
        }
        found
    }

    /// The value of the literal that `node` holds, read by `read`, such as
    /// [`literal::int`](super::literal::int).
    pub fn literal<T>(
        &mut self,
        node: &impl AstNode,
        read: impl FnOnce(&str) -> Result<T, LiteralError>,
    ) -> Option<Located<T>> {
        // The text without the space and comments around it.
        let mut tokens = node
            .syntax()
            .descendants_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .filter(|token| !token.text().trim().is_empty());
        let Some(token) = tokens.next() else {
            self.error(self.origin(node), "LM-K001", "the value is missing");
            return None;
        };
        let origin = Origin::new(self.file, token.text_range());
        match read(token.text()) {
            Ok(value) => Some(Located::new(origin, value)),
            Err(problem) => {
                self.report(problem.diagnostic(origin));
                None
            }
        }
    }

    /// Lowers a node with `lower`, giving the value with the place of the node.
    pub fn node<N: AstNode, T>(
        &mut self,
        node: N,
        lower: impl FnOnce(&mut Self, N) -> Option<T>,
    ) -> Option<Located<T>> {
        let origin = self.origin(&node);
        lower(self, node).map(|value| Located::new(origin, value))
    }

    /// Lowers every node, so that the problems of all of them are found, and gives
    /// the values only if each could be lowered.
    pub fn each<N: AstNode, T>(
        &mut self,
        nodes: impl IntoIterator<Item = N>,
        mut lower: impl FnMut(&mut Self, N) -> Option<T>,
    ) -> Option<Vec<Located<T>>> {
        let found: Vec<_> = nodes
            .into_iter()
            .map(|node| self.node(node, &mut lower))
            .collect();
        found.into_iter().collect()
    }

    /// The problems recorded so far.
    pub fn problems(&self) -> &[Diagnostic] {
        &self.problems
    }

    /// The result of lowering: `value` if there is one and no error was recorded,
    /// and otherwise the problems in source order, which are never none.
    pub fn finish<T>(mut self, value: Option<T>) -> Result<T, Vec<Diagnostic>> {
        let failed = self
            .problems
            .iter()
            .any(|problem| problem.severity == langmeld_syntax::Severity::Error);
        match value {
            Some(value) if !failed => Ok(value),
            _ => {
                if !failed {
                    let message = "the file could not be lowered";
                    let whole = Origin::new(self.file, TextRange::default());
                    self.error(whole, "LM-K001", message);
                }
                self.problems
                    .sort_by_key(|problem| (problem.range.start(), problem.code));
                Err(self.problems)
            }
        }
    }
}
