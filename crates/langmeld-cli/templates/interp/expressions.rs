//! What each kind of expression gives. A new operator or atom of `expr Expr` in the
//! grammar does not compile until it has an arm here.

use langmeld::ast::AstNode;

use crate::syntax::Expr;

use super::{Interpreter, Result};

impl Interpreter<'_> {
    /// Works out the value of an expression.
    pub(super) fn value(&mut self, expr: &Expr) -> Result<i64> {
        let too_large = |this: &Self| {
            this.fail("{{CODE}}003", expr.range(), "the number is too large".into())
        };
        match expr {
            Expr::Number(number) => {
                let digits = number.syntax().text().to_string().replace('_', "");
                digits.trim().parse().map_err(|_| too_large(self))
            }
            Expr::Variable(variable) => {
                let name = variable.syntax().text().to_string();
                let name = name.trim();
                self.names.get(name).copied().ok_or_else(|| {
                    let message = format!("`{name}` is not defined");
                    self.fail("{{CODE}}001", variable.range(), message)
                })
            }
            Expr::Group(group) => {
                let inner = self.part(group.inner(), group)?;
                self.value(&inner)
            }
            Expr::Negation(negation) => {
                let operand = self.part(negation.operand(), negation)?;
                let value = self.value(&operand)?;
                value.checked_neg().ok_or_else(|| too_large(self))
            }
            Expr::Sum(sum) => {
                let (lhs, rhs) = (self.part(sum.lhs(), sum)?, self.part(sum.rhs(), sum)?);
                let (lhs, rhs) = (self.value(&lhs)?, self.value(&rhs)?);
                let operator = self.part(sum.operator(), sum)?;
                match operator.text() {
                    "+" => lhs.checked_add(rhs),
                    _ => lhs.checked_sub(rhs),
                }
                .ok_or_else(|| too_large(self))
            }
            Expr::Product(product) => {
                let lhs = self.part(product.lhs(), product)?;
                let rhs = self.part(product.rhs(), product)?;
                let (lhs, rhs) = (self.value(&lhs)?, self.value(&rhs)?);
                let operator = self.part(product.operator(), product)?;
                if operator.text() == "*" {
                    return lhs.checked_mul(rhs).ok_or_else(|| too_large(self));
                }
                if rhs == 0 {
                    let message = "division by zero".into();
                    return Err(self.fail("{{CODE}}002", product.range(), message));
                }
                lhs.checked_div(rhs).ok_or_else(|| too_large(self))
            }
        }
    }
}
