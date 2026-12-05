//! Calls: of functions the program declared, and of the built-in ones.

use langmeld::TextRange;
use langmeld::ast::AstNode;
use langmeld::kit::interp::Value;

use crate::syntax::{Call, Expr};

use super::{Interpreter, Result, Val, node_text, number};

impl Interpreter<'_> {
    pub(super) fn call(&mut self, call: &Call, range: TextRange) -> Result<Val> {
        let callee = self.part(call.operand(), range)?;
        let arguments: Vec<Expr> = call.args().collect();
        let name = match &callee {
            Expr::Var(var) => Some(node_text(var.syntax())),
            _ => None,
        };
        let function = match name
            .as_deref()
            .map(|name| (name, self.env.get(name).cloned()))
        {
            Some((_, Some(Value::Other(function)))) => function,
            Some((name, None)) if matches!(name, "print" | "sqrt" | "abs") => {
                return self.builtin(name, &arguments, range);
            }
            Some((name, None)) => {
                return Err(self.fail("CALC001", range, format!("`{name}` is not defined")));
            }
            _ => {
                let what = self.value(&callee)?;
                return Err(self.fail(
                    "CALC006",
                    callee.syntax().text_range(),
                    format!("{} cannot be called", what.type_name()),
                ));
            }
        };
        let parameters: Vec<_> = function.decl.params().collect();
        if parameters.len() != arguments.len() {
            return Err(self.fail(
                "CALC005",
                range,
                format!(
                    "`{}` takes {} but was given {}",
                    function.name,
                    count(parameters.len()),
                    count(arguments.len())
                ),
            ));
        }
        let mut values = Vec::new();
        for argument in &arguments {
            values.push(self.value(argument)?);
        }
        let body = self.part(function.decl.body(), range)?;
        self.budget
            .enter()
            .map_err(|reached| self.exhausted(reached, range))?;
        self.env.push_frame();
        for (parameter, value) in parameters.iter().zip(values) {
            if let Some(name) = parameter.name() {
                self.env.define(node_text(name.syntax()), value);
            }
        }
        // Its problems are in the file that declares it.
        let caller = std::mem::replace(&mut self.file, function.file);
        let result = self.block(&body);
        self.file = caller;
        self.env.pop();
        self.budget.leave();
        result
    }

    fn builtin(&mut self, name: &str, arguments: &[Expr], range: TextRange) -> Result<Val> {
        let mut values = Vec::new();
        for argument in arguments {
            values.push(self.value(argument)?);
        }
        if name == "print" {
            let shown: Vec<_> = values.iter().map(ToString::to_string).collect();
            (self.output)(&shown.join(" "));
            return Ok(Value::Nothing);
        }
        let [value] = values.as_slice() else {
            return Err(self.fail(
                "CALC005",
                range,
                format!(
                    "`{name}` takes one argument but was given {}",
                    count(values.len())
                ),
            ));
        };
        match (name, value) {
            ("abs", Value::Int(whole)) => whole
                .checked_abs()
                .map(Value::Int)
                .ok_or_else(|| self.too_large(range)),
            ("abs", Value::Float(number)) => Ok(Value::Float(number.abs())),
            ("sqrt", Value::Int(_) | Value::Float(_)) => Ok(Value::Float(number(value).sqrt())),
            _ => Err(self.fail(
                "CALC004",
                range,
                format!("`{name}` does not work on {}", value.type_name()),
            )),
        }
    }
}

fn count(arguments: usize) -> String {
    match arguments {
        1 => "1 argument".to_owned(),
        n => format!("{n} arguments"),
    }
}
