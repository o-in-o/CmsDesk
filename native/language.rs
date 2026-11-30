use crate::localization::text;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt::{self, Display};
use std::path::PathBuf;
use std::sync::Arc;

mod compiler;
mod parser;
mod source;
pub use compiler::{compile, source_layout};
use parser::Parser;
pub use source::read_text;

pub type Result<T> = std::result::Result<T, String>;
pub const MAX_SOURCE: usize = 4 * 1024 * 1024;
pub const MAX_ARRAY: usize = 1_000_000;
pub const MAX_TEXT: usize = 1_048_576;

#[derive(Clone, Debug)]
pub enum Value {
    Number(f64),
    Text(Arc<str>),
}
impl Default for Value {
    fn default() -> Self {
        Self::Number(0.0)
    }
}
impl Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(n) => n.fmt(f),
            Self::Text(s) => s.fmt(f),
        }
    }
}
impl Value {
    pub fn text(s: String) -> Result<Self> {
        if s.len() > MAX_TEXT {
            return Err(text::STRING_TOO_LARGE.get().into());
        }
        Ok(Self::Text(s.into()))
    }
    pub fn number(&self) -> Result<f64> {
        match self {
            Self::Number(n) => Ok(*n),
            Self::Text(s) => finite(s.trim().parse().map_err(|_| text::EXPECTED_NUMBER.get())?),
        }
    }
    pub fn integer(&self) -> Result<i32> {
        let n = self.number()?.trunc();
        if !(i32::MIN as f64..=i32::MAX as f64).contains(&n) {
            return Err(text::INTEGER_RANGE.get().into());
        }
        Ok(n as i32)
    }
    pub fn truth(&self) -> Result<bool> {
        Ok(self.number()? != 0.0)
    }
    pub fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Number(l), Self::Number(r)) => l.partial_cmp(r).unwrap_or(Ordering::Equal),
            (Self::Text(l), Self::Text(r)) => l.cmp(r),
            _ => self.to_string().cmp(&other.to_string()),
        }
    }
}
pub fn finite(n: f64) -> Result<f64> {
    if n.is_finite() {
        Ok(n)
    } else {
        Err(text::NUMBER_RANGE.get().into())
    }
}
pub fn flag(b: bool) -> Value {
    Value::Number(i32::from(b) as f64)
}

#[derive(Clone, Copy, Debug)]
enum Binary {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
    Xor,
}
impl Binary {
    fn parse(s: &str) -> Option<(Self, u8)> {
        use Binary::*;
        Some(match s {
            "OR" | "|" => (Or, 1),
            "XOR" | "^" => (Xor, 1),
            "AND" | "&" => (And, 2),
            "=" | "==" => (Eq, 3),
            "!=" | "!" | "<>" => (Ne, 3),
            "<" => (Lt, 3),
            "<=" => (Le, 3),
            ">" => (Gt, 3),
            ">=" => (Ge, 3),
            "+" => (Add, 4),
            "-" => (Sub, 4),
            "*" => (Mul, 5),
            "/" => (Div, 5),
            "%" => (Mod, 5),
            _ => return None,
        })
    }
    fn apply(self, l: Value, r: Value) -> Result<Value> {
        use Binary::*;
        let n = match self {
            Add if matches!(l, Value::Text(_)) || matches!(r, Value::Text(_)) => {
                return Value::text(format!("{l}{r}"));
            }
            Add => l.number()? + r.number()?,
            Sub => l.number()? - r.number()?,
            Mul => l.number()? * r.number()?,
            Div => l.number()? / r.number()?,
            Mod => l.number()? % r.number()?,
            Eq => return Ok(flag(l.compare(&r).is_eq())),
            Ne => return Ok(flag(!l.compare(&r).is_eq())),
            Lt => return Ok(flag(l.compare(&r).is_lt())),
            Le => return Ok(flag(!l.compare(&r).is_gt())),
            Gt => return Ok(flag(l.compare(&r).is_gt())),
            Ge => return Ok(flag(!l.compare(&r).is_lt())),
            And => return Ok(flag(l.truth()? && r.truth()?)),
            Or => return Ok(flag(l.truth()? || r.truth()?)),
            Xor => return Ok(flag(l.truth()? ^ r.truth()?)),
        };
        Ok(Value::Number(finite(n)?))
    }
}

pub type Slot = usize;
#[derive(Debug)]
pub struct Expr {
    node: Node,
    height: u8,
}
#[derive(Debug)]
enum Node {
    Literal(Value),
    Variable(Slot),
    Element(Slot, Box<Expr>),
    Negate(Box<Expr>),
    Binary(Binary, Box<Expr>, Box<Expr>),
    Call(&'static crate::commands::Command, Vec<Expr>),
}
impl Expr {
    fn new(node: Node, height: u8) -> Result<Self> {
        if height > 64 {
            return Err(text::EXPRESSION_DEPTH.get().into());
        }
        Ok(Self { node, height })
    }
    fn literal(v: Value) -> Self {
        Self {
            node: Node::Literal(v),
            height: 1,
        }
    }
    pub fn slot(&self) -> Result<Slot> {
        if let Node::Variable(v) = self.node {
            Ok(v)
        } else {
            Err(text::EXPECTED_VARIABLE_NAME.get().into())
        }
    }
    pub fn eval<H: crate::vm::Host>(&self, vm: &mut crate::vm::Vm<'_, H>) -> Result<Value> {
        match &self.node {
            Node::Literal(v) => Ok(v.clone()),
            Node::Variable(v) => vm.get(*v),
            Node::Element(v, index) => {
                let i = index.eval(vm)?.integer()?;
                if i < 0 {
                    return Err(text::NEGATIVE_INDEX.get().into());
                }
                Ok(vm.array_get(*v, i as usize))
            }
            Node::Negate(x) => Ok(Value::Number(-x.eval(vm)?.number()?)),
            Node::Binary(op, l, r) => op.apply(l.eval(vm)?, r.eval(vm)?),
            Node::Call(command, args) => crate::commands::invoke(command, args, vm),
        }
    }
}

#[derive(Debug)]
pub enum Op {
    Assign(Slot, Option<Expr>, Expr),
    Branch(Expr, usize),
    Jump(usize),
    Inc(Slot, Expr),
    Call(&'static crate::commands::Command, Vec<Expr>),
    Sub(usize, Vec<Expr>),
    Return,
    Thread(usize, Expr),
    Select(usize, Expr),
    Case(usize, Expr, usize),
}
#[derive(Debug)]
pub struct Instruction {
    pub op: Op,
    pub file: usize,
    pub line: usize,
}
#[derive(Debug)]
pub struct Sub {
    pub start: usize,
    pub params: Vec<Slot>,
}
#[derive(Debug)]
pub struct Thread {
    pub start: usize,
    pub active: bool,
}
#[derive(Default, Debug)]
pub struct Script {
    pub code: Vec<Instruction>,
    pub files: Vec<PathBuf>,
    pub slots: Vec<String>,
    pub index: HashMap<String, Slot>,
    pub subs: Vec<Sub>,
    pub threads: Vec<Thread>,
    pub switches: usize,
    pub title: String,
    pub logfile: Option<String>,
    pub autorun: bool,
}
impl Script {
    fn slot(&mut self, name: String) -> Slot {
        if let Some(&i) = self.index.get(&name) {
            return i;
        }
        let id = self.slots.len();
        self.slots.push(name.clone());
        self.index.insert(name, id);
        id
    }
}

#[derive(Default)]
pub struct SourceLine {
    pub name: String,
    pub depth: usize,
    pub next_depth: usize,
    pub rewritten: bool,
    pub reference: Option<SourceReference>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReferenceKind {
    Subroutine,
    Jump,
    Thread,
}

#[derive(Clone)]
pub struct SourceReference {
    pub kind: ReferenceKind,
    pub name: String,
    pub line: usize,
    pub file: Option<PathBuf>,
}

impl SourceLine {
    pub const EXPRESSION: &str = "<expression>";
    pub const LABEL: &str = "<label>";

    fn name(p: &Parser) -> &str {
        match p.peek() {
            name if name.starts_with('$') => Self::EXPRESSION,
            _ if p.tokens.get(1).is_some_and(|token| token == ":") => Self::LABEL,
            name => name,
        }
    }

    pub fn draft(raw: &str, depth: usize) -> Self {
        let name = Parser::new(raw)
            .map(|p| Self::name(&p).to_owned())
            .unwrap_or_else(|_| Self::EXPRESSION.into());
        let next_depth = match name.as_str() {
            "IF" | "IF_KEYDOWN" | "IF_PICTURE_IN" | "IF_PIXEL_IN" | "SWITCH" | "FOR" | "WHILE"
            | "SUB" | "THREAD" => depth + 1,
            "END_IF" | "END_SWITCH" | "END_CYC" | "END_SUB" | "END_THREAD" => {
                depth.saturating_sub(1)
            }
            _ => depth,
        };
        Self {
            name,
            depth,
            next_depth,
            rewritten: false,
            reference: None,
        }
    }
}
