use super::{Block, BlockKind, Compiler};
use crate::language::parser::Parser;
use crate::language::{Expr, Node, Op, Value, text};

impl Compiler<'_> {
    pub(super) fn conditional(
        &mut self,
        name: &str,
        p: &mut Parser,
        loc: (usize, usize),
        pc: usize,
    ) -> Result<Op, String> {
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
                name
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
        Ok(Op::Branch(condition, 0))
    }

    pub(super) fn else_branch(&mut self, pc: usize) -> Result<Op, String> {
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
        Ok(Op::Jump(0))
    }

    pub(super) fn end_if(&mut self) -> Result<(), String> {
        let BlockKind::If { branch, .. } = self.pop()? else {
            return Err(text::UNEXPECTED_END_IF.get().into());
        };
        let pc = self.script.code.len();
        self.patch(branch, pc);
        Ok(())
    }

    pub(super) fn for_loop(&mut self, p: &mut Parser, loc: (usize, usize)) -> Result<Op, String> {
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
        Ok(Op::Branch(test, 0))
    }

    pub(super) fn end_cycle(&mut self, loc: (usize, usize)) -> Result<Op, String> {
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
        Ok(Op::Jump(start))
    }

    pub(super) fn break_loop(&mut self, pc: usize) -> Result<Op, String> {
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
        Ok(Op::Jump(0))
    }

    pub(super) fn switch(&mut self, p: &mut Parser, loc: (usize, usize)) -> Result<Op, String> {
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
        Ok(Op::Select(select, args.pop().unwrap()))
    }

    pub(super) fn case(
        &mut self,
        name: &str,
        p: &mut Parser,
        loc: (usize, usize),
        pc: usize,
    ) -> Result<Option<Op>, String> {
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
            return Ok(None);
        }
        let mut args = p.args(&mut self.script, 0)?;
        if args.len() != 1 {
            return Err(text::CASE_VALUE.get().into());
        }
        Ok(Some(Op::Case(select, args.pop().unwrap(), 0)))
    }

    pub(super) fn end_switch(&mut self) -> Result<(), String> {
        let pc = self.script.code.len();
        let BlockKind::Switch { pending, ends, .. } = self.pop()? else {
            return Err(text::UNEXPECTED_END_SWITCH.get().into());
        };
        for jump in ends.into_iter().chain(pending) {
            self.patch(jump, pc);
        }
        Ok(())
    }
}
