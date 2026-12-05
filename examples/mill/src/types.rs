//! The types of Mill, and what is known about declarations.

use std::collections::BTreeMap;
use std::fmt;

use langmeld::kit::source_map::Origin;

/// The type of a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    /// A whole number.
    Int,
    /// Text.
    Text,
    /// `true` or `false`.
    Bool,
    /// No value, which is what a function without `->` gives.
    Nothing,
    /// A list of values of one type.
    List(Box<Type>),
    /// A record, by name.
    Record(String),
    /// Not known, because of a problem that is reported already. It fits everything, so
    /// that one mistake is not reported twice.
    Unknown,
}

impl Type {
    /// Whether a value of type `other` can be used where this type is wanted.
    pub fn accepts(&self, other: &Type) -> bool {
        match (self, other) {
            (Type::Unknown, _) | (_, Type::Unknown) => true,
            (Type::List(wanted), Type::List(given)) => wanted.accepts(given),
            _ => self == other,
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Int => f.write_str("Int"),
            Type::Text => f.write_str("Text"),
            Type::Bool => f.write_str("Bool"),
            Type::Nothing => f.write_str("Nothing"),
            Type::List(element) => write!(f, "[{element}]"),
            Type::Record(name) => f.write_str(name),
            Type::Unknown => f.write_str("?"),
        }
    }
}

/// A declared record.
#[derive(Clone, Debug)]
pub struct Record {
    /// The fields, in the order written.
    pub fields: Vec<(String, Type)>,
    /// Where it is declared.
    pub origin: Origin,
}

impl Record {
    /// The type of the field called `name`.
    pub fn field(&self, name: &str) -> Option<&Type> {
        self.fields
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, ty)| ty)
    }
}

/// A declared function.
#[derive(Clone, Debug)]
pub struct Signature {
    /// The parameters.
    pub params: Vec<(String, Type)>,
    /// What it gives.
    pub result: Type,
}

/// Everything declared in a program.
#[derive(Clone, Debug, Default)]
pub struct Declarations {
    /// Records by name.
    pub records: BTreeMap<String, Record>,
    /// Functions by name.
    pub functions: BTreeMap<String, Signature>,
}
