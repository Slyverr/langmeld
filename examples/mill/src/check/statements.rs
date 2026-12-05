//! What each statement asks of its parts.

use langmeld::ast::AstNode;

use crate::syntax::{Block, ElseBranch, Expr, ExprStmt, FnDecl, If, Item, Let, Return, Statement};
use crate::types::Type;

use super::{Checker, declarations, text};

impl Checker<'_> {
    pub(super) fn item(&mut self, item: Item) {
        match item {
            Item::Use(_) | Item::RecordDecl(_) => {}
            Item::FnDecl(decl) => self.function(&decl),
            Item::Let(binding) => self.binding(&binding),
            Item::ExprStmt(statement) => self.expression_statement(&statement),
            Item::If(branch) => self.branch(&branch),
            Item::While(repeat) => {
                self.condition(repeat.condition());
                self.block(repeat.body());
            }
            Item::For(repeat) => {
                let list = self.optional(repeat.list());
                let element = match list {
                    Type::List(element) => *element,
                    other => {
                        if let Some(list) = repeat.list() {
                            self.expect(&Type::List(Box::new(Type::Unknown)), &other, list.range());
                        }
                        Type::Unknown
                    }
                };
                self.names.push();
                if let Some(name) = repeat.name() {
                    self.names.define(text(&name), element);
                }
                self.block(repeat.body());
                self.names.pop();
            }
            Item::Return(statement) => self.give_back(&statement),
        }
    }

    fn statement(&mut self, statement: Statement) {
        // A statement is an item that can be written inside a block.
        if let Some(item) = Item::cast(statement.syntax().clone()) {
            self.item(item);
        }
    }

    fn block(&mut self, block: Option<Block>) {
        let Some(block) = block else {
            return;
        };
        self.names.push();
        for statement in block.statements() {
            self.statement(statement);
        }
        self.names.pop();
    }

    fn function(&mut self, decl: &FnDecl) {
        let signature = declarations::signature(decl);
        // A function sees its parameters and its own names, not those of the file.
        let outer = std::mem::take(&mut self.names);
        for (name, ty) in signature.params {
            self.names.define(name, ty);
        }
        let outer_result = self.result.replace(signature.result.clone());
        self.block(decl.body());
        self.result = outer_result;
        self.names = outer;
        if signature.result != Type::Nothing
            && !decl.body().is_some_and(|body| returns(&body))
            && let Some(name) = decl.name()
        {
            let message = format!(
                "`{}` gives {}, but can end without a `return`",
                text(&name),
                signature.result
            );
            self.error("MILL005", name.range(), message);
        }
    }

    fn binding(&mut self, binding: &Let) {
        let given = self.optional(binding.value());
        let ty = match binding.annotation() {
            Some(annotation) => {
                let wanted = declarations::resolve(annotation.r#type());
                if let Some(value) = binding.value() {
                    self.expect(&wanted, &given, value.range());
                }
                wanted
            }
            None => given,
        };
        if let Some(name) = binding.name() {
            self.names.define(text(&name), ty);
        }
    }

    fn expression_statement(&mut self, statement: &ExprStmt) {
        let target = self.optional(statement.target());
        let Some(assignment) = statement.assignment() else {
            return;
        };
        let given = self.optional(assignment.value());
        match statement.target() {
            Some(Expr::Variable(_)) => {
                if let Some(value) = assignment.value() {
                    self.expect(&target, &given, value.range());
                }
            }
            Some(other) => self.error("MILL007", other.range(), "only a name can be assigned to"),
            None => {}
        }
    }

    fn branch(&mut self, branch: &If) {
        self.condition(branch.condition());
        self.block(branch.body());
        match branch.otherwise().and_then(|otherwise| otherwise.branch()) {
            Some(ElseBranch::If(next)) => self.branch(&next),
            Some(ElseBranch::Block(block)) => self.block(Some(block)),
            None => {}
        }
    }

    fn condition(&mut self, condition: Option<Expr>) {
        if let Some(condition) = condition {
            let given = self.expression(&condition);
            self.expect(&Type::Bool, &given, condition.range());
        }
    }

    fn give_back(&mut self, statement: &Return) {
        let given = statement
            .value()
            .map_or(Type::Nothing, |value| self.expression(&value));
        match self.result.clone() {
            Some(wanted) => {
                let at = statement
                    .value()
                    .map_or_else(|| statement.range(), |value| value.range());
                self.expect(&wanted, &given, at);
            }
            None => self.error(
                "MILL006",
                statement.range(),
                "`return` is outside a function",
            ),
        }
    }
}

/// Whether every way through a block ends in `return`.
fn returns(block: &Block) -> bool {
    block.statements().any(|statement| match statement {
        Statement::Return(_) => true,
        Statement::If(branch) => both_return(&branch),
        _ => false,
    })
}

fn both_return(branch: &If) -> bool {
    branch.body().is_some_and(|body| returns(&body))
        && match branch.otherwise().and_then(|otherwise| otherwise.branch()) {
            Some(ElseBranch::If(next)) => both_return(&next),
            Some(ElseBranch::Block(block)) => returns(&block),
            None => false,
        }
}
