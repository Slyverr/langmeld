//! Arithmetic and comparison.

use langmeld::kit::interp::Value;
use langmeld::{Diagnostic, TextRange};

use super::{Interpreter, Result, Val, number};

impl Interpreter<'_> {
    pub(super) fn arithmetic(
        &self,
        operator: &str,
        lhs: Val,
        rhs: Val,
        range: TextRange,
    ) -> Result<Val> {
        let word = match operator {
            "+" => "add",
            "-" => "subtract",
            "*" => "multiply",
            _ => "divide",
        };
        match (&lhs, &rhs) {
            (Value::Int(a), Value::Int(b)) => {
                let (a, b) = (*a, *b);
                let whole = match operator {
                    "+" => a.checked_add(b),
                    "-" => a.checked_sub(b),
                    "*" => a.checked_mul(b),
                    _ if b == 0 => return Err(self.divide_by_zero(range)),
                    _ if a.checked_rem(b) == Some(0) => a.checked_div(b),
                    // A division that leaves a remainder has a fraction.
                    _ => return Ok(Value::Float(a as f64 / b as f64)),
                };
                whole.map(Value::Int).ok_or_else(|| self.too_large(range))
            }
            (Value::Int(_) | Value::Float(_), Value::Int(_) | Value::Float(_)) => {
                let (a, b) = (number(&lhs), number(&rhs));
                let result = match operator {
                    "+" => a + b,
                    "-" => a - b,
                    "*" => a * b,
                    _ if b == 0.0 => return Err(self.divide_by_zero(range)),
                    _ => a / b,
                };
                // Numbers that overflow have no value to show.
                if result.is_finite() {
                    Ok(Value::Float(result))
                } else {
                    Err(self.too_large(range))
                }
            }
            (Value::Text(a), Value::Text(b)) if operator == "+" => {
                Ok(Value::text(format!("{a}{b}")))
            }
            _ => Err(self.fail(
                "CALC004",
                range,
                format!("cannot {word} {} and {}", lhs.type_name(), rhs.type_name()),
            )),
        }
    }

    fn divide_by_zero(&self, range: TextRange) -> Box<Diagnostic> {
        self.fail("CALC002", range, "division by zero")
    }

    pub(super) fn compare(
        &self,
        operator: &str,
        lhs: &Val,
        rhs: &Val,
        range: TextRange,
    ) -> Result<Val> {
        let order = match (lhs, rhs) {
            (Value::Int(_) | Value::Float(_), Value::Int(_) | Value::Float(_)) => {
                number(lhs).partial_cmp(&number(rhs))
            }
            (Value::Text(a), Value::Text(b)) => Some(a.cmp(b)),
            _ => None,
        };
        if operator == "==" {
            return Ok(Value::Bool(match order {
                Some(order) => order.is_eq(),
                None => lhs == rhs,
            }));
        }
        match order {
            Some(order) => Ok(Value::Bool(order.is_lt())),
            None => Err(self.fail(
                "CALC004",
                range,
                format!("cannot compare {} and {}", lhs.type_name(), rhs.type_name()),
            )),
        }
    }
}
