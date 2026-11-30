use super::{BlockKind, Compiler, Pending};
use crate::language::parser::Parser;
use crate::language::{Op, Sub, Thread, text};

impl Compiler<'_> {
    pub(super) fn jump(&mut self, name: &str, p: &mut Parser, pc: usize) -> Result<Op, String> {
        p.need("(")?;
        let name_arg = p.name()?;
        let op = match name {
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
        Ok(op)
    }

    pub(super) fn declaration(
        &mut self,
        name: &str,
        p: &mut Parser,
        loc: (usize, usize),
        pc: usize,
    ) -> Result<Op, String> {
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
        Ok(Op::Jump(0))
    }

    pub(super) fn end_sub(&mut self) -> Result<Op, String> {
        let pc = self.script.code.len();
        let BlockKind::Sub { guard } = self.pop()? else {
            return Err(text::UNEXPECTED_END_SUB.get().into());
        };
        self.patch(guard, pc + 1);
        Ok(Op::Return)
    }

    pub(super) fn end_thread(&mut self) -> Result<Op, String> {
        let pc = self.script.code.len();
        let BlockKind::Thread { guard, start } = self.pop()? else {
            return Err(text::UNEXPECTED_END_THREAD.get().into());
        };
        self.patch(guard, pc + 1);
        Ok(Op::Jump(start))
    }

    pub(super) fn call_or_subroutine(
        &mut self,
        name: &str,
        p: &mut Parser,
        pc: usize,
    ) -> Result<Op, String> {
        let args = p.args(&mut self.script, 0)?;
        if let Some(cmd) = crate::commands::lookup(name) {
            cmd.validate(&args, false)?;
            Ok(Op::Call(cmd, args))
        } else {
            self.pending
                .push((pc, Pending::Sub(self.subroutine_scope(), name.into())));
            Ok(Op::Sub(0, args))
        }
    }
}
