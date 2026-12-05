//! Running instructions.

use std::collections::BTreeMap;
use std::fmt;

use langmeld::Diagnostic;
use langmeld::kit::interp::{Budget, Env};
use langmeld::kit::source_map::Origin;

use crate::ir::{Function, Op, Program};

/// How many instructions a program may run.
const MOST_STEPS: u64 = 5_000_000;
/// How deep calls may go.
const MOST_DEPTH: u32 = 128;

/// What `explain` says about each code of running.
pub const EXPLANATIONS: [(&str, &str); 4] = [
    (
        "MILL100",
        "The program cannot go on, which a checked program should not meet.",
    ),
    ("MILL101", "A number is divided by zero."),
    ("MILL102", "A list has no element at this place."),
    ("MILL103", "A number does not fit in 64 bits."),
];

/// A value of a running program.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// A number.
    Int(i64),
    /// A text.
    Text(String),
    /// `true` or `false`.
    Bool(bool),
    /// A list.
    List(Vec<Value>),
    /// A record and its fields.
    Record(String, BTreeMap<String, Value>),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Int(number) => write!(f, "{number}"),
            Value::Text(text) => f.write_str(text),
            Value::Bool(truth) => write!(f, "{truth}"),
            Value::List(items) => {
                let items: Vec<_> = items.iter().map(ToString::to_string).collect();
                write!(f, "[{}]", items.join(", "))
            }
            Value::Record(name, fields) => {
                let fields: Vec<_> = fields
                    .iter()
                    .map(|(field, value)| format!("{field}: {value}"))
                    .collect();
                write!(f, "{name}({})", fields.join(", "))
            }
        }
    }
}

type Result<T> = std::result::Result<T, Box<Diagnostic>>;

struct Machine<'p> {
    program: &'p Program,
    budget: Budget,
    output: &'p mut dyn FnMut(&str),
}

/// Runs a program, giving what it prints to `output`.
pub fn run(program: &Program, output: &mut dyn FnMut(&str)) -> Result<()> {
    let mut machine = Machine {
        program,
        budget: Budget::new(MOST_STEPS, MOST_DEPTH),
        output,
    };
    machine.function(&program.main, Env::new())?;
    Ok(())
}

fn stuck(origin: Origin, code: &'static str, message: &str) -> Box<Diagnostic> {
    Box::new(origin.error(code, message))
}

fn pop(stack: &mut Vec<Value>, origin: Origin) -> Result<Value> {
    stack
        .pop()
        .ok_or_else(|| stuck(origin, "MILL100", "there is no value here"))
}

fn pop_many(stack: &mut Vec<Value>, count: usize, origin: Origin) -> Result<Vec<Value>> {
    let from = stack
        .len()
        .checked_sub(count)
        .ok_or_else(|| stuck(origin, "MILL100", "there is no value here"))?;
    Ok(stack.split_off(from))
}

impl Machine<'_> {
    fn function(&mut self, function: &Function, mut names: Env<Value>) -> Result<Value> {
        let mut stack = Vec::new();
        let mut next = 0;
        while let Some(instruction) = function.code.get(next) {
            let origin = instruction.origin;
            next += 1;
            self.budget.step().map_err(|reached| {
                Box::new(reached.diagnostic("MILL104", origin.file, origin.range))
            })?;
            match &instruction.op {
                Op::Int(number) => stack.push(Value::Int(*number)),
                Op::Text(text) => stack.push(Value::Text(text.clone())),
                Op::Bool(truth) => stack.push(Value::Bool(*truth)),
                Op::Load(name) => {
                    let value = names.get(name).cloned();
                    let value = value
                        .ok_or_else(|| stuck(origin, "MILL100", "this name holds nothing yet"))?;
                    stack.push(value);
                }
                Op::Define(name) => {
                    let value = pop(&mut stack, origin)?;
                    names.define(name.clone(), value);
                }
                Op::Store(name) => {
                    let value = pop(&mut stack, origin)?;
                    if !names.set(name, value) {
                        return Err(stuck(origin, "MILL100", "this name holds nothing yet"));
                    }
                }
                Op::Drop => {
                    pop(&mut stack, origin)?;
                }
                Op::List(count) => {
                    let items = pop_many(&mut stack, *count, origin)?;
                    stack.push(Value::List(items));
                }
                Op::Record(name, fields) => {
                    let values = pop_many(&mut stack, fields.len(), origin)?;
                    let fields = fields.iter().cloned().zip(values).collect();
                    stack.push(Value::Record(name.clone(), fields));
                }
                Op::Join(count) => {
                    let parts = pop_many(&mut stack, *count, origin)?;
                    stack.push(Value::Text(parts.iter().map(ToString::to_string).collect()));
                }
                Op::Negate => match pop(&mut stack, origin)? {
                    Value::Int(number) => {
                        stack.push(Value::Int(number.checked_neg().ok_or_else(|| {
                            stuck(origin, "MILL103", "the number is too large")
                        })?))
                    }
                    _ => return Err(stuck(origin, "MILL100", "only a number can be negated")),
                },
                Op::Not => {
                    let value = pop(&mut stack, origin)?;
                    stack.push(Value::Bool(value == Value::Bool(false)));
                }
                Op::Binary(operator) => {
                    let rhs = pop(&mut stack, origin)?;
                    let lhs = pop(&mut stack, origin)?;
                    stack.push(binary(operator, lhs, rhs, origin)?);
                }
                Op::Index => {
                    let index = pop(&mut stack, origin)?;
                    let list = pop(&mut stack, origin)?;
                    let element = match (list, index) {
                        (Value::List(items), Value::Int(index)) => usize::try_from(index)
                            .ok()
                            .and_then(|index| items.get(index).cloned()),
                        _ => None,
                    };
                    stack.push(element.ok_or_else(|| {
                        stuck(origin, "MILL102", "the list has no element at this place")
                    })?);
                }
                Op::Field(name) => {
                    let field = match pop(&mut stack, origin)? {
                        Value::Record(_, mut fields) => fields.remove(name),
                        _ => None,
                    };
                    stack.push(
                        field.ok_or_else(|| stuck(origin, "MILL100", "there is no such field"))?,
                    );
                }
                Op::Call(name, count) => {
                    let args = pop_many(&mut stack, *count, origin)?;
                    let value = self.call(name, args, origin)?;
                    stack.push(value);
                }
                Op::Jump(to) => next = *to,
                Op::JumpIfFalse(to) => {
                    if pop(&mut stack, origin)? == Value::Bool(false) {
                        next = *to;
                    }
                }
                Op::JumpIfFalseKeep(to) => {
                    if stack.last() == Some(&Value::Bool(false)) {
                        next = *to;
                    }
                }
                Op::JumpIfTrueKeep(to) => {
                    if stack.last() == Some(&Value::Bool(true)) {
                        next = *to;
                    }
                }
                Op::Enter => names.push(),
                Op::Leave => names.pop(),
                Op::Return => return pop(&mut stack, origin),
            }
        }
        Ok(Value::List(Vec::new()))
    }

    fn call(&mut self, name: &str, args: Vec<Value>, origin: Origin) -> Result<Value> {
        let program = self.program;
        let Some(function) = program.functions.get(name) else {
            return match (name, args.as_slice()) {
                ("print", [value]) => {
                    (self.output)(&value.to_string());
                    Ok(Value::List(Vec::new()))
                }
                ("len", [Value::List(items)]) => Ok(count(items.len())),
                ("len", [Value::Text(text)]) => Ok(count(text.chars().count())),
                _ => Err(stuck(origin, "MILL100", "this cannot be called")),
            };
        };
        let mut names = Env::new();
        for (param, value) in function.params.iter().zip(args) {
            names.define(param.clone(), value);
        }
        self.budget.enter().map_err(|reached| {
            Box::new(reached.diagnostic("MILL105", origin.file, origin.range))
        })?;
        let result = self.function(function, names);
        self.budget.leave();
        result
    }
}

fn count(length: usize) -> Value {
    Value::Int(i64::try_from(length).unwrap_or(i64::MAX))
}

fn binary(operator: &str, lhs: Value, rhs: Value, origin: Origin) -> Result<Value> {
    let value = match (operator, lhs, rhs) {
        ("==", lhs, rhs) => Value::Bool(lhs == rhs),
        ("!=", lhs, rhs) => Value::Bool(lhs != rhs),
        ("+", Value::Text(a), Value::Text(b)) => Value::Text(a + &b),
        ("+", Value::List(mut a), Value::List(b)) => {
            a.extend(b);
            Value::List(a)
        }
        ("<", Value::Int(a), Value::Int(b)) => Value::Bool(a < b),
        ("<=", Value::Int(a), Value::Int(b)) => Value::Bool(a <= b),
        (">", Value::Int(a), Value::Int(b)) => Value::Bool(a > b),
        (">=", Value::Int(a), Value::Int(b)) => Value::Bool(a >= b),
        ("/" | "%", Value::Int(_), Value::Int(0)) => {
            return Err(stuck(origin, "MILL101", "division by zero"));
        }
        (operator, Value::Int(a), Value::Int(b)) => {
            let result = match operator {
                "+" => a.checked_add(b),
                "-" => a.checked_sub(b),
                "*" => a.checked_mul(b),
                "/" => a.checked_div(b),
                _ => a.checked_rem(b),
            };
            Value::Int(result.ok_or_else(|| stuck(origin, "MILL103", "the number is too large"))?)
        }
        _ => return Err(stuck(origin, "MILL100", "these values do not go together")),
    };
    Ok(value)
}
