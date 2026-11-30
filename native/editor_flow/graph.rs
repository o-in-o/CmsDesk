use super::BLOCK_PITCH;
use super::model::{Action, BlockTitle, Node};
use super::routes::{code_and_comment, outline};
use crate::flow_layout::{self, Placement};
use crate::language::{self, Result, SourceLine, SourceReference};
use crate::localization::text;
use crate::win::Point;
use std::rc::Rc;
#[derive(Clone)]
pub(crate) struct Graph {
    pub(super) nodes: Vec<Node>,
    pub(super) trailing: String,
    pub(super) locations: Vec<Option<Location>>,
}

#[derive(Clone, Copy)]
pub(super) struct Location {
    pub(super) node: usize,
    pub(super) step: usize,
}

impl Graph {
    pub(super) fn default_position(index: usize) -> Point {
        Point {
            x: 76,
            y: 22 + index as i32 * BLOCK_PITCH,
        }
    }

    pub(super) fn new() -> Self {
        Self {
            nodes: vec![Node::new(Action::Start, Self::default_position(0))],
            trailing: String::new(),
            locations: Vec::new(),
        }
    }
    pub(super) fn from_source(text: &str, path: &std::path::Path) -> Result<Self> {
        let (text, _) = flow_layout::split(text);
        let mut graph = Self::new();
        let mut previous = 0;
        let mut leading = String::new();
        let layout = language::source_layout(text, path)?;
        graph.locations.resize(layout.len() + 1, None);
        let lines: Vec<_> = text.lines().collect();
        let mut index = 0;
        while index < lines.len() {
            let start = index;
            let raw = lines[index];
            let line = &layout[index];
            let (code, comment) = code_and_comment(raw);
            index += 1;
            if line.name.is_empty() && code.is_empty() {
                leading.push_str(raw);
                leading.push_str("\r\n");
                continue;
            }
            // A title is safe to carry through without affecting the action sequence.
            if previous == 0 && line.name == "#NAME" {
                graph.nodes[0]
                    .leading
                    .push_str(&std::mem::take(&mut leading));
                graph.nodes[0].leading.push_str(raw);
                graph.nodes[0].leading.push_str("\r\n");
                continue;
            }
            while layout[index - 1].next_depth > line.depth && index < lines.len() {
                index += 1;
            }
            let block = &lines[start..index];
            let original = block.join("\r\n");
            let action = (block.len() == 1 && !line.rewritten)
                .then(|| Action::from_code(code))
                .flatten()
                .unwrap_or_else(|| {
                    Action::cms(
                        match line.name.as_str() {
                            SourceLine::EXPRESSION => BlockTitle::Localized(text::EXPRESSION),
                            SourceLine::LABEL => BlockTitle::Localized(text::FLOW_LABEL),
                            name => BlockTitle::Source(name.into()),
                        },
                        &original,
                    )
                });
            previous = graph.insert(Some(previous), action, Self::default_position(previous + 1));
            let node = &mut graph.nodes[previous];
            node.leading = std::mem::take(&mut leading);
            node.original = Some(original + "\r\n");
            let layout = &layout[start..index];
            node.set_outline(
                outline(block.iter().copied(), layout),
                layout,
                Some(start + 1),
            );
            Self::index_node(&mut graph.locations, previous, node, start + 1);
            if !matches!(node.action, Action::Cms { .. }) {
                node.comment = comment.into();
            }
        }
        graph.trailing = leading;
        Ok(graph)
    }
    pub(super) fn index_node(
        locations: &mut [Option<Location>],
        id: usize,
        node: &Node,
        line: usize,
    ) {
        locations[line] = Some(Location { node: id, step: 0 });
        for (i, row) in node.outline.iter().enumerate() {
            locations[line + row.source] = Some(Location {
                node: id,
                step: i + 1,
            });
        }
    }

    pub(super) fn refresh_layout(&mut self, text: &str, path: &std::path::Path) {
        self.locations.clear();
        let Ok(layout) = language::source_layout(text, path) else {
            for node in &mut self.nodes {
                node.set_draft_outline();
            }
            return;
        };
        self.locations.resize(layout.len() + 1, None);
        let mut remaining = text.lines();
        let mut start = self.nodes[0].leading.lines().count();
        for _ in 0..start {
            remaining.next();
        }
        let mut current = self.nodes[0].next;
        while let Some(id) = current {
            let node = &mut self.nodes[id];
            let leading = node.leading.lines().count();
            let length = node.original.as_ref().map_or_else(
                || {
                    node.action
                        .command()
                        .trim_end_matches("\r\n")
                        .lines()
                        .count()
                        .max(1)
                },
                |original| original.lines().count(),
            );
            for _ in 0..leading {
                remaining.next();
            }
            start += leading;
            let Some(block) = layout.get(start..start + length) else {
                break;
            };
            node.set_outline(
                outline((&mut remaining).take(length), block),
                block,
                Some(start + 1),
            );
            Self::index_node(&mut self.locations, id, node, start + 1);
            start += length;
            current = node.next;
        }
    }

    pub(super) fn resolve(&self, reference: &SourceReference) -> Option<Location> {
        if reference.file.is_some() {
            return None;
        }
        let location = self.locations.get(reference.line).copied().flatten()?;
        (location.step <= self.nodes.get(location.node)?.outline.len()).then_some(location)
    }
    pub(super) fn positions(&self) -> Vec<Point> {
        let mut ids: Vec<_> = (0..self.nodes.len()).collect();
        ids.sort_by_key(|&id| {
            let Point { x, y } = self.nodes[id].position;
            (y, x)
        });
        let mut positions = vec![Point::default(); self.nodes.len()];
        let mut offset = 0;
        for id in ids {
            let node = &self.nodes[id];
            positions[id] = node.placed.unwrap_or(Point {
                x: node.position.x,
                y: node.position.y + offset,
            });
            // Keep this slot in the automatic layout when the block is moved.
            offset += node.extra_height();
        }
        positions
    }
    pub(super) fn placements(&self) -> impl Iterator<Item = Placement> + '_ {
        // Reopening assigns node IDs in source order, which may differ from insertion order.
        std::iter::successors(Some(0), |&id| self.nodes[id].next)
            .enumerate()
            .filter_map(|(index, id)| {
                let node = &self.nodes[id];
                let default = Self::default_position(index);
                (node.placed.is_some()
                    || !node.expanded
                    || (node.position.x, node.position.y) != (default.x, default.y))
                    .then_some(Placement {
                        index,
                        position: node.position,
                        placed: node.placed,
                        expanded: node.expanded,
                    })
            })
    }

    pub(super) fn restore_placements(&mut self, source: &str, footer: &str) {
        if let Some(placements) = flow_layout::placements(source, footer, self.nodes.len()) {
            for placement in placements {
                let node = &mut self.nodes[placement.index];
                node.position = placement.position;
                node.placed = placement.placed;
                node.expanded = placement.expanded;
            }
        }
    }

    pub(super) fn insert(
        &mut self,
        after: Option<usize>,
        action: Action,
        position: Point,
    ) -> usize {
        let id = self.nodes.len();
        let mut node = Node::new(action, position);
        if let Some(from) = after {
            node.next = self.nodes[from].next.replace(id);
        }
        self.nodes.push(node);
        id
    }
    pub(super) fn check_connection(&self, from: usize, to: usize) -> Result<()> {
        let mut step = Some(to);
        while let Some(id) = step {
            if id == from {
                return Err(text::ARROW_CYCLE.get().into());
            }
            step = self.nodes[id].next;
        }
        Ok(())
    }
    pub(super) fn link(&mut self, from: usize, to: usize) {
        for node in &mut self.nodes {
            if node.next == Some(to) {
                node.next = None;
            }
        }
        self.nodes[from].next = Some(to);
    }
    pub(super) fn remove(&mut self, id: usize) {
        let mut removed = self.nodes.remove(id);
        if !removed.comment.is_empty() {
            removed.leading.push_str(&removed.comment);
            removed.leading.push_str("\r\n");
        }
        let successor = removed.next;
        let preserved = successor.map_or(&mut self.trailing, |next| {
            &mut self.nodes[next - usize::from(next > id)].leading
        });
        preserved.insert_str(0, &removed.leading);
        for node in &mut self.nodes {
            node.next = node.next.and_then(|next| {
                let next = if next == id { successor? } else { next };
                Some(next - usize::from(next > id))
            });
        }
    }
    pub(super) fn source(&self) -> Result<String> {
        let mut text = self.nodes[0].leading.clone();
        let mut step = self.nodes[0].next;
        let mut count = 1;
        while let Some(id) = step {
            let node = &self.nodes[id];
            text.push_str(&node.leading);
            if let Some(original) = &node.original {
                text.push_str(original);
            } else {
                let command = node.action.command();
                text.push_str(command.trim_end_matches("\r\n"));
                if !node.comment.is_empty() {
                    text.push(' ');
                    text.push_str(&node.comment);
                }
                text.push_str("\r\n");
            }
            step = node.next;
            count += 1;
        }
        if count != self.nodes.len() {
            return Err(text::CONNECT_ALL.get().into());
        }
        text.push_str(&self.trailing);
        Ok(text)
    }
}

pub(crate) enum Drag {
    Arrow(usize, Point),
    Block(usize, Point, bool),
    Pan {
        cursor: Point,
        scroll: Point,
        release: u32,
    },
}

pub(crate) struct UndoStep {
    pub(super) graph: Graph,
    pub(super) loaded: Option<Rc<str>>,
    pub(super) dirty: bool,
    pub(super) layout_revision: u64,
    pub(super) selected: usize,
}
