//! What each kind of statement does. A new alternative of `Statement` in the grammar
//! does not compile until it has an arm here.

use langmeld::ast::AstNode;

use crate::syntax::Statement;

use super::{Interpreter, Result};

impl Interpreter<'_> {
    /// Runs one statement.
    pub(super) fn statement(&mut self, statement: Statement) -> Result<()> {
        match statement {
            Statement::Let(binding) => {
                let name = self.part(binding.name(), &binding)?;
                let value = self.part(binding.value(), &binding)?;
                let value = self.value(&value)?;
                self.names.define(name.syntax().text().to_string(), value);
            }
            Statement::Print(print) => {
                let value = self.part(print.value(), &print)?;
                let value = self.value(&value)?;
                (self.output)(&value.to_string());
            }
        }
        Ok(())
    }
}
