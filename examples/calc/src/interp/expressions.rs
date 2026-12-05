//! What expressions give: literals, names, `if`, and the way to operators and calls.

use langmeld::TextRange;
use langmeld::ast::AstNode;
use langmeld::kit::interp::Value;

use crate::syntax::{Expr, If, Literal};

use super::{Interpreter, Result, Val, node_text};

impl Interpreter<'_> {
    pub(super) fn value(&mut self, expr: &Expr) -> Result<Val> {
        let range = expr.syntax().text_range();
        self.step(range)?;
        match expr {
            Expr::Literal(literal) => self.literal(literal),
            Expr::Paren(paren) => {
                let inner = self.part(paren.inner(), range)?;
                self.value(&inner)
            }
            Expr::Var(var) => {
                let name = node_text(var.syntax());
                self.env
                    .get(&name)
                    .cloned()
                    .ok_or_else(|| self.fail("CALC001", range, format!("`{name}` is not defined")))
            }
            Expr::If(branch) => self.branch(branch, range),
            Expr::Neg(negation) => {
                let operand = self.part(negation.operand(), range)?;
                match self.value(&operand)? {
                    Value::Int(whole) => whole
                        .checked_neg()
                        .map(Value::Int)
                        .ok_or_else(|| self.too_large(range)),
                    Value::Float(number) => Ok(Value::Float(-number)),
                    other => Err(self.fail(
                        "CALC004",
                        range,
                        format!("cannot negate {}", other.type_name()),
                    )),
                }
            }
            Expr::Mul(product) => {
                let (lhs, rhs) = (
                    self.part(product.lhs(), range)?,
                    self.part(product.rhs(), range)?,
                );
                let operator = self.part(product.operator(), range)?;
                let (lhs, rhs) = (self.value(&lhs)?, self.value(&rhs)?);
                self.arithmetic(operator.text(), lhs, rhs, range)
            }
            Expr::Add(sum) => {
                let (lhs, rhs) = (self.part(sum.lhs(), range)?, self.part(sum.rhs(), range)?);
                let operator = self.part(sum.operator(), range)?;
                let (lhs, rhs) = (self.value(&lhs)?, self.value(&rhs)?);
                self.arithmetic(operator.text(), lhs, rhs, range)
            }
            Expr::Cmp(comparison) => {
                let (lhs, rhs) = (
                    self.part(comparison.lhs(), range)?,
                    self.part(comparison.rhs(), range)?,
                );
                let operator = self.part(comparison.operator(), range)?;
                let (lhs, rhs) = (self.value(&lhs)?, self.value(&rhs)?);
                self.compare(operator.text(), &lhs, &rhs, range)
            }
            Expr::Call(call) => self.call(call, range),
        }
    }

    fn literal(&self, literal: &Literal) -> Result<Val> {
        let range = literal.syntax().text_range();
        let written = node_text(literal.syntax());
        if written == "true" || written == "false" {
            return Ok(Value::Bool(written == "true"));
        }
        if let Some(quoted) = written.strip_prefix('"') {
            return Ok(Value::text(unescape(
                quoted.strip_suffix('"').unwrap_or(quoted),
            )));
        }
        let digits = written.replace('_', "");
        let hex = digits
            .strip_prefix("0x")
            .or_else(|| digits.strip_prefix("0X"));
        if let Some(hex) = hex {
            return i64::from_str_radix(hex, 16)
                .map(Value::Int)
                .map_err(|_| self.too_large(range));
        }
        if digits.contains(['.', 'e', 'E']) {
            return digits
                .parse::<f64>()
                .ok()
                .filter(|number| number.is_finite())
                .map(Value::Float)
                .ok_or_else(|| self.too_large(range));
        }
        digits
            .parse()
            .map(Value::Int)
            .map_err(|_| self.too_large(range))
    }

    fn branch(&mut self, branch: &If, range: TextRange) -> Result<Val> {
        let cond = self.part(branch.cond(), range)?;
        let then = self.part(branch.then(), range)?;
        match self.value(&cond)? {
            Value::Bool(true) => self.block(&then),
            Value::Bool(false) => branch
                .r#else()
                .map_or(Ok(Value::Nothing), |other| self.block(&other)),
            other => Err(self.fail(
                "CALC004",
                cond.syntax().text_range(),
                format!(
                    "the condition must be true or false, not {}",
                    other.type_name()
                ),
            )),
        }
    }
}

/// The text of a string with its escapes read.
fn unescape(written: &str) -> String {
    let mut text = String::new();
    let mut chars = written.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            text.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => text.push('\n'),
            Some('t') => text.push('\t'),
            Some('r') => text.push('\r'),
            Some(other) => text.push(other),
            None => text.push('\\'),
        }
    }
    text
}
