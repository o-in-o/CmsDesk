use super::Compiler;
use crate::language::parser::Parser;
use crate::language::{Op, SourceLine, text};

impl Compiler<'_> {
    pub(super) fn line(
        &mut self,
        raw: &str,
        loc: (usize, usize),
        file: &std::path::Path,
    ) -> Result<(), String> {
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
                    let path = file
                        .parent()
                        .unwrap_or_else(|| std::path::Path::new(""))
                        .join(v);
                    let source = self.loader.read(&path)?;
                    self.source(&source, &path)?;
                }
                "#MODULE" => {
                    let (path, source) = self.loader.module(v)?;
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
                    super::Label {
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
        let op = self.statement(&name, &mut p, loc, pc)?;
        p.finish()?;
        if let Some(op) = op {
            self.emit(loc, op);
        }
        Ok(())
    }

    fn statement(
        &mut self,
        name: &str,
        p: &mut Parser,
        loc: (usize, usize),
        pc: usize,
    ) -> Result<Option<Op>, String> {
        match name {
            "IF" | "WHILE" | "IF_PIXEL_IN" | "IF_PICTURE_IN" | "IF_KEYDOWN" => {
                self.conditional(name, p, loc, pc).map(Some)
            }
            "ELSE" => self.else_branch(pc).map(Some),
            "END_IF" => self.end_if().map(|()| None),
            "FOR" => self.for_loop(p, loc).map(Some),
            "END_CYC" => self.end_cycle(loc).map(Some),
            "BREAK" => self.break_loop(pc).map(Some),
            "SWITCH" => self.switch(p, loc).map(Some),
            "CASE" | "DEFAULT" => self.case(name, p, loc, pc),
            "END_SWITCH" => self.end_switch().map(|()| None),
            "GOTO" | "GOSUB" | "SETTHREAD" => self.jump(name, p, pc).map(Some),
            "SUB" | "THREAD" => self.declaration(name, p, loc, pc).map(Some),
            "END_SUB" => self.end_sub().map(Some),
            "END_THREAD" => self.end_thread().map(Some),
            _ => self.call_or_subroutine(name, p, pc).map(Some),
        }
    }

    pub(super) fn source_row(&mut self, file: usize) -> Option<&mut SourceLine> {
        (file == 0).then_some(())?;
        self.layout.as_mut()?.last_mut()
    }
}
