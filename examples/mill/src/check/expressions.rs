//! The type of each expression.

use langmeld::ast::{AstNode, StringPart};

use crate::syntax::{Call, Expr, Make};
use crate::types::Type;

use super::{Checker, text};

impl Checker<'_> {
    pub(super) fn optional(&mut self, expr: Option<Expr>) -> Type {
        expr.map_or(Type::Unknown, |expr| self.expression(&expr))
    }

    /// Checks an operand against the type its operator wants.
    fn operand(&mut self, expr: Option<Expr>, wanted: &Type) {
        if let Some(expr) = expr {
            let given = self.expression(&expr);
            self.expect(wanted, &given, expr.range());
        }
    }

    pub(super) fn expression(&mut self, expr: &Expr) -> Type {
        match expr {
            Expr::Number(_) => Type::Int,
            Expr::Quoted(quoted) => {
                // The holes of a text can hold a value of any type.
                let parts = crate::syntax::language().string_parts(quoted.syntax());
                for part in parts {
                    if let StringPart::Hole(node) = part
                        && let Some(hole) = Expr::cast(node)
                    {
                        self.expression(&hole);
                    }
                }
                Type::Text
            }
            Expr::True(_) | Expr::False(_) => Type::Bool,
            Expr::Variable(variable) => {
                let name = text(variable);
                self.names.get(&name).cloned().unwrap_or(Type::Unknown)
            }
            Expr::Group(group) => self.optional(group.inner()),
            Expr::ListValue(list) => {
                let mut element = Type::Unknown;
                for item in list.items() {
                    let given = self.expression(&item);
                    if element == Type::Unknown {
                        element = given;
                    } else {
                        self.expect(&element, &given, item.range());
                    }
                }
                Type::List(Box::new(element))
            }
            Expr::Make(make) => self.make(make),
            Expr::Negate(negate) => {
                self.operand(negate.operand(), &Type::Int);
                Type::Int
            }
            Expr::Not(not) => {
                self.operand(not.operand(), &Type::Bool);
                Type::Bool
            }
            Expr::Product(product) => {
                self.operand(product.lhs(), &Type::Int);
                self.operand(product.rhs(), &Type::Int);
                Type::Int
            }
            Expr::Sum(sum) => {
                let lhs = self.optional(sum.lhs());
                let adds = sum
                    .operator()
                    .is_some_and(|operator| operator.text() == "+");
                match lhs {
                    // `+` also joins texts and lists.
                    Type::Text | Type::List(_) if adds => {
                        self.operand(sum.rhs(), &lhs);
                        lhs
                    }
                    other => {
                        if let Some(left) = sum.lhs() {
                            self.expect(&Type::Int, &other, left.range());
                        }
                        self.operand(sum.rhs(), &Type::Int);
                        Type::Int
                    }
                }
            }
            Expr::Compare(compare) => {
                self.operand(compare.lhs(), &Type::Int);
                self.operand(compare.rhs(), &Type::Int);
                Type::Bool
            }
            Expr::Equal(equal) => {
                let lhs = self.optional(equal.lhs());
                self.operand(equal.rhs(), &lhs);
                Type::Bool
            }
            Expr::Both(both) => {
                self.operand(both.lhs(), &Type::Bool);
                self.operand(both.rhs(), &Type::Bool);
                Type::Bool
            }
            Expr::Either(either) => {
                self.operand(either.lhs(), &Type::Bool);
                self.operand(either.rhs(), &Type::Bool);
                Type::Bool
            }
            Expr::Call(call) => self.call(call),
            Expr::Index(index) => {
                let list = self.optional(index.operand());
                self.operand(index.index(), &Type::Int);
                match list {
                    Type::List(element) => *element,
                    other => {
                        if let Some(operand) = index.operand() {
                            self.expect(
                                &Type::List(Box::new(Type::Unknown)),
                                &other,
                                operand.range(),
                            );
                        }
                        Type::Unknown
                    }
                }
            }
            Expr::Member(member) => {
                let owner = self.optional(member.operand());
                let Some(name) = member.member() else {
                    return Type::Unknown;
                };
                let field = text(&name);
                let found = match &owner {
                    Type::Record(record) => self
                        .declared
                        .records
                        .get(record)
                        .and_then(|record| record.field(&field))
                        .cloned(),
                    Type::Unknown => return Type::Unknown,
                    _ => None,
                };
                found.unwrap_or_else(|| {
                    let message = format!("{owner} has no field `{field}`");
                    self.error("MILL002", name.range(), message);
                    Type::Unknown
                })
            }
        }
    }

    fn make(&mut self, make: &Make) -> Type {
        let Some(name) = make.r#type() else {
            return Type::Unknown;
        };
        let record_name = text(&name);
        let declared = self.declared;
        let record = declared.records.get(&record_name);
        let mut given_fields = Vec::new();
        for field in make.fields() {
            let given = self.optional(field.value());
            let (Some(record), Some(field_name)) = (record, field.name()) else {
                continue;
            };
            let written = text(&field_name);
            match record.field(&written) {
                _ if given_fields.contains(&written) => {
                    let message = format!("`{written}` is given twice");
                    self.error("MILL002", field_name.range(), message);
                }
                Some(wanted) => {
                    if let Some(value) = field.value() {
                        self.expect(wanted, &given, value.range());
                    }
                }
                None => {
                    let message = format!("{record_name} has no field `{written}`");
                    self.error("MILL002", field_name.range(), message);
                }
            }
            given_fields.push(written);
        }
        let Some(record) = record else {
            return Type::Unknown;
        };
        for (field, _) in &record.fields {
            if !given_fields.contains(field) {
                let message = format!("the field `{field}` is missing");
                self.error("MILL002", name.range(), message);
            }
        }
        Type::Record(record_name)
    }

    fn call(&mut self, call: &Call) -> Type {
        let args: Vec<(Expr, Type)> = call
            .args()
            .map(|arg| {
                let ty = self.expression(&arg);
                (arg, ty)
            })
            .collect();
        let Some(Expr::Variable(callee)) = call.operand() else {
            if let Some(operand) = call.operand() {
                self.error("MILL004", operand.range(), "only a function can be called");
            }
            return Type::Unknown;
        };
        let name = text(&callee);
        let declared = self.declared;
        let (wanted, result): (Vec<Type>, Type) = match declared.functions.get(&name) {
            Some(signature) => (
                signature.params.iter().map(|(_, ty)| ty.clone()).collect(),
                signature.result.clone(),
            ),
            None if name == "print" => (vec![Type::Unknown], Type::Nothing),
            None if name == "len" => {
                if let [(arg, given)] = args.as_slice()
                    && !matches!(given, Type::Text | Type::List(_) | Type::Unknown)
                {
                    let message = format!("`len` takes a text or a list, found {given}");
                    self.error("MILL001", arg.range(), message);
                }
                (vec![Type::Unknown], Type::Int)
            }
            None => {
                if self.names.get(&name).is_some() {
                    let message = format!("`{name}` is not a function");
                    self.error("MILL004", callee.range(), message);
                }
                return Type::Unknown;
            }
        };
        if wanted.len() != args.len() {
            let message = format!(
                "`{name}` takes {} arguments but was given {}",
                wanted.len(),
                args.len()
            );
            self.error("MILL003", call.range(), message);
        }
        for (wanted, (arg, given)) in wanted.iter().zip(&args) {
            self.expect(wanted, given, arg.range());
        }
        result
    }
}
