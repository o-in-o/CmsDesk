use super::{Binary, Expr, Node, Result, Script, Slot, Value, finite};
use crate::localization::text;

pub(super) struct Parser {
    pub(super) tokens: Vec<String>,
    pos: usize,
}
impl Parser {
    pub(super) fn new(line: &str) -> Result<Self> {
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
    pub(super) fn peek(&self) -> &str {
        self.tokens.get(self.pos).map_or("", String::as_str)
    }
    pub(super) fn eat(&mut self, s: &str) -> bool {
        if self.peek() == s {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    pub(super) fn need(&mut self, s: &str) -> Result<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(text::EXPECTED_TOKEN.with(s))
        }
    }
    pub(super) fn take(&mut self) -> Result<String> {
        if self.pos >= self.tokens.len() {
            return Err(text::UNEXPECTED_END.get().into());
        }
        let value = std::mem::take(&mut self.tokens[self.pos]);
        self.pos += 1;
        Ok(value)
    }
    pub(super) fn finish(&self) -> Result<()> {
        if self.peek().is_empty() {
            Ok(())
        } else {
            Err(text::UNEXPECTED_TOKEN.with(self.peek()))
        }
    }
    pub(super) fn name(&mut self) -> Result<String> {
        let s = self.take()?;
        if s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') && !s.contains('.') {
            Ok(s)
        } else {
            Err(text::EXPECTED_NAME.get().into())
        }
    }
    pub(super) fn variable(&mut self, script: &mut Script) -> Result<Slot> {
        let s = self.take()?;
        if s.starts_with('$') && s.len() > 1 && !s.contains('.') {
            Ok(script.slot(s))
        } else {
            Err(text::EXPECTED_VARIABLE.get().into())
        }
    }
    pub(super) fn args(&mut self, script: &mut Script, depth: u8) -> Result<Vec<Expr>> {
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
    pub(super) fn expression(&mut self, script: &mut Script, depth: u8, min: u8) -> Result<Expr> {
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
