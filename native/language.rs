use crate::localization::text;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::fmt::{self, Display};
use std::path::{Path, PathBuf};
use std::sync::Arc;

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

pub fn read_text(path: &Path) -> Result<String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX_SOURCE as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if bytes.len() > MAX_SOURCE {
        return Err(text::FILE_SIZE.get().into());
    }
    if let Ok(s) = std::str::from_utf8(&bytes) {
        return Ok(s.trim_start_matches('\u{feff}').into());
    }
    crate::win::decode_1251(&bytes)
}

struct Parser {
    tokens: Vec<String>,
    pos: usize,
}
impl Parser {
    fn new(line: &str) -> Result<Self> {
        let bytes = line.as_bytes();
        let mut tokens = Vec::new();
        let mut i = 0;
        while i < bytes.len() {
            let c = bytes[i];
            if c.is_ascii_whitespace() {
                i += 1;
                continue;
            }
            if bytes.get(i..i + 2) == Some(b"//") {
                break;
            }
            let start = i;
            i += 1;
            if c == b'"' {
                while i < bytes.len() && bytes[i] != b'"' {
                    i += 1;
                }
                if i == bytes.len() {
                    return Err(text::UNCLOSED_QUOTE.get().into());
                }
                i += 1;
                tokens.push(line[start..i].into());
            } else if c.is_ascii_alphanumeric() || b"_$#.".contains(&c) {
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || b"_.".contains(&bytes[i]))
                {
                    i += 1;
                }
                tokens.push(line[start..i].to_ascii_uppercase());
            } else {
                if !c.is_ascii() {
                    return Err(text::IDENTIFIER_LETTERS.get().into());
                }
                if matches!(bytes.get(i), Some(b'=')) && b"<>=!".contains(&c)
                    || c == b'<' && bytes.get(i) == Some(&b'>')
                {
                    i += 1;
                }
                tokens.push(line[start..i].into());
            }
            if tokens.len() > 8192 {
                return Err(text::TOO_MANY_TOKENS.get().into());
            }
        }
        if tokens.last().is_some_and(|v| v == ";") {
            tokens.pop();
        }
        Ok(Self { tokens, pos: 0 })
    }
    fn peek(&self) -> &str {
        self.tokens.get(self.pos).map_or("", String::as_str)
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek() == s {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn need(&mut self, s: &str) -> Result<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(text::EXPECTED_TOKEN.with(s))
        }
    }
    fn take(&mut self) -> Result<String> {
        if self.pos >= self.tokens.len() {
            return Err(text::UNEXPECTED_END.get().into());
        }
        let value = std::mem::take(&mut self.tokens[self.pos]);
        self.pos += 1;
        Ok(value)
    }
    fn finish(&self) -> Result<()> {
        if self.peek().is_empty() {
            Ok(())
        } else {
            Err(text::UNEXPECTED_TOKEN.with(self.peek()))
        }
    }
    fn name(&mut self) -> Result<String> {
        let s = self.take()?;
        if s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && !s.contains('.') {
            Ok(s)
        } else {
            Err(text::EXPECTED_NAME.get().into())
        }
    }
    fn variable(&mut self, script: &mut Script) -> Result<Slot> {
        let s = self.take()?;
        if s.starts_with('$') && s.len() > 1 && !s.contains('.') {
            Ok(script.slot(s))
        } else {
            Err(text::EXPECTED_VARIABLE.get().into())
        }
    }
    fn args(&mut self, script: &mut Script, depth: u8) -> Result<Vec<Expr>> {
        let mut args = Vec::new();
        if !self.eat("(") || self.eat(")") {
            return Ok(args);
        }
        loop {
            args.push(self.expression(script, depth + 1, 1)?);
            if !self.eat(",") {
                break;
            }
        }
        self.need(")")?;
        Ok(args)
    }
    fn expression(&mut self, script: &mut Script, depth: u8, min: u8) -> Result<Expr> {
        if depth > 64 {
            return Err(text::EXPRESSION_DEPTH.get().into());
        }
        let word = self.take()?;
        let mut value = match word.as_str() {
            "(" => {
                let v = self.expression(script, depth + 1, 1)?;
                self.need(")")?;
                v
            }
            "-" | "+" => {
                let v = self.expression(script, depth + 1, 6)?;
                let height = v.height + 1;
                if word == "-" {
                    Expr::new(Node::Negate(Box::new(v)), height)?
                } else {
                    v
                }
            }
            _ if word.starts_with('"') => {
                Expr::literal(Value::text(word[1..word.len() - 1].into())?)
            }
            _ if word.starts_with('#') => Expr::literal(Value::Number(constant(&word)?)),
            _ if word.starts_with('$') && word.len() > 1 && !word.contains('.') => {
                let slot = script.slot(word);
                if self.eat("[") {
                    let i = self.expression(script, depth + 1, 1)?;
                    self.need("]")?;
                    let height = i.height + 1;
                    Expr::new(Node::Element(slot, Box::new(i)), height)?
                } else {
                    Expr::new(Node::Variable(slot), 1)?
                }
            }
            _ if word.starts_with("0X") => {
                let n = u64::from_str_radix(&word[2..], 16).map_err(|_| text::INVALID_HEX.get())?;
                Expr::literal(Value::Number(n as f64))
            }
            _ if word.starts_with(|c: char| c.is_ascii_digit() || c == '.') => {
                Expr::literal(Value::Number(finite(
                    word.parse().map_err(|_| text::INVALID_NUMBER.get())?,
                )?))
            }
            _ if self.peek() == "(" => {
                let args = self.args(script, depth)?;
                let cmd = crate::commands::lookup(&word)
                    .ok_or_else(|| text::UNKNOWN_FUNCTION.with(word))?;
                cmd.validate(&args, true)?;
                let height = args.iter().map(|e| e.height).max().unwrap_or(0) + 1;
                Expr::new(Node::Call(cmd, args), height)?
            }
            _ => return Err(text::UNKNOWN_EXPRESSION.with(word)),
        };
        while let Some((op, precedence)) = Binary::parse(self.peek()).filter(|(_, p)| *p >= min) {
            self.pos += 1;
            let right = self.expression(script, depth + 1, precedence + 1)?;
            let height = value.height.max(right.height) + 1;
            value = Expr::new(Node::Binary(op, Box::new(value), Box::new(right)), height)?;
        }
        Ok(value)
    }
}
fn constant(s: &str) -> Result<f64> {
    let key = &s[1..];
    if key.len() == 1 && key.as_bytes()[0].is_ascii_alphanumeric() {
        return Ok(key.as_bytes()[0] as f64);
    }
    if let Some(f) = key
        .strip_prefix('F')
        .and_then(|s| s.parse::<u8>().ok())
        .filter(|n| (1..=12).contains(n))
    {
        return Ok(f64::from(111 + f));
    }
    Ok(match key {
        "TRUE" => 1,
        "FALSE" => 0,
        "NULL" | "NIL" => -1,
        "BACKSPACE" => 8,
        "TAB" => 9,
        "ENTER" => 13,
        "SHIFT" => 16,
        "CTRL" => 17,
        "ALT" => 18,
        "PAUSE" => 19,
        "CAPSLOCK" => 20,
        "ESC" => 27,
        "SPACE" => 32,
        "PAGEUP" => 33,
        "PAGEDOWN" => 34,
        "END" => 35,
        "HOME" => 36,
        "LEFT" => 37,
        "UP" => 38,
        "RIGHT" => 39,
        "DOWN" => 40,
        "INSERT" => 45,
        "DELETE" => 46,
        "WIN" | "LWIN" => 91,
        "RWIN" => 92,
        "NUMLOCK" => 144,
        "SCROLLLOCK" => 145,
        "PRINTSCREEN" => 154,
        _ => return Err(text::UNKNOWN_CONSTANT.with(s)),
    } as f64)
}

enum BlockKind {
    If {
        branch: usize,
        alternative: bool,
    },
    Loop {
        start: usize,
        branch: usize,
        increment: Option<(Slot, Expr)>,
        breaks: Vec<usize>,
    },
    Switch {
        select: usize,
        pending: Option<usize>,
        ends: Vec<usize>,
        default: bool,
    },
    Sub {
        guard: usize,
    },
    Thread {
        guard: usize,
        start: usize,
    },
}
struct Block {
    kind: BlockKind,
    id: usize,
    source: (usize, usize),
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

enum Pending {
    Label(String, usize),
    Sub(usize, String),
    Thread(String),
}
struct Label {
    pc: usize,
    scope: usize,
    source: (usize, usize),
}
#[derive(Default)]
struct Compiler {
    script: Script,
    blocks: Vec<Block>,
    serial: usize,
    labels: HashMap<String, Label>,
    subs: HashMap<(usize, String), usize>,
    threads: HashMap<String, usize>,
    pending: Vec<(usize, Pending)>,
    includes: Vec<PathBuf>,
    macros: Vec<(String, String)>,
    total: usize,
    layout: Option<Vec<SourceLine>>,
}
impl Compiler {
    fn emit(&mut self, source: (usize, usize), op: Op) -> usize {
        let pc = self.script.code.len();
        self.script.code.push(Instruction {
            op,
            file: source.0,
            line: source.1,
        });
        pc
    }
    fn mark(&mut self, source: (usize, usize), kind: BlockKind) {
        self.serial += 1;
        self.blocks.push(Block {
            kind,
            id: self.serial,
            source,
        });
    }
    fn pop(&mut self) -> Result<BlockKind> {
        self.blocks
            .pop()
            .map(|b| b.kind)
            .ok_or_else(|| text::BLOCK_MISMATCH.get().into())
    }
    fn patch(&mut self, pc: usize, to: usize) {
        match &mut self.script.code[pc].op {
            Op::Branch(_, target) | Op::Jump(target) | Op::Case(_, _, target) => *target = to,
            _ => unreachable!("compiler patch target"),
        }
    }
    fn scope(&self) -> usize {
        self.blocks.last().map_or(0, |b| b.id)
    }
    fn subroutine_scope(&self) -> usize {
        self.blocks
            .iter()
            .rev()
            .find(|b| matches!(b.kind, BlockKind::Thread { .. }))
            .map_or(0, |b| b.id)
    }
    fn source(&mut self, text: &str, file: &Path) -> Result<()> {
        let canonical = file.canonicalize().unwrap_or_else(|_| file.to_owned());
        if self.includes.len() >= 32 || self.includes.contains(&canonical) {
            return Err(text::INCLUDE_DEPTH.get().into());
        }
        self.includes.push(canonical);
        let id = self.script.files.len();
        self.script.files.push(file.to_owned());
        let (text, _) = crate::flow_layout::split(text);
        for (index, raw) in text.lines().enumerate() {
            let line = index + 1;
            self.total += 1;
            if self.total > 100_000 || raw.len() > 65_536 {
                return Err(format!(
                    "{}({line}): {}",
                    file.display(),
                    text::SOURCE_LIMIT.get()
                ));
            }
            if id == 0
                && let Some(layout) = &mut self.layout
            {
                layout.push(SourceLine {
                    depth: self.blocks.len(),
                    ..SourceLine::default()
                });
            }
            self.line(raw, (id, line), file)
                .map_err(|e| format!("{}({line}): {e}", file.display()))?;
            if id == 0
                && let Some(row) = self.layout.as_mut().and_then(|l| l.last_mut())
            {
                row.next_depth = self.blocks.len();
            }
        }
        self.includes.pop();
        Ok(())
    }
    fn line(&mut self, raw: &str, loc: (usize, usize), file: &Path) -> Result<()> {
        let trimmed = raw.trim_start();
        if trimmed
            .get(..8)
            .is_some_and(|s| s.eq_ignore_ascii_case("#define "))
        {
            let (from, to) = trimmed[8..]
                .split_once(':')
                .ok_or(text::EXPECTED_DEFINE.get())?;
            if from.trim().is_empty() || self.macros.len() >= 128 {
                return Err(text::INVALID_SUBSTITUTION.get().into());
            }
            self.macros.push((from.trim().into(), to.trim().into()));
            if let Some(row) = self.source_row(loc.0) {
                row.name = "#DEFINE".into();
            }
            return Ok(());
        }
        let mut line = std::borrow::Cow::Borrowed(raw);
        for (from, to) in &self.macros {
            let matches = line.matches(from).count();
            if matches == 0 {
                continue;
            }
            if line.len() + matches * to.len().saturating_sub(from.len()) > 65_536 {
                return Err(text::SUBSTITUTION_LENGTH.get().into());
            }
            line = std::borrow::Cow::Owned(line.replace(from, to));
        }
        let mut p = Parser::new(&line)?;
        if let Some(row) = self.source_row(loc.0) {
            row.name = SourceLine::name(&p).into();
            row.rewritten = line != raw;
        }
        let pc = self.script.code.len();
        if p.peek().is_empty() {
            return Ok(());
        }
        if p.peek().starts_with('$') {
            let slot = p.variable(&mut self.script)?;
            let index = if p.eat("[") {
                let x = p.expression(&mut self.script, 0, 1)?;
                p.need("]")?;
                Some(x)
            } else {
                None
            };
            p.need("=")?;
            let value = p.expression(&mut self.script, 0, 1)?;
            self.emit(loc, Op::Assign(slot, index, value));
            return p.finish();
        }
        if p.peek().starts_with('#') {
            let name = p.take()?;
            if name == "#AUTORUN" {
                self.script.autorun = true;
                return p.finish();
            }
            let s = p.take()?;
            if !s.starts_with('"') {
                return Err(text::EXPECTED_STRING.get().into());
            }
            let v = &s[1..s.len() - 1];
            p.finish()?;
            match name.as_str() {
                "#NAME" => self.script.title = v.into(),
                "#LOGFILE" => self.script.logfile = Some(v.into()),
                "#INCLUDE" => {
                    let path = file.parent().unwrap_or_else(|| Path::new("")).join(v);
                    self.source(&read_text(&path)?, &path)?;
                }
                "#MODULE" => {
                    let (path, source) = crate::modules::load(v)?;
                    self.source(&source, &path)?;
                }
                _ => return Err(text::UNSUPPORTED_DIRECTIVE.with(name)),
            }
            return Ok(());
        }
        let name = p.name()?;
        if p.eat(":") {
            if self
                .labels
                .insert(
                    name.clone(),
                    Label {
                        pc,
                        scope: self.scope(),
                        source: loc,
                    },
                )
                .is_some()
            {
                return Err(text::DUPLICATE_LABEL.with(name));
            }
            return p.finish();
        }
        let op = match name.as_str() {
            "IF" | "WHILE" | "IF_PIXEL_IN" | "IF_PICTURE_IN" | "IF_KEYDOWN" => {
                let mut args = p.args(&mut self.script, 0)?;
                let condition = if name == "IF" || name == "WHILE" {
                    if args.len() != 1 {
                        return Err(text::ONE_CONDITION.get().into());
                    }
                    args.pop().unwrap()
                } else {
                    let cmd = crate::commands::lookup(if name == "IF_KEYDOWN" {
                        "ISKEYDOWN"
                    } else {
                        &name
                    })
                    .unwrap();
                    cmd.validate(&args, false)?;
                    let height = args.iter().map(|e| e.height).max().unwrap_or(0) + 1;
                    Expr::new(Node::Call(cmd, args), height)?
                };
                let block = if name == "WHILE" {
                    BlockKind::Loop {
                        start: pc,
                        branch: pc,
                        increment: None,
                        breaks: vec![],
                    }
                } else {
                    BlockKind::If {
                        branch: pc,
                        alternative: false,
                    }
                };
                self.mark(loc, block);
                Op::Branch(condition, 0)
            }
            "ELSE" => {
                let Some(Block {
                    kind:
                        BlockKind::If {
                            branch,
                            alternative: false,
                        },
                    ..
                }) = self.blocks.last()
                else {
                    return Err(text::UNEXPECTED_ELSE.get().into());
                };
                self.patch(*branch, pc + 1);
                self.blocks.last_mut().unwrap().kind = BlockKind::If {
                    branch: pc,
                    alternative: true,
                };
                Op::Jump(0)
            }
            "END_IF" => {
                let BlockKind::If { branch, .. } = self.pop()? else {
                    return Err(text::UNEXPECTED_END_IF.get().into());
                };
                self.patch(branch, pc);
                return p.finish();
            }
            "FOR" => {
                p.need("(")?;
                let slot = p.variable(&mut self.script)?;
                if p.eat("=") {
                    let v = p.expression(&mut self.script, 0, 1)?;
                    self.emit(loc, Op::Assign(slot, None, v));
                }
                p.need(",")?;
                let test = p.expression(&mut self.script, 0, 1)?;
                let step = if p.eat(",") {
                    p.expression(&mut self.script, 0, 1)?
                } else {
                    Expr::literal(Value::Number(1.0))
                };
                p.need(")")?;
                let start = self.script.code.len();
                self.mark(
                    loc,
                    BlockKind::Loop {
                        start,
                        branch: start,
                        increment: Some((slot, step)),
                        breaks: vec![],
                    },
                );
                Op::Branch(test, 0)
            }
            "END_CYC" => {
                let BlockKind::Loop {
                    start,
                    branch,
                    increment,
                    breaks,
                } = self.pop()?
                else {
                    return Err(text::UNEXPECTED_END_CYC.get().into());
                };
                if let Some((slot, step)) = increment {
                    self.emit(loc, Op::Inc(slot, step));
                }
                let end = self.script.code.len() + 1;
                self.patch(branch, end);
                for b in breaks {
                    self.patch(b, end);
                }
                Op::Jump(start)
            }
            "BREAK" => {
                let Some(b) = self.blocks.iter_mut().rev().find(|b| {
                    matches!(
                        b.kind,
                        BlockKind::Loop { .. } | BlockKind::Thread { .. } | BlockKind::Sub { .. }
                    )
                }) else {
                    return Err(text::BREAK_OUTSIDE_LOOP.get().into());
                };
                let BlockKind::Loop { breaks, .. } = &mut b.kind else {
                    return Err(text::BREAK_OUTSIDE_LOOP.get().into());
                };
                breaks.push(pc);
                Op::Jump(0)
            }
            "SWITCH" => {
                let mut args = p.args(&mut self.script, 0)?;
                if args.len() != 1 {
                    return Err(text::SWITCH_EXPRESSION.get().into());
                }
                let select = self.script.switches;
                self.script.switches += 1;
                self.mark(
                    loc,
                    BlockKind::Switch {
                        select,
                        pending: None,
                        ends: vec![],
                        default: false,
                    },
                );
                Op::Select(select, args.pop().unwrap())
            }
            "CASE" | "DEFAULT" => {
                let Some(Block {
                    kind:
                        BlockKind::Switch {
                            select,
                            pending,
                            default: false,
                            ..
                        },
                    ..
                }) = self.blocks.last()
                else {
                    return Err(text::CASE_OUTSIDE_SWITCH.get().into());
                };
                let (select, pending) = (*select, *pending);
                if let Some(prev) = pending {
                    self.emit(loc, Op::Jump(0));
                    self.patch(prev, pc + 1);
                } else if !matches!(self.script.code.last().map(|i|&i.op),Some(Op::Select(id,_)) if *id==select)
                {
                    return Err(text::EXPECTED_CASE.get().into());
                }
                let next = self.script.code.len();
                let BlockKind::Switch {
                    pending: slot,
                    ends,
                    default,
                    ..
                } = &mut self.blocks.last_mut().unwrap().kind
                else {
                    unreachable!()
                };
                if pending.is_some() {
                    ends.push(pc);
                }
                *default = name == "DEFAULT";
                *slot = (!*default).then_some(next);
                if *default {
                    return p.finish();
                }
                let mut args = p.args(&mut self.script, 0)?;
                if args.len() != 1 {
                    return Err(text::CASE_VALUE.get().into());
                }
                Op::Case(select, args.pop().unwrap(), 0)
            }
            "END_SWITCH" => {
                let BlockKind::Switch { pending, ends, .. } = self.pop()? else {
                    return Err(text::UNEXPECTED_END_SWITCH.get().into());
                };
                for jump in ends.into_iter().chain(pending) {
                    self.patch(jump, pc);
                }
                return p.finish();
            }
            "GOTO" | "GOSUB" | "SETTHREAD" => {
                p.need("(")?;
                let name_arg = p.name()?;
                let op = match name.as_str() {
                    "GOTO" => {
                        self.pending
                            .push((pc, Pending::Label(name_arg, self.scope())));
                        Op::Jump(0)
                    }
                    "GOSUB" => {
                        self.pending
                            .push((pc, Pending::Sub(self.subroutine_scope(), name_arg)));
                        Op::Sub(0, vec![])
                    }
                    _ => {
                        p.need(",")?;
                        self.pending.push((pc, Pending::Thread(name_arg)));
                        Op::Thread(0, p.expression(&mut self.script, 0, 1)?)
                    }
                };
                p.need(")")?;
                op
            }
            "SUB" | "THREAD" => {
                let in_thread = self
                    .blocks
                    .last()
                    .is_some_and(|block| matches!(block.kind, BlockKind::Thread { .. }));
                if !self.blocks.is_empty() && !(name == "SUB" && in_thread) {
                    return Err(text::DECLARATION_SCOPE.get().into());
                }
                p.need("(")?;
                let ident = p.name()?;
                if name == "SUB" {
                    let mut params = Vec::new();
                    while p.eat(",") {
                        let slot = p.variable(&mut self.script)?;
                        if params.contains(&slot) {
                            return Err(text::DUPLICATE_PARAMETER.get().into());
                        }
                        params.push(slot);
                    }
                    let key = (self.subroutine_scope(), ident);
                    if self.subs.insert(key, self.script.subs.len()).is_some() {
                        return Err(text::DUPLICATE_SUBROUTINE.get().into());
                    }
                    self.script.subs.push(Sub {
                        start: pc + 1,
                        params,
                    });
                    self.mark(loc, BlockKind::Sub { guard: pc });
                } else {
                    let active = if p.eat(",") {
                        match p.take()?.as_str() {
                            "0" => false,
                            "1" => true,
                            _ => return Err(text::EXPECTED_ZERO_OR_ONE.get().into()),
                        }
                    } else {
                        true
                    };
                    if self.threads.len() >= 64
                        || self
                            .threads
                            .insert(ident, self.script.threads.len())
                            .is_some()
                    {
                        return Err(text::THREAD_LIMIT.get().into());
                    }
                    self.script.threads.push(Thread {
                        start: pc + 1,
                        active,
                    });
                    self.mark(
                        loc,
                        BlockKind::Thread {
                            guard: pc,
                            start: pc + 1,
                        },
                    );
                }
                p.need(")")?;
                Op::Jump(0)
            }
            "END_SUB" => {
                let BlockKind::Sub { guard } = self.pop()? else {
                    return Err(text::UNEXPECTED_END_SUB.get().into());
                };
                self.patch(guard, pc + 1);
                Op::Return
            }
            "END_THREAD" => {
                let BlockKind::Thread { guard, start } = self.pop()? else {
                    return Err(text::UNEXPECTED_END_THREAD.get().into());
                };
                self.patch(guard, pc + 1);
                Op::Jump(start)
            }
            _ => {
                let args = p.args(&mut self.script, 0)?;
                if let Some(cmd) = crate::commands::lookup(&name) {
                    cmd.validate(&args, false)?;
                    Op::Call(cmd, args)
                } else {
                    self.pending
                        .push((pc, Pending::Sub(self.subroutine_scope(), name)));
                    Op::Sub(0, args)
                }
            }
        };
        p.finish()?;
        self.emit(loc, op);
        Ok(())
    }

    fn source_row(&mut self, file: usize) -> Option<&mut SourceLine> {
        (file == 0).then_some(())?;
        self.layout.as_mut()?.last_mut()
    }
}
pub fn compile(text: &str, path: &Path) -> Result<Script> {
    compile_source(text, path, None).map(|(script, _)| script)
}

pub fn source_layout(text: &str, path: &Path) -> Result<Vec<SourceLine>> {
    compile_source(text, path, Some(Vec::new())).map(|(_, layout)| layout.unwrap())
}

fn compile_source(
    text: &str,
    path: &Path,
    layout: Option<Vec<SourceLine>>,
) -> Result<(Script, Option<Vec<SourceLine>>)> {
    if text.len() > MAX_SOURCE {
        return Err(text::SCRIPT_TOO_LARGE.get().into());
    }
    let mut c = Compiler {
        layout,
        ..Compiler::default()
    };
    c.source(text, path)?;
    if let Some(b) = c.blocks.last() {
        return Err(format!(
            "{}({}): {}",
            c.script.files[b.source.0].display(),
            b.source.1,
            text::UNCLOSED_BLOCK.get()
        ));
    }
    for (pc, kind) in c.pending {
        let ins = &mut c.script.code[pc];
        let loc = || format!("{}({})", c.script.files[ins.file].display(), ins.line);
        let source = (ins.file, ins.line);
        let reference = match (&mut ins.op, kind) {
            (Op::Jump(target), Pending::Label(name, scope)) => {
                let label = c
                    .labels
                    .get(&name)
                    .filter(|entry| entry.scope == scope)
                    .ok_or_else(|| format!("{}: {}", loc(), text::UNAVAILABLE_LABEL.with(&name)))?;
                *target = label.pc;
                (ReferenceKind::Jump, name, label.source)
            }
            (Op::Sub(target, args), Pending::Sub(scope, name)) => {
                let key = (scope, name);
                *target = *c
                    .subs
                    .get(&key)
                    .filter(|&&i| c.script.subs[i].params.len() == args.len())
                    .ok_or_else(|| format!("{}: {}", loc(), text::INVALID_COMMAND.with(&key.1)))?;
                let definition_pc = c.script.subs[*target].start - 1;
                let definition = &c.script.code[definition_pc];
                (
                    ReferenceKind::Subroutine,
                    key.1,
                    (definition.file, definition.line),
                )
            }
            (Op::Thread(target, _), Pending::Thread(name)) => {
                *target = *c
                    .threads
                    .get(&name)
                    .ok_or_else(|| format!("{}: {}", loc(), text::UNKNOWN_THREAD.with(&name)))?;
                let definition_pc = c.script.threads[*target].start - 1;
                let definition = &c.script.code[definition_pc];
                (
                    ReferenceKind::Thread,
                    name,
                    (definition.file, definition.line),
                )
            }
            _ => unreachable!("compiler resolution"),
        };
        if source.0 == 0
            && let Some(layout) = &mut c.layout
        {
            let (kind, name, (file, line)) = reference;
            layout[source.1 - 1].reference = Some(SourceReference {
                kind,
                name,
                line,
                file: (file != 0).then(|| c.script.files[file].clone()),
            });
        }
    }
    Ok((c.script, c.layout))
}
