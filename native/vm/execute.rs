use super::*;
use crate::language::Op;
use crate::localization::text;

impl<H: Host> Vm<'_, H> {
    pub(super) fn execute(&mut self, op: &Op) -> Result<()> {
        let i = self.current;
        match op {
            Op::Assign(slot, index, value) => {
                if let Some(index) = index {
                    let index = index.eval(self)?.integer()?;
                    let v = value.eval(self)?;
                    self.set_element(*slot, index, v)?;
                } else {
                    let v = value.eval(self)?;
                    self.assign(*slot, v);
                }
            }
            Op::Branch(expr, target) => {
                if !expr.eval(self)?.truth()? {
                    self.fibers[i].pc = *target;
                }
            }
            Op::Jump(target) => self.fibers[i].pc = *target,
            Op::Inc(slot, expr) => {
                let n = self.get(*slot)?.number()? + expr.eval(self)?.number()?;
                self.assign(*slot, Value::Number(finite(n)?));
            }
            Op::Call(cmd, args) => {
                crate::commands::invoke(cmd, args, self)?;
            }
            Op::Sub(index, args) => {
                if self.fibers[i].frames.len() >= 128 {
                    return Err(text::CALL_DEPTH.get().into());
                }
                let sub = &self.script.subs[*index];
                let mut locals = Vec::with_capacity(args.len());
                for (slot, arg) in sub.params.iter().zip(args) {
                    locals.push((*slot, arg.eval(self)?));
                }
                let f = &mut self.fibers[i];
                let switches = std::mem::take(&mut f.switches);
                f.frames.push(Frame {
                    pc: f.pc,
                    locals,
                    switches,
                });
                f.pc = sub.start;
            }
            Op::Return => {
                let f = &mut self.fibers[i];
                let frame = f.frames.pop().ok_or(text::RETURN_WITHOUT_CALL.get())?;
                f.pc = frame.pc;
                f.switches = frame.switches;
            }
            Op::Thread(id, state) => {
                let state = state.eval(self)?.integer()?;
                if !(0..=2).contains(&state) {
                    return Err(text::THREAD_STATE.get().into());
                }
                if state == 2 {
                    self.fibers[*id + 1] = Fiber::new(self.script.threads[*id].start, false);
                } else {
                    self.fibers[*id + 1].active = state == 1;
                }
            }
            Op::Select(id, value) => {
                let v = value.eval(self)?;
                self.fibers[i].switches.insert(*id, v);
            }
            Op::Case(id, expr, target) => {
                let value = expr.eval(self)?;
                if self.fibers[i]
                    .switches
                    .get(id)
                    .is_none_or(|v| !v.compare(&value).is_eq())
                {
                    self.fibers[i].pc = *target;
                }
            }
        }
        Ok(())
    }
}
