use super::source::{FileSources, SourceLoader};
use super::{Instruction, MAX_SOURCE, Op, Result, Script, Slot, SourceLine, text};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

mod control;
mod procedures;
mod resolve;
mod statements;

pub(super) enum BlockKind {
    If {
        branch: usize,
        alternative: bool,
    },
    Loop {
        start: usize,
        branch: usize,
        increment: Option<(Slot, super::Expr)>,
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

pub(super) struct Block {
    pub(super) kind: BlockKind,
    pub(super) id: usize,
    pub(super) source: (usize, usize),
}

pub(super) enum Pending {
    Label(String, usize),
    Sub(usize, String),
    Thread(String),
}

pub(super) struct Label {
    pub(super) pc: usize,
    pub(super) scope: usize,
    pub(super) source: (usize, usize),
}

pub(super) struct Compiler<'a> {
    pub(super) script: Script,
    pub(super) blocks: Vec<Block>,
    pub(super) serial: usize,
    pub(super) labels: HashMap<String, Label>,
    pub(super) subs: HashMap<(usize, String), usize>,
    pub(super) threads: HashMap<String, usize>,
    pub(super) pending: Vec<(usize, Pending)>,
    pub(super) includes: Vec<PathBuf>,
    pub(super) macros: Vec<(String, String)>,
    pub(super) total: usize,
    pub(super) layout: Option<Vec<SourceLine>>,
    pub(super) loader: &'a mut dyn SourceLoader,
}

impl Compiler<'_> {
    pub(super) fn emit(&mut self, source: (usize, usize), op: Op) -> usize {
        let pc = self.script.code.len();
        self.script.code.push(Instruction {
            op,
            file: source.0,
            line: source.1,
        });
        pc
    }

    pub(super) fn mark(&mut self, source: (usize, usize), kind: BlockKind) {
        self.serial += 1;
        self.blocks.push(Block {
            kind,
            id: self.serial,
            source,
        });
    }

    pub(super) fn pop(&mut self) -> Result<BlockKind> {
        self.blocks
            .pop()
            .map(|b| b.kind)
            .ok_or_else(|| text::BLOCK_MISMATCH.get().into())
    }

    pub(super) fn patch(&mut self, pc: usize, to: usize) {
        match &mut self.script.code[pc].op {
            Op::Branch(_, target) | Op::Jump(target) | Op::Case(_, _, target) => *target = to,
            _ => unreachable!("compiler patch target"),
        }
    }

    pub(super) fn scope(&self) -> usize {
        self.blocks.last().map_or(0, |b| b.id)
    }

    pub(super) fn subroutine_scope(&self) -> usize {
        self.blocks
            .iter()
            .rev()
            .find(|b| matches!(b.kind, BlockKind::Thread { .. }))
            .map_or(0, |b| b.id)
    }

    pub(super) fn source(&mut self, text: &str, file: &Path) -> Result<()> {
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
    let mut loader = FileSources;
    let mut c = Compiler {
        script: Script::default(),
        blocks: Vec::new(),
        serial: 0,
        labels: HashMap::new(),
        subs: HashMap::new(),
        threads: HashMap::new(),
        pending: Vec::new(),
        includes: Vec::new(),
        macros: Vec::new(),
        total: 0,
        layout,
        loader: &mut loader,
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
    c.resolve()?;
    Ok((c.script, c.layout))
}
