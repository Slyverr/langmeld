//! The instructions programs are lowered to. Each knows where it was written, so that a
//! problem while running can point there.

pub mod lower;

use std::collections::BTreeMap;
use std::fmt::Write as _;

use langmeld::kit::source_map::Origin;

/// What an instruction does. Instructions work on a stack of values.
#[derive(Clone, Debug, PartialEq)]
pub enum Op {
    /// Push a number.
    Int(i64),
    /// Push a text.
    Text(String),
    /// Push `true` or `false`.
    Bool(bool),
    /// Push what a name holds.
    Load(String),
    /// Pop a value into a new name.
    Define(String),
    /// Pop a value into a name that exists.
    Store(String),
    /// Pop and forget.
    Drop,
    /// Pop so many values and push the list of them.
    List(usize),
    /// Pop a value for each field and push the record of them.
    Record(String, Vec<String>),
    /// Pop values and push them joined as one text.
    Join(usize),
    /// Negate a number.
    Negate,
    /// Turn `true` into `false` and back.
    Not,
    /// Pop two values and push what the operator gives.
    Binary(String),
    /// Pop an index and a list, push the element.
    Index,
    /// Pop a record, push a field.
    Field(String),
    /// Pop the arguments and call a function.
    Call(String, usize),
    /// Go to an instruction.
    Jump(usize),
    /// Pop, and go to an instruction if it was `false`.
    JumpIfFalse(usize),
    /// Keep the value on top, and go to an instruction if it is `false`.
    JumpIfFalseKeep(usize),
    /// Keep the value on top, and go to an instruction if it is `true`.
    JumpIfTrueKeep(usize),
    /// Open a scope of names.
    Enter,
    /// Close it.
    Leave,
    /// Pop the result and end the function.
    Return,
}

/// An instruction and where it was written.
#[derive(Clone, Debug)]
pub struct Instruction {
    /// What it does.
    pub op: Op,
    /// Where it was written.
    pub origin: Origin,
}

/// A function.
#[derive(Clone, Debug, Default)]
pub struct Function {
    /// The names of the parameters.
    pub params: Vec<String>,
    /// Its instructions.
    pub code: Vec<Instruction>,
}

/// A whole program.
#[derive(Clone, Debug, Default)]
pub struct Program {
    /// The functions of every file, by name.
    pub functions: BTreeMap<String, Function>,
    /// The statements outside functions, of the used files first.
    pub main: Function,
}

impl Program {
    /// The instructions as text, which `test --stage ir` compares.
    pub fn listing(&self) -> String {
        let mut out = String::new();
        let main = [("main", &self.main)];
        let functions = self
            .functions
            .iter()
            .map(|(name, function)| (name.as_str(), function));
        for (name, function) in functions.chain(main) {
            let _ = writeln!(out, "{name}({}):", function.params.join(", "));
            for (place, instruction) in function.code.iter().enumerate() {
                let _ = writeln!(out, "  {place:3}  {:?}", instruction.op);
            }
        }
        out
    }
}
