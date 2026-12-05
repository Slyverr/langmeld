//! What items do: declarations, `use` and expression statements, and blocks of them.

use langmeld::TextRange;
use langmeld::ast::AstNode;
use langmeld::kit::interp::Value;

use crate::syntax::{Block, File, Item, UseStmt};

use super::{Function, Interpreter, Result, Val, node_text};

impl Interpreter<'_> {
    /// Declares the functions of a list of items, so that they can be called from
    /// anywhere in it.
    fn declare(&mut self, items: &[Item]) {
        for item in items {
            if let Item::FnDecl(decl) = item
                && let Some(name) = decl.name()
            {
                let name = node_text(name.syntax());
                let function = Function {
                    name: name.clone(),
                    decl: decl.clone(),
                    file: self.file,
                };
                self.env.define(name, Value::Other(function));
            }
        }
    }

    /// Runs a list of items. The value is that of the last one, if it is an expression
    /// that is not ended by `;`.
    pub(super) fn items(&mut self, items: Vec<Item>, show: bool) -> Result<Val> {
        self.declare(&items);
        let mut last = Value::Nothing;
        for item in items {
            self.step(item_range(&item))?;
            last = Value::Nothing;
            match item {
                Item::LetStmt(binding) => {
                    let name = self.part(binding.name(), binding.syntax().text_range())?;
                    let value = self.part(binding.value(), binding.syntax().text_range())?;
                    let value = self.value(&value)?;
                    self.env.define(node_text(name.syntax()), value);
                }
                Item::FnDecl(_) => {}
                Item::UseStmt(statement) => self.import(&statement)?,
                Item::ExprStmt(statement) => {
                    let expr = self.part(statement.expr(), statement.syntax().text_range())?;
                    let value = self.value(&expr)?;
                    let ended = statement
                        .syntax()
                        .children_with_tokens()
                        .any(|child| child.kind() == self.semicolon());
                    if show && value != Value::Nothing {
                        (self.output)(&value.to_string());
                    } else if !ended {
                        last = value;
                    }
                }
            }
        }
        Ok(last)
    }

    /// Runs the file a `use` names where it is written, unless it is running already.
    fn import(&mut self, statement: &UseStmt) -> Result<()> {
        let range = statement.syntax().text_range();
        let path = self.part(statement.path(), range)?;
        let project = self.project;
        let found = project.and_then(|project| {
            let id = project.import_at(self.file, path.syntax().text_range().start())?;
            Some((id, project.file(id)?))
        });
        let Some((id, imported)) = found else {
            let message = format!("cannot read {}", path.text());
            return Err(self.fail("CALC011", path.syntax().text_range(), message));
        };
        if self.running.contains(&id) {
            return Ok(());
        }
        // The problems of that file are shown in it.
        if let Some(problem) = imported.parse().diagnostics.first() {
            return Err(Box::new(problem.clone()));
        }
        let file = File::cast(imported.parse().syntax());
        let file = self.part(file, range)?;
        self.budget
            .enter()
            .map_err(|reached| self.exhausted(reached, range))?;
        self.running.push(id);
        let using = std::mem::replace(&mut self.file, id);
        let ran = self.items(file.items().collect(), false);
        self.file = using;
        self.running.pop();
        self.budget.leave();
        ran.map(drop)
    }

    fn semicolon(&self) -> langmeld::SyntaxKind {
        crate::syntax::language()
            .token_kind(";")
            .unwrap_or(langmeld::SyntaxKind::ERROR)
    }

    pub(super) fn block(&mut self, block: &Block) -> Result<Val> {
        self.env.push();
        let value = self.items(block.stmts().collect(), false);
        self.env.pop();
        value
    }
}

fn item_range(item: &Item) -> TextRange {
    match item {
        Item::LetStmt(it) => it.syntax().text_range(),
        Item::FnDecl(it) => it.syntax().text_range(),
        Item::UseStmt(it) => it.syntax().text_range(),
        Item::ExprStmt(it) => it.syntax().text_range(),
    }
}
