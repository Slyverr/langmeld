//! From checked trees to instructions.

use langmeld::ast::AstNode;
use langmeld::bind::Project;
use langmeld::kit::literal;
use langmeld::kit::source_map::Origin;
use langmeld::{Diagnostic, FileId, TextRange};

use crate::check::{outermost, text};
use crate::load;
use crate::syntax::{Block, ElseBranch, Expr, FnDecl, If, Item, Quoted, Statement};

use super::{Function, Instruction, Op, Program};

struct Lowering {
    file: FileId,
    code: Vec<Instruction>,
    problems: Vec<Diagnostic>,
}

/// Lowers a program that has no problems, files in the order they run in.
pub fn program(project: &Project<'_>, root: FileId) -> Result<Program, Vec<Diagnostic>> {
    let mut program = Program::default();
    let mut problems = Vec::new();
    let mut main = Vec::new();
    for id in load::order(project, root) {
        let Some(tree) = load::tree(project, id) else {
            continue;
        };
        let mut lowering = Lowering {
            file: id,
            code: Vec::new(),
            problems: Vec::new(),
        };
        for item in tree.items() {
            if let Item::FnDecl(decl) = &item {
                let outer = std::mem::take(&mut lowering.code);
                if let Some(name) = decl.name() {
                    let function = lowering.function(decl);
                    program.functions.insert(text(&name), function);
                }
                lowering.code = outer;
            } else {
                lowering.item(item);
            }
        }
        main.append(&mut lowering.code);
        problems.append(&mut lowering.problems);
    }
    program.main.code = main;
    if problems.is_empty() {
        Ok(program)
    } else {
        Err(problems)
    }
}

impl Lowering {
    fn emit(&mut self, op: Op, range: TextRange) -> usize {
        let origin = Origin::new(self.file, range);
        self.code.push(Instruction { op, origin });
        self.code.len() - 1
    }

    /// Points the jump at `place` to the instruction that comes next.
    fn land(&mut self, place: usize) {
        let next = self.code.len();
        if let Some(instruction) = self.code.get_mut(place)
            && let Op::Jump(to)
            | Op::JumpIfFalse(to)
            | Op::JumpIfFalseKeep(to)
            | Op::JumpIfTrueKeep(to) = &mut instruction.op
        {
            *to = next;
        }
    }

    fn function(&mut self, decl: &FnDecl) -> Function {
        let params = decl
            .params()
            .filter_map(|param| param.name())
            .map(|name| text(&name))
            .collect();
        self.block(decl.body());
        Function {
            params,
            code: std::mem::take(&mut self.code),
        }
    }

    fn block(&mut self, block: Option<Block>) {
        let Some(block) = block else {
            return;
        };
        let range = block.range();
        self.emit(Op::Enter, range);
        for statement in block.statements() {
            self.statement(statement);
        }
        self.emit(Op::Leave, range);
    }

    fn statement(&mut self, statement: Statement) {
        if let Some(item) = Item::cast(statement.syntax().clone()) {
            self.item(item);
        }
    }

    fn item(&mut self, item: Item) {
        let range = item.syntax().text_range();
        match item {
            // Used files and functions are gathered by `program`.
            Item::Use(_) | Item::RecordDecl(_) | Item::FnDecl(_) => {}
            Item::Let(binding) => {
                self.optional(binding.value());
                if let Some(name) = binding.name() {
                    self.emit(Op::Define(text(&name)), range);
                }
            }
            Item::ExprStmt(statement) => match (statement.target(), statement.assignment()) {
                (Some(Expr::Variable(target)), Some(assignment)) => {
                    self.optional(assignment.value());
                    self.emit(Op::Store(text(&target)), range);
                }
                (target, _) => {
                    self.optional(target);
                    self.emit(Op::Drop, range);
                }
            },
            Item::If(branch) => self.branch(&branch),
            Item::While(repeat) => {
                let start = self.code.len();
                self.optional(repeat.condition());
                let out = self.emit(Op::JumpIfFalse(0), range);
                self.block(repeat.body());
                self.emit(Op::Jump(start), range);
                self.land(out);
            }
            Item::For(repeat) => {
                // The list and the place in it are kept in names no program can write.
                let (list, place) = (
                    format!("#list{}", self.code.len()),
                    format!("#place{}", self.code.len()),
                );
                self.emit(Op::Enter, range);
                self.optional(repeat.list());
                self.emit(Op::Define(list.clone()), range);
                self.emit(Op::Int(0), range);
                self.emit(Op::Define(place.clone()), range);
                let start = self.code.len();
                self.emit(Op::Load(place.clone()), range);
                self.emit(Op::Load(list.clone()), range);
                self.emit(Op::Call("len".to_owned(), 1), range);
                self.emit(Op::Binary("<".to_owned()), range);
                let out = self.emit(Op::JumpIfFalse(0), range);
                self.emit(Op::Enter, range);
                self.emit(Op::Load(list), range);
                self.emit(Op::Load(place.clone()), range);
                self.emit(Op::Index, range);
                if let Some(name) = repeat.name() {
                    self.emit(Op::Define(text(&name)), range);
                }
                self.block(repeat.body());
                self.emit(Op::Leave, range);
                self.emit(Op::Load(place.clone()), range);
                self.emit(Op::Int(1), range);
                self.emit(Op::Binary("+".to_owned()), range);
                self.emit(Op::Store(place), range);
                self.emit(Op::Jump(start), range);
                self.land(out);
                self.emit(Op::Leave, range);
            }
            Item::Return(statement) => {
                match statement.value() {
                    Some(value) => self.expression(&value),
                    None => {
                        self.emit(Op::List(0), range);
                    }
                }
                self.emit(Op::Return, range);
            }
        }
    }

    fn branch(&mut self, branch: &If) {
        let range = branch.range();
        self.optional(branch.condition());
        let otherwise = self.emit(Op::JumpIfFalse(0), range);
        self.block(branch.body());
        let end = self.emit(Op::Jump(0), range);
        self.land(otherwise);
        match branch.otherwise().and_then(|otherwise| otherwise.branch()) {
            Some(ElseBranch::If(next)) => self.branch(&next),
            Some(ElseBranch::Block(block)) => self.block(Some(block)),
            None => {}
        }
        self.land(end);
    }

    fn optional(&mut self, expr: Option<Expr>) {
        if let Some(expr) = expr {
            self.expression(&expr);
        }
    }

    fn expression(&mut self, expr: &Expr) {
        let range = expr.syntax().text_range();
        match expr {
            Expr::Number(number) => match literal::int::<i64>(&text(number)) {
                Ok(value) => {
                    self.emit(Op::Int(value), range);
                }
                Err(problem) => self
                    .problems
                    .push(problem.diagnostic(Origin::new(self.file, range))),
            },
            Expr::Quoted(quoted) => self.quoted(quoted),
            Expr::True(_) => {
                self.emit(Op::Bool(true), range);
            }
            Expr::False(_) => {
                self.emit(Op::Bool(false), range);
            }
            Expr::Variable(variable) => {
                self.emit(Op::Load(text(variable)), range);
            }
            Expr::Group(group) => self.optional(group.inner()),
            Expr::ListValue(list) => {
                let mut count = 0;
                for item in list.items() {
                    self.expression(&item);
                    count += 1;
                }
                self.emit(Op::List(count), range);
            }
            Expr::Make(make) => {
                let mut fields = Vec::new();
                for field in make.fields() {
                    self.optional(field.value());
                    fields.extend(field.name().map(|name| text(&name)));
                }
                if let Some(name) = make.r#type() {
                    self.emit(Op::Record(text(&name), fields), range);
                }
            }
            Expr::Negate(negate) => {
                self.optional(negate.operand());
                self.emit(Op::Negate, range);
            }
            Expr::Not(not) => {
                self.optional(not.operand());
                self.emit(Op::Not, range);
            }
            Expr::Product(it) => self.binary(it.lhs(), it.operator(), it.rhs(), range),
            Expr::Sum(it) => self.binary(it.lhs(), it.operator(), it.rhs(), range),
            Expr::Compare(it) => self.binary(it.lhs(), it.operator(), it.rhs(), range),
            Expr::Equal(it) => self.binary(it.lhs(), it.operator(), it.rhs(), range),
            // The right side is not worked out when the left one decides.
            Expr::Both(both) => {
                self.optional(both.lhs());
                let skip = self.emit(Op::JumpIfFalseKeep(0), range);
                self.emit(Op::Drop, range);
                self.optional(both.rhs());
                self.land(skip);
            }
            Expr::Either(either) => {
                self.optional(either.lhs());
                let skip = self.emit(Op::JumpIfTrueKeep(0), range);
                self.emit(Op::Drop, range);
                self.optional(either.rhs());
                self.land(skip);
            }
            Expr::Call(call) => {
                let mut count = 0;
                for arg in call.args() {
                    self.expression(&arg);
                    count += 1;
                }
                if let Some(callee) = call.operand() {
                    self.emit(Op::Call(text(&callee), count), range);
                }
            }
            Expr::Index(index) => {
                self.optional(index.operand());
                self.optional(index.index());
                self.emit(Op::Index, range);
            }
            Expr::Member(member) => {
                self.optional(member.operand());
                if let Some(name) = member.member() {
                    self.emit(Op::Field(text(&name)), range);
                }
            }
        }
    }

    fn binary(
        &mut self,
        lhs: Option<Expr>,
        operator: Option<langmeld::SyntaxToken>,
        rhs: Option<Expr>,
        range: TextRange,
    ) {
        self.optional(lhs);
        self.optional(rhs);
        if let Some(operator) = operator {
            self.emit(Op::Binary(operator.text().to_owned()), range);
        }
    }

    /// A text is its written parts and the values of its holes, joined.
    fn quoted(&mut self, quoted: &Quoted) {
        let range = quoted.range();
        let mut parts = 0;
        // The node of the string holds quotes, text and the expressions of the holes.
        let string = quoted.syntax().first_child();
        for child in string.iter().flat_map(|node| node.children_with_tokens()) {
            if let Some(node) = child.as_node() {
                if let Some(hole) = outermost(node.clone()) {
                    self.expression(&hole);
                    parts += 1;
                }
            } else if let Some(token) = child.as_token() {
                let written = token.text();
                if !matches!(written, "\"" | "{" | "}") && !written.is_empty() {
                    self.emit(Op::Text(unescape(written)), token.text_range());
                    parts += 1;
                }
            }
        }
        self.emit(Op::Join(parts), range);
    }
}

/// Text with its escapes read.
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
            Some(other) => text.push(other),
            None => text.push('\\'),
        }
    }
    text
}
