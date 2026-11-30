use super::{Compiler, Pending};
use crate::language::{Op, ReferenceKind, SourceReference, text};

impl Compiler<'_> {
    pub(super) fn resolve(&mut self) -> Result<(), String> {
        for (pc, kind) in std::mem::take(&mut self.pending) {
            let ins = &mut self.script.code[pc];
            let loc = || format!("{}({})", self.script.files[ins.file].display(), ins.line);
            let source = (ins.file, ins.line);
            let reference = match (&mut ins.op, kind) {
                (Op::Jump(target), Pending::Label(name, scope)) => {
                    let label = self
                        .labels
                        .get(&name)
                        .filter(|entry| entry.scope == scope)
                        .ok_or_else(|| {
                            format!("{}: {}", loc(), text::UNAVAILABLE_LABEL.with(&name))
                        })?;
                    *target = label.pc;
                    (ReferenceKind::Jump, name, label.source)
                }
                (Op::Sub(target, args), Pending::Sub(scope, name)) => {
                    let key = (scope, name);
                    *target = *self
                        .subs
                        .get(&key)
                        .filter(|&&i| self.script.subs[i].params.len() == args.len())
                        .ok_or_else(|| {
                            format!("{}: {}", loc(), text::INVALID_COMMAND.with(&key.1))
                        })?;
                    let definition_pc = self.script.subs[*target].start - 1;
                    let definition = &self.script.code[definition_pc];
                    (
                        ReferenceKind::Subroutine,
                        key.1,
                        (definition.file, definition.line),
                    )
                }
                (Op::Thread(target, _), Pending::Thread(name)) => {
                    *target = *self.threads.get(&name).ok_or_else(|| {
                        format!("{}: {}", loc(), text::UNKNOWN_THREAD.with(&name))
                    })?;
                    let definition_pc = self.script.threads[*target].start - 1;
                    let definition = &self.script.code[definition_pc];
                    (
                        ReferenceKind::Thread,
                        name,
                        (definition.file, definition.line),
                    )
                }
                _ => unreachable!("compiler resolution"),
            };
            if source.0 == 0
                && let Some(layout) = &mut self.layout
            {
                let (kind, name, (file, line)) = reference;
                layout[source.1 - 1].reference = Some(SourceReference {
                    kind,
                    name,
                    line,
                    file: (file != 0).then(|| self.script.files[file].clone()),
                });
            }
        }
        Ok(())
    }
}
