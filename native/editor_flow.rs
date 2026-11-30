use super::{
    Editor, Handle, Input, Rect, Result, create, dialog, editor_view, position, ptr, register, win,
};
use crate::flow_layout::{self, Placement};
use crate::language::{self, ReferenceKind, SourceLine, SourceReference};
use crate::localization::{Translation, text};
use std::{collections::VecDeque, rc::Rc};
use win::Point;

const WIDTH: i32 = 212;
const HEIGHT: i32 = 54;
const STEP_WIDTH: i32 = 344;
const ROW_HEIGHT: i32 = 54;
const DIAGRAM_PAD: i32 = 18;
const ROUTE_PITCH: i32 = 13;
const REFERENCE_WIDTH: i32 = 122;
const END_WIDTH: i32 = 132;
const STEP_PAD: i32 = (ROW_HEIGHT - 32) / 2;
const NEST_INDENT: i32 = 26;
const MAX_DRAW_DEPTH: usize = 12;
const TOP: i32 = 101;
const LIMIT: usize = 200;
const UNDO_LIMIT: usize = 32;
const REMOVE: u16 = 121;
const ZOOM_OUT: u16 = 122;
const ZOOM_RESET: u16 = 123;
const ZOOM_IN: u16 = 124;
const BACK: u16 = 126;
const ADD: u16 = 301;
const EDIT_BLOCK: u16 = 302;
const MIN_ZOOM: i32 = 50;
const MAX_ZOOM: i32 = 200;
const ZOOM_STEP: i32 = 25;
const PAN_LIMIT: i32 = 60_000;
const BLOCK_PITCH: i32 = 87;

#[derive(Clone)]
enum Action {
    Start,
    Wait(u32),
    Click {
        right: bool,
        point: Option<(i32, i32)>,
    },
    Cms {
        title: BlockTitle,
        code: String,
    },
}

#[derive(Clone)]
enum BlockTitle {
    Source(String),
    Localized(Translation),
}

impl Action {
    fn cms(title: BlockTitle, code: &str) -> Self {
        Self::Cms {
            title,
            code: code.into(),
        }
    }
    fn from_code(code: &str) -> Option<Self> {
        let (name, args) = code.strip_suffix(')')?.split_once('(')?;
        let args = args.trim();
        match name.trim().to_ascii_uppercase().as_str() {
            "WAITMS" => Some(Self::Wait(args.parse().ok()?)),
            "WAIT" => {
                let ms = args.parse::<f64>().ok()? * 1000.0;
                (ms >= 0.0 && ms <= f64::from(u32::MAX) && ms.fract() == 0.0)
                    .then_some(Self::Wait(ms as u32))
            }
            name @ ("RCLICK" | "LCLICK") => {
                let (x, y) = args.split_once(',')?;
                let (x, y) = (x.trim(), y.trim());
                let point =
                    if x.eq_ignore_ascii_case("$_xmouse") && y.eq_ignore_ascii_case("$_ymouse") {
                        None
                    } else {
                        Some((x.parse().ok()?, y.parse().ok()?))
                    };
                Some(Self::Click {
                    right: name == "RCLICK",
                    point,
                })
            }
            _ => None,
        }
    }
    fn title(&self) -> &str {
        match self {
            Self::Start => text::START.get(),
            Self::Wait(_) => text::WAIT_BLOCK.get(),
            Self::Click { right: true, .. } => text::RIGHT_CLICK.get(),
            Self::Click { right: false, .. } => text::LEFT_CLICK.get(),
            Self::Cms { title, .. } => match title {
                BlockTitle::Source(title) => title,
                BlockTitle::Localized(title) => title.get(),
            },
        }
    }
    fn detail(&self) -> String {
        match self {
            Self::Start => text::SCRIPT_START.get().into(),
            Self::Wait(ms) => format!("{ms} {}", text::MILLISECONDS.get()),
            Self::Click {
                point: Some((x, y)),
                ..
            } => format!("X: {x}   Y: {y}"),
            Self::Click { point: None, .. } => text::CURRENT_POSITION.get().into(),
            Self::Cms { code, .. } => code
                .lines()
                .next()
                .unwrap_or_default()
                .chars()
                .take(42)
                .collect(),
        }
    }
    fn command(&self) -> String {
        match self {
            Self::Start => String::new(),
            Self::Wait(ms) => format!("WAITMS({ms})\r\n"),
            Self::Click { right, point } => {
                let name = if *right { "RCLICK" } else { "LCLICK" };
                let args =
                    point.map_or_else(|| "$_xmouse, $_ymouse".into(), |(x, y)| format!("{x}, {y}"));
                format!("{name}({args})\r\n")
            }
            Self::Cms { code, .. } => code.clone(),
        }
    }
}

#[derive(Clone)]
struct Node {
    action: Action,
    leading: String,
    original: Option<String>,
    comment: String,
    position: Point,
    placed: Option<Point>,
    next: Option<usize>,
    outline: Vec<OutlineRow>,
    outline_width: i32,
    routes: Vec<Route>,
    diagram_width: i32,
    reference: Option<SourceReference>,
    kind: StepKind,
    expanded: bool,
}
impl Node {
    fn new(action: Action, position: Point) -> Self {
        Self {
            action,
            leading: String::new(),
            original: None,
            comment: String::new(),
            position,
            placed: None,
            next: None,
            outline: Vec::new(),
            outline_width: WIDTH,
            routes: Vec::new(),
            diagram_width: WIDTH,
            reference: None,
            kind: StepKind::Command,
            expanded: true,
        }
    }
    fn set_draft_outline(&mut self) {
        if let Action::Cms { code, .. } = &self.action {
            let mut depth = 0;
            let layout: Vec<_> = code
                .lines()
                .map(|raw| {
                    let line = SourceLine::draft(raw, depth);
                    depth = line.next_depth;
                    line
                })
                .collect();
            let rows = outline(code.lines(), &layout);
            self.set_outline(rows, &layout, None);
        }
    }
    fn set_outline(
        &mut self,
        rows: Vec<OutlineRow>,
        layout: &[SourceLine],
        first_line: Option<usize>,
    ) {
        self.kind = layout
            .first()
            .map_or(StepKind::Command, StepKind::from_source);
        self.outline_width = rows
            .iter()
            .map(|row| row.inset() + row.width())
            .max()
            .unwrap_or(WIDTH);
        self.outline = rows;
        self.reference = layout.first().and_then(|line| line.reference.clone());
        let root = layout.first().map_or("", |line| line.name.as_str());
        self.routes = routes(root, &self.outline, first_line);
        let lanes = self.routes.iter().filter_map(|route| route.lane).max();
        self.diagram_width =
            self.outline_width + lanes.map_or(0, |lane| 32 + lane as i32 * ROUTE_PITCH + 122);
    }
    fn extra_height(&self) -> i32 {
        if self.expanded && !self.outline.is_empty() {
            self.outline.len() as i32 * ROW_HEIGHT + 2 * DIAGRAM_PAD
        } else {
            0
        }
    }
    fn width(&self) -> i32 {
        if self.extra_height() == 0 {
            return WIDTH
                + if self.reference.is_some() {
                    8 + REFERENCE_WIDTH
                } else {
                    0
                };
        }
        self.diagram_width
    }
    fn input(position: Point) -> Point {
        Point {
            x: position.x + WIDTH / 2,
            y: position.y,
        }
    }
    fn output(&self, position: Point) -> Point {
        Point {
            x: position.x + WIDTH / 2,
            y: position.y + HEIGHT + self.extra_height(),
        }
    }
}

fn step_top(step: usize) -> i32 {
    HEIGHT + DIAGRAM_PAD + (step as i32 - 1) * ROW_HEIGHT
}

#[derive(Clone)]
struct OutlineRow {
    depth: usize,
    code: String,
    name: String,
    kind: StepKind,
    source: usize,
    reference: Option<SourceReference>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StepKind {
    Command,
    Condition,
    Scope,
    Branch,
    End,
}

impl StepKind {
    fn from_source(line: &SourceLine) -> Self {
        match line.name.as_str() {
            "ELSE" | "CASE" | "DEFAULT" => Self::Branch,
            _ if line.next_depth < line.depth => Self::End,
            _ if line.next_depth == line.depth => Self::Command,
            "IF" | "IF_KEYDOWN" | "IF_PIXEL_IN" | "IF_PICTURE_IN" | "SWITCH" | "WHILE" | "FOR" => {
                Self::Condition
            }
            _ => Self::Scope,
        }
    }

    fn colors(self) -> (u32, u32, u32) {
        // Border, fill, and label/marker color.
        match self {
            Self::Command => (0xb5c3d2, 0xffffff, 0x344968),
            Self::Condition => (0xba9457, 0xfff5e2, 0x795218),
            Self::Scope => (0x90aedb, 0xebf3ff, 0x275691),
            Self::Branch => (0xb29bd2, 0xf6efff, 0x63428e),
            Self::End => (0xa7b4c4, 0xf3f6fa, 0x52667e),
        }
    }
}

impl OutlineRow {
    fn inset(&self) -> i32 {
        36 + self.depth.min(MAX_DRAW_DEPTH) as i32 * NEST_INDENT
    }

    fn width(&self) -> i32 {
        self.card_width()
            + if self.reference.is_some() {
                8 + REFERENCE_WIDTH
            } else {
                0
            }
    }

    fn card_width(&self) -> i32 {
        if self.kind == StepKind::End {
            END_WIDTH
        } else {
            STEP_WIDTH
        }
    }

    fn label(&self) -> (&str, &str) {
        let (code, _) = code_and_comment(&self.code);
        if self.name == SourceLine::EXPRESSION {
            return code
                .split_once('=')
                .map_or((text::EXPRESSION.get(), code), |(target, value)| {
                    (target.trim_end(), value.trim_start())
                });
        }
        let args = code
            .get(..self.name.len())
            .filter(|prefix| prefix.eq_ignore_ascii_case(&self.name))
            .map_or(code, |prefix| code[prefix.len()..].trim_start());
        let label = match self.name.as_str() {
            "ELSE" => text::ELSE.get(),
            "DEFAULT" => text::DEFAULT.get(),
            SourceLine::LABEL => text::FLOW_LABEL.get(),
            name => name,
        };
        (label, args)
    }
}

fn outline<'a>(lines: impl IntoIterator<Item = &'a str>, layout: &[SourceLine]) -> Vec<OutlineRow> {
    let base = layout.first().map_or(0, |line| line.depth);
    let mut cases = Vec::new();
    lines
        .into_iter()
        .zip(layout)
        .enumerate()
        .skip(1)
        .filter_map(|(source, (raw, line))| {
            if line.name.is_empty() {
                return None;
            }
            let case = matches!(line.name.as_str(), "CASE" | "DEFAULT");
            let alternative = line.name == "ELSE";
            let level = if alternative {
                line.depth.saturating_sub(1)
            } else {
                line.depth.min(line.next_depth)
            };
            cases.retain(|&depth| depth <= level && (!case || depth < level));
            let depth = level.saturating_sub(base) + cases.len();
            if case {
                cases.push(level);
            }
            Some(OutlineRow {
                depth,
                code: raw.trim().into(),
                name: line.name.clone(),
                kind: StepKind::from_source(line),
                source,
                reference: line.reference.clone(),
            })
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EdgeKind {
    Next,
    Yes,
    No,
    Choice,
    Unmatched,
    Repeat,
    Jump,
}

impl EdgeKind {
    fn style(self) -> (u32, &'static str) {
        match self {
            Self::Next => (0x667d9a, ""),
            Self::Yes => (0x287058, text::YES.get()),
            Self::No => (0xa35d25, text::NO.get()),
            Self::Choice => (0x7651a4, ""),
            Self::Unmatched => (0x7651a4, text::UNMATCHED.get()),
            Self::Repeat => (0x2866ad, text::REPEAT.get()),
            Self::Jump => (0x7651a4, ""),
        }
    }
}

#[derive(Clone)]
struct Route {
    from: usize,
    to: usize,
    kind: EdgeKind,
    lane: Option<usize>,
}

#[derive(Default)]
struct Frame {
    start: usize,
    arms: Vec<usize>,
    breaks: Vec<usize>,
}

fn routes(root: &str, rows: &[OutlineRow], first_line: Option<usize>) -> Vec<Route> {
    let exit = rows.len() + 1;
    let names: Vec<_> = std::iter::once(root)
        .chain(rows.iter().map(|row| row.name.as_str()))
        .collect();
    let mut skip: Vec<_> = (0..=exit).collect();
    let mut routes = Vec::new();
    // Each source step has one ordinary continuation unless it explicitly redirects control.
    let mut next = vec![Some(EdgeKind::Next); exit];
    let mut frames: Vec<Frame> = Vec::new();
    let mut explicit = |from, to, kind| {
        routes.push(Route {
            from,
            to,
            kind,
            lane: None,
        })
    };
    for (index, &name) in names.iter().enumerate() {
        match name {
            "IF" | "IF_KEYDOWN" | "IF_PIXEL_IN" | "IF_PICTURE_IN" | "SWITCH" | "FOR" | "WHILE"
            | "SUB" | "THREAD" => frames.push(Frame {
                start: index,
                ..Frame::default()
            }),
            "ELSE" | "CASE" | "DEFAULT" => {
                if let Some(frame) = frames.last_mut() {
                    frame.arms.push(index);
                }
            }
            "BREAK" => {
                next[index] = None;
                if let Some(frame) = frames
                    .iter_mut()
                    .rev()
                    .find(|frame| matches!(names[frame.start], "WHILE" | "FOR"))
                {
                    frame.breaks.push(index);
                }
            }
            "GOTO" | "HALT" => {
                next[index] = None;
                if let Some(first_line) = first_line
                    && let Some(reference) = index
                        .checked_sub(1)
                        .and_then(|i| rows[i].reference.as_ref())
                    && reference.kind == ReferenceKind::Jump
                    && reference.file.is_none()
                    && let Some(relative) = reference.line.checked_sub(first_line)
                    && let Ok(target) = rows.binary_search_by_key(&relative, |row| row.source)
                {
                    explicit(index, target + 1, EdgeKind::Jump);
                }
            }
            "END_IF" | "END_SWITCH" | "END_CYC" | "END_SUB" | "END_THREAD" => {
                let Some(Frame {
                    start,
                    arms,
                    breaks,
                }) = frames.pop()
                else {
                    continue;
                };
                match (names[start], name) {
                    ("IF" | "IF_KEYDOWN" | "IF_PIXEL_IN" | "IF_PICTURE_IN", "END_IF") => {
                        next[start] = Some(EdgeKind::Yes);
                        explicit(start, arms.first().copied().unwrap_or(index), EdgeKind::No);
                        for arm in arms {
                            skip[arm] = index;
                        }
                    }
                    ("SWITCH", "END_SWITCH") => {
                        next[start] = None;
                        if arms.last().is_none_or(|&arm| names[arm] != "DEFAULT") {
                            explicit(start, index, EdgeKind::Unmatched);
                        }
                        for arm in arms {
                            skip[arm] = index;
                            explicit(start, arm, EdgeKind::Choice);
                        }
                    }
                    ("WHILE" | "FOR", "END_CYC") => {
                        next[start] = Some(EdgeKind::Yes);
                        next[index] = None;
                        explicit(start, index + 1, EdgeKind::No);
                        explicit(index, start, EdgeKind::Repeat);
                        for step in breaks {
                            explicit(step, index + 1, EdgeKind::Jump);
                        }
                    }
                    ("SUB", "END_SUB") => {
                        next[index] = None;
                        if start != 0 {
                            skip[start] = index + 1;
                        }
                    }
                    ("THREAD", "END_THREAD") => {
                        next[index] = None;
                        explicit(index, start + 1, EdgeKind::Repeat);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    for index in (0..exit).rev() {
        skip[index] = skip[skip[index]];
    }
    for route in &mut routes {
        match route.kind {
            EdgeKind::No if matches!(names[route.from], "WHILE" | "FOR") => {
                route.to = skip[route.to]
            }
            EdgeKind::Repeat if names[route.from] == "END_THREAD" => route.to = skip[route.to],
            EdgeKind::Jump if names[route.from] == "BREAK" => route.to = skip[route.to],
            _ => {}
        }
    }
    for (from, kind) in next.into_iter().enumerate() {
        if let Some(kind) = kind {
            routes.push(Route {
                from,
                to: skip[from + 1],
                kind,
                lane: None,
            });
        }
    }
    routes.sort_unstable_by_key(|r| (r.from.min(r.to), r.from.max(r.to), r.from));
    let mut ends = Vec::new();
    let mut choice_lanes = vec![None; exit];
    for route in &mut routes {
        if route.to == route.from + 1
            && !matches!(
                route.kind,
                EdgeKind::Choice | EdgeKind::No | EdgeKind::Unmatched
            )
        {
            continue;
        }
        let start = route.from.min(route.to);
        let end = route.from.max(route.to);
        let same_choice = (route.kind == EdgeKind::Choice)
            .then(|| choice_lanes[route.from])
            .flatten();
        let lane = same_choice.unwrap_or_else(|| {
            ends.iter()
                .position(|&used_until| used_until < start)
                .unwrap_or(ends.len())
        });
        if lane == ends.len() {
            ends.push(end);
        } else {
            ends[lane] = ends[lane].max(end);
        }
        if route.kind == EdgeKind::Choice {
            choice_lanes[route.from] = Some(lane);
        }
        route.lane = Some(lane);
    }
    routes
}

fn code_and_comment(raw: &str) -> (&str, &str) {
    let mut quoted = false;
    for (index, ch) in raw.char_indices() {
        if ch == '"' {
            quoted = !quoted;
        } else if ch == '/' && !quoted && raw.as_bytes().get(index + 1) == Some(&b'/') {
            return (raw[..index].trim(), &raw[index..]);
        }
    }
    (raw.trim(), "")
}

#[derive(Clone)]
struct Graph {
    nodes: Vec<Node>,
    trailing: String,
    locations: Vec<Option<Location>>,
}

#[derive(Clone, Copy)]
struct Location {
    node: usize,
    step: usize,
}

impl Graph {
    fn default_position(index: usize) -> Point {
        Point {
            x: 76,
            y: 22 + index as i32 * BLOCK_PITCH,
        }
    }

    fn new() -> Self {
        Self {
            nodes: vec![Node::new(Action::Start, Self::default_position(0))],
            trailing: String::new(),
            locations: Vec::new(),
        }
    }
    fn from_source(text: &str, path: &std::path::Path) -> Result<Self> {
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
    fn index_node(locations: &mut [Option<Location>], id: usize, node: &Node, line: usize) {
        locations[line] = Some(Location { node: id, step: 0 });
        for (i, row) in node.outline.iter().enumerate() {
            locations[line + row.source] = Some(Location {
                node: id,
                step: i + 1,
            });
        }
    }

    fn refresh_layout(&mut self, text: &str, path: &std::path::Path) {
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

    fn resolve(&self, reference: &SourceReference) -> Option<Location> {
        if reference.file.is_some() {
            return None;
        }
        let location = self.locations.get(reference.line).copied().flatten()?;
        (location.step <= self.nodes.get(location.node)?.outline.len()).then_some(location)
    }
    fn positions(&self) -> Vec<Point> {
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
    fn placements(&self) -> impl Iterator<Item = Placement> + '_ {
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

    fn restore_placements(&mut self, source: &str, footer: &str) {
        if let Some(placements) = flow_layout::placements(source, footer, self.nodes.len()) {
            for placement in placements {
                let node = &mut self.nodes[placement.index];
                node.position = placement.position;
                node.placed = placement.placed;
                node.expanded = placement.expanded;
            }
        }
    }

    fn insert(&mut self, after: Option<usize>, action: Action, position: Point) -> usize {
        let id = self.nodes.len();
        let mut node = Node::new(action, position);
        if let Some(from) = after {
            node.next = self.nodes[from].next.replace(id);
        }
        self.nodes.push(node);
        id
    }
    fn check_connection(&self, from: usize, to: usize) -> Result<()> {
        let mut step = Some(to);
        while let Some(id) = step {
            if id == from {
                return Err(text::ARROW_CYCLE.get().into());
            }
            step = self.nodes[id].next;
        }
        Ok(())
    }
    fn link(&mut self, from: usize, to: usize) {
        for node in &mut self.nodes {
            if node.next == Some(to) {
                node.next = None;
            }
        }
        self.nodes[from].next = Some(to);
    }
    fn remove(&mut self, id: usize) {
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
    fn source(&self) -> Result<String> {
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

enum Drag {
    Arrow(usize, Point),
    Block(usize, Point, bool),
    Pan {
        cursor: Point,
        scroll: Point,
        release: u32,
    },
}

struct UndoStep {
    graph: Graph,
    loaded: Option<Rc<str>>,
    dirty: bool,
    layout_revision: u64,
    selected: usize,
}

pub(super) struct View {
    hwnd: Handle,
    delete: Handle,
    add_button: Handle,
    edit_button: Handle,
    zoom_buttons: [Handle; 3],
    back_button: Handle,
    location_history: Vec<(usize, i32, i32)>,
    graph: Graph,
    loaded: Option<Rc<str>>,
    undo: VecDeque<UndoStep>,
    saved_layout: Option<String>,
    pub(super) active: bool,
    pub(super) dirty: bool,
    layout_revision: u64,
    saved_layout_revision: u64,
    next_layout_revision: u64,
    selected: usize,
    drag: Option<Drag>,
    scroll: i32,
    scroll_x: i32,
    zoom: i32,
}
impl View {
    pub(super) fn new(parent: Handle) -> Result<Self> {
        register("CmsDeskFlow", canvas_proc, 0, 8)?;
        let hwnd = create(parent, "CmsDeskFlow", "", 0x42000000, 0)?;
        let back_button = editor_view::button(hwnd, text::BACK.get(), BACK)?;
        let add_button = editor_view::button(hwnd, text::ADD_BLOCK.get(), ADD)?;
        let edit_button = editor_view::button(hwnd, text::OPTIONS.get(), EDIT_BLOCK)?;
        let zoom_buttons = [
            editor_view::button(hwnd, "−", ZOOM_OUT)?,
            editor_view::button(hwnd, "100%", ZOOM_RESET)?,
            editor_view::button(hwnd, "+", ZOOM_IN)?,
        ];
        let delete = editor_view::button(hwnd, text::REMOVE_BLOCK.get(), REMOVE)?;
        unsafe {
            win::EnableWindow(back_button, 0);
            win::EnableWindow(delete, 0);
            win::EnableWindow(edit_button, 0);
        }
        Ok(Self {
            hwnd,
            delete,
            add_button,
            edit_button,
            zoom_buttons,
            back_button,
            location_history: Vec::new(),
            graph: Graph::new(),
            loaded: None,
            undo: VecDeque::new(),
            saved_layout: None,
            active: false,
            dirty: false,
            layout_revision: 0,
            saved_layout_revision: 0,
            next_layout_revision: 1,
            selected: 0,
            drag: None,
            scroll: 0,
            scroll_x: 0,
            zoom: 100,
        })
    }
    pub(super) fn source(&self) -> Result<String> {
        self.graph.source()
    }
    pub(super) fn load(&mut self, text: String, path: &std::path::Path) -> Result<()> {
        if self.loaded.as_deref() != Some(text.as_str()) {
            self.graph = Graph::from_source(&text, path)?;
            if let Some(footer) = self.saved_layout.take() {
                self.graph.restore_placements(&text, &footer);
            }
            self.loaded = Some(text.into());
            self.selected = 0;
            self.scroll = 0;
            self.scroll_x = 0;
            self.dirty = false;
            self.undo.clear();
            self.layout_revision = 0;
            self.saved_layout_revision = 0;
            self.clear_history();
        }
        Ok(())
    }
    pub(super) fn reset<'a>(&mut self, text: &'a str) -> &'a str {
        let (source, layout) = flow_layout::split(text);
        self.loaded = None;
        self.saved_layout = layout.map(str::to_owned);
        self.dirty = false;
        self.undo.clear();
        self.layout_revision = 0;
        self.saved_layout_revision = 0;
        self.clear_history();
        source
    }
    pub(super) fn is_modified(&self) -> bool {
        self.dirty || self.layout_revision != self.saved_layout_revision
    }
    pub(super) fn mark_saved(&mut self) {
        self.saved_layout_revision = self.layout_revision;
    }
    pub(super) fn source_for_save(&self, source: String) -> Result<String> {
        if self
            .loaded
            .as_ref()
            .is_some_and(|loaded| loaded.lines().eq(source.lines()))
        {
            flow_layout::write(source, self.graph.nodes.len(), self.graph.placements())
        } else {
            let footer = self
                .saved_layout
                .as_deref()
                .filter(|footer| flow_layout::matches(&source, footer));
            flow_layout::append(source, footer)
        }
    }
    pub(super) fn synced(&mut self, text: String, path: &std::path::Path) {
        if self.loaded.as_deref() != Some(text.as_str()) {
            self.graph.refresh_layout(&text, path);
            self.loaded = Some(text.into());
        }
        self.dirty = false;
    }
    fn remember_edit(&mut self) {
        if self.undo.len() == UNDO_LIMIT {
            self.undo.pop_front();
        }
        self.undo.push_back(UndoStep {
            graph: self.graph.clone(),
            loaded: self.loaded.clone(),
            dirty: self.dirty,
            layout_revision: self.layout_revision,
            selected: self.selected,
        });
    }
    fn change_layout(&mut self) {
        self.layout_revision = self.next_layout_revision;
        self.next_layout_revision += 1;
    }
    pub(super) fn undo(&mut self) -> Option<Rc<str>> {
        if self.drag.is_some() {
            return None;
        }
        let step = self.undo.pop_back()?;
        self.graph = step.graph;
        self.dirty = step.dirty;
        self.layout_revision = step.layout_revision;
        self.selected = step.selected;
        let source = if self.loaded != step.loaded {
            step.loaded.clone()
        } else {
            None
        };
        self.loaded = step.loaded;
        self.scroll = self.scroll.min(self.max_scroll());
        self.scroll_x = self.scroll_x.min(self.max_scroll_x());
        self.clear_history();
        self.update_actions(true);
        self.refresh();
        source
    }
    pub(super) fn update_actions(&self, idle: bool) {
        unsafe {
            win::EnableWindow(self.delete, i32::from(idle && self.selected != 0));
            win::EnableWindow(self.edit_button, i32::from(idle && self.selected != 0));
            win::EnableWindow(self.add_button, i32::from(idle));
        }
    }
    pub(super) fn localize(&self) {
        super::set_text(self.back_button, text::BACK.get());
        super::set_text(self.delete, text::REMOVE_BLOCK.get());
        super::set_text(self.add_button, text::ADD_BLOCK.get());
        super::set_text(self.edit_button, text::OPTIONS.get());
        unsafe { InvalidateRect(self.hwnd, ptr::null(), 0) };
    }
    pub(super) fn focus(&self) {
        unsafe { win::SetFocus(self.hwnd) };
    }
    pub(super) fn buttons(&self) -> [Handle; 7] {
        let [out, reset, zoom_in] = self.zoom_buttons;
        [
            self.back_button,
            out,
            reset,
            zoom_in,
            self.delete,
            self.add_button,
            self.edit_button,
        ]
    }
    pub(super) fn layout(&self, width: i32, top: i32, height: i32) {
        position(self.hwnd, 0, top, width, height);
        let dpi = self.dpi();
        let d = |px| px * dpi / 96;
        position(self.add_button, d(14), d(9), d(159), d(30));
        position(self.edit_button, d(181), d(9), d(95), d(30));
        for (button, (offset, size)) in
            self.buttons()
                .into_iter()
                .zip([(333, 62), (259, 32), (223, 56), (163, 32), (119, 105)])
        {
            position(button, width - d(offset), d(9), d(size), d(30));
        }
        unsafe { win::ShowWindow(self.hwnd, if self.active { 5 } else { 0 }) };
        if self.active {
            self.refresh();
        }
    }
    fn refresh(&self) {
        unsafe { InvalidateRect(self.hwnd, ptr::null(), 0) };
    }
    fn clear_history(&mut self) {
        self.location_history.clear();
        unsafe { win::EnableWindow(self.back_button, 0) };
    }
    fn go_back(&mut self) {
        if let Some((selected, x, y)) = self.location_history.pop() {
            self.selected = selected;
            self.scroll_x = x;
            self.scroll = y;
        }
        unsafe {
            win::EnableWindow(
                self.back_button,
                i32::from(!self.location_history.is_empty()),
            )
        };
        self.focus();
    }
    fn dpi(&self) -> i32 {
        unsafe { win::GetDpiForWindow(self.hwnd) }.max(96) as i32
    }
    fn scale(&self) -> i32 {
        self.dpi() * self.zoom / 100
    }
    fn viewport(&self) -> Point {
        let scale = self.scale();
        win::rect(self.hwnd, true).map_or(Point::default(), |r| Point {
            x: r.right * 96 / scale,
            y: (r.bottom - TOP * self.dpi() / 96).max(0) * 96 / scale,
        })
    }
    fn set_zoom(&mut self, value: i32, anchor: Option<Point>, reset: bool) {
        let old_scale = self.scale();
        self.zoom = value.clamp(MIN_ZOOM, MAX_ZOOM);
        if reset {
            self.scroll = 0;
            self.scroll_x = 0;
        } else if let Some(anchor) = anchor {
            let new_scale = self.scale();
            let y = (anchor.y - TOP * self.dpi() / 96).max(0);
            let shift =
                |px| i32::div_euclid(px * 96, old_scale) - i32::div_euclid(px * 96, new_scale);
            self.scroll_x = (self.scroll_x + shift(anchor.x)).clamp(-PAN_LIMIT, PAN_LIMIT);
            self.scroll =
                (self.scroll + shift(y)).clamp(-PAN_LIMIT, self.max_scroll().max(PAN_LIMIT));
        }
        super::set_text(self.zoom_buttons[1], &format!("{}%", self.zoom));
        unsafe {
            win::EnableWindow(self.zoom_buttons[0], i32::from(self.zoom > MIN_ZOOM));
            win::EnableWindow(self.zoom_buttons[2], i32::from(self.zoom < MAX_ZOOM));
        }
        self.refresh();
    }
    fn max_scroll(&self) -> i32 {
        let last = self
            .graph
            .nodes
            .iter()
            .zip(self.graph.positions())
            .map(|(node, position)| node.output(position).y)
            .max()
            .unwrap_or_default();
        (last + 36 - self.viewport().y).max(0)
    }
    fn max_scroll_x(&self) -> i32 {
        let last = self
            .graph
            .nodes
            .iter()
            .map(|node| node.placed.unwrap_or(node.position).x + node.width())
            .max()
            .unwrap_or_default();
        (last + 36 - self.viewport().x).max(0)
    }
    fn select_connected(&mut self, forward: bool) {
        let next = if forward {
            self.graph.nodes[self.selected].next
        } else {
            self.graph
                .nodes
                .iter()
                .position(|node| node.next == Some(self.selected))
        };
        let Some(id) = next else { return };
        self.selected = id;
        let position = self.graph.positions()[id];
        let viewport = self.viewport();
        let reveal = |scroll: i32, start: i32, size: i32, extent: i32| {
            scroll.clamp(start - (extent - size).max(0), start)
        };
        self.scroll_x = reveal(self.scroll_x, position.x, WIDTH, viewport.x);
        self.scroll = reveal(self.scroll, position.y, HEIGHT, viewport.y);
    }
    fn remove_selected(&mut self) {
        if self.selected != 0 && self.drag.is_none() {
            self.remember_edit();
            self.graph.remove(self.selected);
            self.selected = 0;
            self.dirty = true;
            self.clear_history();
        }
    }
    fn start_pan(&mut self, cursor: Point, release: u32) {
        self.drag = Some(Drag::Pan {
            cursor,
            scroll: Point {
                x: self.scroll_x,
                y: self.scroll,
            },
            release,
        });
        unsafe { SetCapture(self.hwnd) };
        pan_cursor();
    }
    fn hit(&self, p: Point, positions: &[Point]) -> Option<usize> {
        self.graph
            .nodes
            .iter()
            .zip(positions)
            .rposition(|(node, &position)| {
                let Point { x, y } = position;
                let root_width = WIDTH
                    + if node.reference.is_some() {
                        8 + REFERENCE_WIDTH
                    } else {
                        0
                    };
                ((x..=x + root_width).contains(&p.x) && (y - 7..=y + HEIGHT).contains(&p.y))
                    || ((x..=x + node.width()).contains(&p.x)
                        && (y + HEIGHT..node.output(position).y).contains(&p.y))
                    || near(node.output(position), p)
            })
    }
    fn reference_at(&self, id: usize, p: Point, position: Point) -> Option<&SourceReference> {
        let node = &self.graph.nodes[id];
        let x = p.x - position.x;
        let y = p.y - position.y;
        let hits_badge = |end, center| {
            (end + 8..end + 8 + REFERENCE_WIDTH).contains(&x)
                && (center - 11..center + 11).contains(&y)
        };
        if hits_badge(WIDTH, HEIGHT / 2) {
            return node.reference.as_ref();
        }
        if !node.expanded || y < step_top(1) {
            return None;
        }
        let i = ((y - step_top(1)) / ROW_HEIGHT) as usize;
        let row = node.outline.get(i)?;
        if hits_badge(
            row.inset() + row.card_width(),
            step_top(i + 1) + ROW_HEIGHT / 2,
        ) {
            row.reference.as_ref()
        } else {
            None
        }
    }

    fn follow_reference(&mut self, owner: Handle, reference: SourceReference) {
        if let Some(file) = &reference.file {
            let detail = format!(
                "{}\n{} · {} {}",
                reference.name,
                file.display(),
                text::LINE.get(),
                reference.line
            );
            super::notice(owner, text::INCLUDED_DEFINITION.get(), &detail, 0x40);
            return;
        }
        let Some(location) = self.graph.resolve(&reference) else {
            return;
        };
        self.location_history
            .push((self.selected, self.scroll_x, self.scroll));
        unsafe { win::EnableWindow(self.back_button, 1) };
        if location.step != 0 && !self.graph.nodes[location.node].expanded {
            self.remember_edit();
            self.graph.nodes[location.node].expanded = true;
            self.change_layout();
        }
        self.selected = location.node;
        let position = self.graph.positions()[location.node];
        let node = &self.graph.nodes[location.node];
        let x = position.x
            + if location.step == 0 {
                0
            } else {
                node.outline[location.step - 1].inset()
            };
        let y = position.y
            + if location.step == 0 {
                0
            } else {
                step_top(location.step)
            };
        self.scroll_x = (x - 48).max(0);
        self.scroll = (y - 28).max(0);
    }
    fn add(&mut self, after: Option<usize>, p: Point, cursor: Point) -> Result<()> {
        let mut screen = cursor;
        win::require(
            unsafe { ClientToScreen(self.hwnd, &mut screen) } != 0,
            "ClientToScreen",
        )?;
        if let Some(entry) = crate::catalog::choose(self.hwnd, screen)? {
            self.add_entry(after, p, entry)?;
        }
        Ok(())
    }
    pub(super) fn insert_command(&mut self, entry: crate::catalog::Entry) -> Result<()> {
        self.add_entry(Some(self.selected), Point::default(), entry)?;
        self.refresh();
        Ok(())
    }
    fn add_entry(
        &mut self,
        after: Option<usize>,
        p: Point,
        entry: crate::catalog::Entry,
    ) -> Result<()> {
        if self.graph.nodes.len() >= LIMIT {
            return Err(text::TOO_MANY_BLOCKS.get().into());
        }
        let Some(code) = entry.code else {
            return Ok(());
        };
        let action = Action::from_code(code)
            .unwrap_or_else(|| Action::cms(BlockTitle::Localized(entry.label), code));
        let mut at = after.map_or(
            Point {
                x: p.x.max(20),
                y: p.y.max(20),
            },
            |id| {
                let p = self.graph.nodes[id].position;
                Point {
                    x: p.x,
                    y: p.y + BLOCK_PITCH,
                }
            },
        );
        while self.graph.nodes.iter().any(|n| {
            (n.position.x - at.x).abs() < WIDTH && (n.position.y - at.y).abs() < HEIGHT + 24
        }) {
            at.y += BLOCK_PITCH;
        }
        let placed = match after {
            Some(id) => self.graph.nodes[id].placed.map(|position| Point {
                x: position.x,
                y: self.graph.nodes[id].output(position).y + BLOCK_PITCH - HEIGHT,
            }),
            None => Some(Point {
                x: p.x.max(20),
                y: p.y.max(20),
            }),
        };
        self.remember_edit();
        self.selected = self.graph.insert(after, action, at);
        let node = &mut self.graph.nodes[self.selected];
        node.set_draft_outline();
        node.placed = placed;
        self.scroll = self
            .scroll
            .max(self.graph.positions()[self.selected].y + HEIGHT + 22 - self.viewport().y);
        self.dirty = true;
        Ok(())
    }
    fn edit(&mut self, owner: Handle, target: (Handle, u32), id: usize) -> Result<()> {
        let action = self.graph.nodes[id].action.clone();
        let (prompt, initial) = match &action {
            Action::Start => return Ok(()),
            Action::Wait(ms) => (text::DURATION_PROMPT.get(), ms.to_string()),
            Action::Click { point, .. } => (
                text::CLICK_PROMPT.get(),
                point.map_or_else(String::new, |(x, y)| format!("{x}, {y}")),
            ),
            Action::Cms { code, .. } => (text::BLOCK_CODE_PROMPT.get(), code.clone()),
        };
        let input = match action {
            Action::Click { .. } => Input::Coordinates(&initial, target),
            Action::Cms { .. } => Input::Script(&initial),
            _ => Input::Text(&initial),
        };
        let Some(value) = dialog(owner, action.title(), prompt, input, 0, None)? else {
            return Ok(());
        };
        let value = value.trim();
        if value == initial.trim() {
            return Ok(());
        }
        let replacement = match action {
            Action::Start => return Ok(()),
            Action::Wait(_) => {
                Action::Wait(value.parse().map_err(|_| text::DURATION_INVALID.get())?)
            }
            Action::Click { right, .. } => {
                let point = if value.is_empty() {
                    None
                } else {
                    let bad = text::COORDINATE_INVALID.get();
                    let (x, y) = value.split_once(',').ok_or(bad)?;
                    Some((
                        x.trim().parse().map_err(|_| bad)?,
                        y.trim().parse().map_err(|_| bad)?,
                    ))
                };
                Action::Click { right, point }
            }
            Action::Cms { title, .. } => {
                if value.is_empty() {
                    return Err(text::CODE_REQUIRED.get().into());
                }
                Action::cms(title, value)
            }
        };
        self.remember_edit();
        let node = &mut self.graph.nodes[id];
        node.action = replacement;
        node.original = None;
        node.set_draft_outline();
        self.dirty = true;
        Ok(())
    }

    fn mouse(
        &mut self,
        owner: Handle,
        target: (Handle, u32),
        msg: u32,
        w: usize,
        cursor: Point,
    ) -> Result<()> {
        let dpi = self.dpi();
        let scale = self.scale();
        let p = Point {
            x: cursor.x * 96 / scale + self.scroll_x,
            y: (cursor.y - TOP * dpi / 96) * 96 / scale + self.scroll,
        };
        let positions = self.graph.positions();
        let hit = self.hit(p, &positions);
        match msg {
            0x20a if self.drag.is_some() => {}
            0x20a => {
                let delta = (w >> 16) as i16 as i32;
                let scroll = |current: i32, max| {
                    (current - delta / 2).clamp(current.min(0), current.max(max))
                };
                if w & 4 != 0 {
                    self.scroll_x = scroll(self.scroll_x, self.max_scroll_x());
                } else {
                    self.scroll = scroll(self.scroll, self.max_scroll());
                }
            }
            0x202 | 0x208 if matches!(self.drag, Some(Drag::Pan { release, .. }) if release == msg) =>
            {
                self.drag = None;
                unsafe { ReleaseCapture() };
            }
            0x202 if matches!(self.drag, Some(Drag::Pan { .. })) => {}
            0x202 => {
                let drag = self.drag.take();
                unsafe { ReleaseCapture() };
                if let Some(Drag::Arrow(from, _)) = drag
                    && let Some(to) = hit.filter(|&id| id != 0 && id != from)
                    && self.graph.nodes[from].next != Some(to)
                {
                    self.graph.check_connection(from, to)?;
                    self.remember_edit();
                    self.graph.link(from, to);
                    self.dirty = true;
                }
            }
            0x215 => self.drag = None,
            0x200 => match self.drag {
                Some(Drag::Arrow(id, _)) => self.drag = Some(Drag::Arrow(id, p)),
                Some(Drag::Pan {
                    cursor: start,
                    scroll,
                    ..
                }) => {
                    self.scroll_x =
                        (scroll.x - (cursor.x - start.x) * 96 / scale).clamp(-PAN_LIMIT, PAN_LIMIT);
                    let end = self
                        .graph
                        .nodes
                        .iter()
                        .zip(&positions)
                        .map(|(node, &position)| node.output(position).y)
                        .max()
                        .unwrap_or(0);
                    self.scroll = (scroll.y - (cursor.y - start.y) * 96 / scale)
                        .clamp(-PAN_LIMIT, end.max(PAN_LIMIT));
                    pan_cursor();
                }
                Some(Drag::Block(id, offset, moved)) => {
                    let position = Point {
                        x: (p.x - offset.x).clamp(12, PAN_LIMIT.max(positions[id].x)),
                        y: (p.y - offset.y).clamp(12, PAN_LIMIT.max(positions[id].y)),
                    };
                    if (positions[id].x, positions[id].y) != (position.x, position.y) {
                        if !moved {
                            self.remember_edit();
                            self.change_layout();
                            self.drag = Some(Drag::Block(id, offset, true));
                        }
                        self.graph.nodes[id].placed = Some(position);
                    }
                    move_cursor();
                }
                None => {}
            },
            _ if cursor.y < TOP * dpi / 96 => {}
            0x207 if self.drag.is_none() => {
                self.focus();
                self.start_pan(cursor, 0x208);
            }
            0x201 if self.drag.is_some() => {}
            0x201 => {
                unsafe { win::SetFocus(self.hwnd) };
                if let Some(id) = hit {
                    let position = positions[id];
                    if let Some(reference) = self.reference_at(id, p, position).cloned() {
                        self.follow_reference(owner, reference);
                        return Ok(());
                    }
                    let node = &self.graph.nodes[id];
                    let x = p.x - position.x;
                    let y = p.y - position.y;
                    if (10..=34).contains(&y) {
                        if (WIDTH - 28..=WIDTH - 5).contains(&x) {
                            return self.add(Some(id), p, cursor);
                        }
                        if !node.outline.is_empty() && (WIDTH - 54..=WIDTH - 31).contains(&x) {
                            self.remember_edit();
                            self.graph.nodes[id].expanded = !self.graph.nodes[id].expanded;
                            self.change_layout();
                            self.selected = id;
                            self.scroll = self.scroll.min(self.max_scroll());
                            return Ok(());
                        }
                    }
                    self.selected = id;
                    self.drag = Some(if near(node.output(position), p) {
                        Drag::Arrow(id, p)
                    } else {
                        move_cursor();
                        Drag::Block(
                            id,
                            Point {
                                x: p.x - position.x,
                                y: p.y - position.y,
                            },
                            false,
                        )
                    });
                } else {
                    self.start_pan(cursor, 0x202);
                    return Ok(());
                }
                if self.drag.is_some() {
                    unsafe { SetCapture(self.hwnd) };
                }
            }
            0x203 => {
                if let Some(id) = hit {
                    self.edit(owner, target, id)?;
                }
            }
            0x205 => {
                if let Some(id) = hit {
                    self.selected = id;
                    let mut items = Vec::new();
                    if id != 0 {
                        items.extend([(1, text::OPTIONS.get()), (2, text::REMOVE_BLOCK.get())]);
                    }
                    if self.graph.nodes[id].next.is_some() {
                        items.push((3, text::REMOVE_ARROW.get()));
                    }
                    items.push((4, text::ADD_BLOCK.get()));
                    match popup(self.hwnd, cursor, &items)? {
                        1 => self.edit(owner, target, id)?,
                        2 => self.remove_selected(),
                        3 => {
                            self.remember_edit();
                            self.graph.nodes[id].next = None;
                            self.dirty = true;
                        }
                        4 => self.add(Some(id), p, cursor)?,
                        _ => {}
                    }
                } else {
                    self.add(None, p, cursor)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

fn near(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() <= 10 && (a.y - b.y).abs() <= 9
}

fn pan_cursor() {
    unsafe { SetCursor(win::LoadCursorW(0, 32649 as *const u16)) };
}

fn move_cursor() {
    unsafe { SetCursor(win::LoadCursorW(0, 32646 as *const u16)) };
}

fn popup(hwnd: Handle, mut p: Point, items: &[(usize, &str)]) -> Result<u32> {
    let menu = unsafe { win::CreatePopupMenu() };
    win::require(menu != 0, "CreatePopupMenu")?;
    let result = (|| {
        for &(id, label) in items {
            win::require(
                unsafe { win::AppendMenuW(menu, 0, id, win::wide(label).as_ptr()) } != 0,
                "AppendMenuW",
            )?;
        }
        win::require(
            unsafe { ClientToScreen(hwnd, &mut p) } != 0,
            "ClientToScreen",
        )?;
        Ok(unsafe { TrackPopupMenu(menu, 0x180, p.x, p.y, 0, hwnd, ptr::null()) })
    })();
    unsafe { DestroyMenu(menu) };
    result
}

#[repr(C)]
struct Paint {
    dc: Handle,
    erase: i32,
    rect: Rect,
    restore: i32,
    update: i32,
    reserved: [u8; 32],
}

#[link(name = "user32")]
unsafe extern "system" {
    fn BeginPaint(hwnd: Handle, paint: *mut Paint) -> Handle;
    fn EndPaint(hwnd: Handle, paint: *const Paint) -> i32;
    fn InvalidateRect(hwnd: Handle, rect: *const Rect, erase: i32) -> i32;
    fn FillRect(dc: Handle, rect: *const Rect, brush: Handle) -> i32;
    fn DrawTextW(dc: Handle, text: *const u16, len: i32, rect: *mut Rect, flags: u32) -> i32;
    fn SetCapture(hwnd: Handle) -> Handle;
    fn SetCursor(cursor: Handle) -> Handle;
    fn ReleaseCapture() -> i32;
    fn ClientToScreen(hwnd: Handle, point: *mut Point) -> i32;
    fn TrackPopupMenu(
        menu: Handle,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: Handle,
        rect: *const Rect,
    ) -> u32;
    fn DestroyMenu(menu: Handle) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn SetDCBrushColor(dc: Handle, rgb: u32) -> u32;
    fn SetDCPenColor(dc: Handle, rgb: u32) -> u32;
    fn SetBkMode(dc: Handle, mode: i32) -> i32;
    fn SetTextColor(dc: Handle, rgb: u32) -> u32;
    fn Polyline(dc: Handle, points: *const Point, count: i32) -> i32;
    fn Ellipse(dc: Handle, left: i32, top: i32, right: i32, bottom: i32) -> i32;
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn DeleteDC(dc: Handle) -> i32;
    fn CreateCompatibleBitmap(dc: Handle, width: i32, height: i32) -> Handle;
}

fn color(rgb: u32) -> u32 {
    ((rgb & 0xff0000) >> 16) | (rgb & 0xff00) | ((rgb & 0xff) << 16)
}

struct Canvas {
    dc: Handle,
    dpi: i32,
    origin: Point,
}
impl Canvas {
    fn rect(&self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        let scale = |n| n * self.dpi / 96;
        Rect {
            left: scale(x) + self.origin.x,
            top: scale(y) + self.origin.y,
            right: scale(x + w) + self.origin.x,
            bottom: scale(y + h) + self.origin.y,
        }
    }
    fn fill(&self, rect: Rect, rgb: u32) {
        unsafe {
            SetDCBrushColor(self.dc, color(rgb));
            FillRect(self.dc, &rect, win::GetStockObject(18));
        }
    }
    fn text(&self, mut rect: Rect, text: &str, rgb: u32, flags: u32) {
        let text = win::wide(text);
        unsafe {
            SetTextColor(self.dc, color(rgb));
            DrawTextW(
                self.dc,
                text.as_ptr(),
                text.len() as i32 - 1,
                &mut rect,
                flags | 0x8824,
            );
        }
    }
    fn line<const N: usize>(&self, points: [Point; N], rgb: u32) {
        let points = points.map(|p| Point {
            x: p.x * self.dpi / 96 + self.origin.x,
            y: p.y * self.dpi / 96 + self.origin.y,
        });
        unsafe {
            SetDCPenColor(self.dc, color(rgb));
            Polyline(self.dc, points.as_ptr(), N as i32);
        }
    }
    fn arrow(&self, from: Point, to: Point, right: i32, rgb: u32) {
        let mid = if to.y >= from.y + 18 {
            (from.y + to.y) / 2
        } else {
            from.y + 14
        };
        let p = |x, y| Point { x, y };
        if to.y >= from.y + 18 {
            self.line([from, p(from.x, mid), p(to.x, mid), to], rgb);
        } else {
            let outside = right + 12;
            self.line(
                [
                    from,
                    p(from.x, mid),
                    p(outside, mid),
                    p(outside, to.y - 14),
                    p(to.x, to.y - 14),
                    to,
                ],
                rgb,
            );
        }
        self.line([p(to.x - 4, to.y - 6), to, p(to.x + 4, to.y - 6)], rgb);
    }
    fn port(&self, p: Point) {
        let r = self.rect(p.x - 4, p.y - 4, 9, 9);
        unsafe {
            SetDCPenColor(self.dc, color(0x275caa));
            SetDCBrushColor(self.dc, color(0xffffff));
            Ellipse(self.dc, r.left, r.top, r.right, r.bottom);
        }
    }

    fn step_marker(&self, kind: StepKind, x: i32, y: i32) {
        let (_, _, ink) = kind.colors();
        let p = |x, y| Point { x, y };
        match kind {
            StepKind::Condition => self.line(
                [
                    p(x - 5, y),
                    p(x, y - 5),
                    p(x + 5, y),
                    p(x, y + 5),
                    p(x - 5, y),
                ],
                ink,
            ),
            StepKind::Branch => self.line(
                [
                    p(x - 5, y),
                    p(x, y),
                    p(x + 4, y - 4),
                    p(x, y),
                    p(x + 4, y + 4),
                ],
                ink,
            ),
            StepKind::End => self.fill(self.rect(x - 3, y - 3, 7, 7), ink),
            StepKind::Scope => {
                self.fill(self.rect(x - 5, y - 4, 11, 9), ink);
                self.fill(self.rect(x - 3, y - 2, 7, 5), kind.colors().1);
            }
            StepKind::Command => self.fill(self.rect(x - 4, y - 1, 9, 3), ink),
        }
    }

    fn draw_step(&self, row: &OutlineRow, x: i32, y: i32) {
        let (border, fill, ink) = row.kind.colors();
        let (label, detail) = row.label();
        let mid = y + ROW_HEIGHT / 2;
        let card = y + STEP_PAD;
        let width = row.card_width();
        self.fill(self.rect(x, card, width, 32), border);
        self.fill(self.rect(x + 1, card + 1, width - 2, 30), fill);
        self.step_marker(row.kind, x + 13, mid);
        let label_width = if detail.is_empty() {
            width - 34
        } else {
            (label.chars().count() as i32 * 8 + 8).clamp(31, 122)
        };
        self.text(self.rect(x + 24, card, label_width, 32), label, ink, 0);
        if !detail.is_empty() {
            let detail_x = 28 + label_width;
            self.fill(self.rect(x + detail_x - 5, card + 7, 1, 18), border);
            self.text(
                self.rect(x + detail_x, card, width - detail_x - 8, 32),
                detail,
                0x17263c,
                0,
            );
        }
        if let Some(reference) = &row.reference {
            self.draw_reference(reference, x + width, mid);
        }
    }

    fn draw_reference(&self, reference: &SourceReference, x: i32, y: i32) {
        let ink = 0x63428e;
        self.line([Point { x, y }, Point { x: x + 8, y }], ink);
        self.fill(self.rect(x + 8, y - 11, REFERENCE_WIDTH, 22), 0xb29bd2);
        self.fill(self.rect(x + 9, y - 10, REFERENCE_WIDTH - 2, 20), 0xf6efff);
        let target = match reference.kind {
            ReferenceKind::Subroutine => "SUB",
            ReferenceKind::Jump => text::JUMP_LABEL.get(),
            ReferenceKind::Thread => "THREAD",
        };
        self.text(
            self.rect(x + 14, y - 11, REFERENCE_WIDTH - 12, 22),
            &format!("↗ {target} {}", reference.name),
            ink,
            0,
        );
    }

    fn draw_outline(&self, node: &Node, origin: Point, first: usize, last: usize) {
        let p = |x, y| Point { x, y };
        let exit = node.outline.len() + 1;
        let end = origin.y + HEIGHT + node.extra_height();
        let lane_start = origin.x + node.outline_width + 26;
        let label_x = origin.x + node.width() - 112;
        self.fill(
            self.rect(
                origin.x,
                origin.y + HEIGHT,
                node.width(),
                node.extra_height(),
            ),
            0xd6e0ed,
        );
        self.fill(
            self.rect(
                origin.x + 1,
                origin.y + HEIGHT + 1,
                node.width() - 2,
                node.extra_height() - 2,
            ),
            0xf9fbff,
        );
        let card = |index| match index {
            0 => (origin.x, WIDTH, WIDTH, origin.y, HEIGHT),
            index if index == exit => (origin.x + WIDTH / 2, 0, 0, end, 0),
            index => {
                let row: &OutlineRow = &node.outline[index - 1];
                (
                    origin.x + row.inset(),
                    row.card_width(),
                    row.width(),
                    origin.y + step_top(index) + STEP_PAD,
                    32,
                )
            }
        };
        for route in &node.routes {
            if route.from.max(route.to) < first || route.from.min(route.to) > last + 1 {
                continue;
            }
            let (from_x, from_width, from_total, from_y, from_height) = card(route.from);
            let (to_x, to_width, to_total, to_y, to_height) = card(route.to);
            let (ink, label) = route.kind.style();
            if let Some(lane) = route.lane {
                let lane = lane_start + lane as i32 * ROUTE_PITCH;
                let from = p(from_x + from_total, from_y + from_height / 2 + 5);
                let to = if route.to == exit {
                    p(to_x, to_y - 9)
                } else {
                    p(to_x + to_total, to_y + to_height / 2 - 5)
                };
                self.line([from, p(lane, from.y), p(lane, to.y), to], ink);
                if route.to == exit {
                    self.line([to, p(to.x, end)], ink);
                    self.line(
                        [p(to.x - 4, end - 6), p(to.x, end), p(to.x + 4, end - 6)],
                        ink,
                    );
                } else {
                    self.line([p(to.x + 6, to.y - 4), to, p(to.x + 6, to.y + 4)], ink);
                }
                if !label.is_empty() {
                    self.line([p(lane, from.y), p(label_x - 4, from.y)], ink);
                    self.text(self.rect(label_x, from.y - 9, 106, 18), label, ink, 0);
                }
            } else {
                let from = p(from_x + from_width / 2, from_y + from_height);
                let to = p(to_x + to_width / 2, to_y);
                self.arrow(from, to, (from_x + from_total).max(to_x + to_total), ink);
                if !label.is_empty() {
                    self.text(
                        self.rect(from.x.max(to.x) + 7, (from.y + to.y) / 2 - 9, 60, 18),
                        label,
                        ink,
                        0,
                    );
                }
            }
        }
        for (index, row) in node.outline.iter().enumerate().take(last).skip(first) {
            self.draw_step(row, origin.x + row.inset(), origin.y + step_top(index + 1));
        }
    }

    fn draw_legend(&self) {
        self.text(self.rect(15, 50, 54, 20), text::LEGEND.get(), 0x52667e, 0);
        let mut x = 76;
        for (kind, name, width) in [
            (StepKind::Command, text::COMMAND.get(), 84),
            (StepKind::Condition, text::CONDITION.get(), 86),
            (StepKind::Branch, text::BRANCH.get(), 66),
            (StepKind::Scope, text::BLOCK.get(), 62),
            (StepKind::End, text::END.get(), 68),
        ] {
            let (border, fill, ink) = kind.colors();
            self.fill(self.rect(x, 48, width, 23), border);
            self.fill(self.rect(x + 1, 49, width - 2, 21), fill);
            self.step_marker(kind, x + 12, 59);
            self.text(self.rect(x + 22, 48, width - 25, 23), name, ink, 0);
            x += width + 7;
        }
        let mut x = 76;
        for (kind, text, width) in [
            (EdgeKind::Next, text::NEXT_STEP.get(), 125),
            (EdgeKind::Yes, text::YES.get(), 52),
            (EdgeKind::No, text::NO.get(), 57),
            (EdgeKind::Repeat, text::REPEAT.get(), 76),
            (EdgeKind::Choice, text::CHOICE_OR_JUMP.get(), 121),
        ] {
            let (ink, _) = kind.style();
            let end = x + 16;
            self.line([Point { x, y: 84 }, Point { x: end, y: 84 }], ink);
            self.line(
                [
                    Point { x: end - 5, y: 81 },
                    Point { x: end, y: 84 },
                    Point { x: end - 5, y: 87 },
                ],
                ink,
            );
            self.text(self.rect(x + 22, 74, width - 22, 20), text, ink, 0);
            x += width;
        }
        self.text(
            self.rect(x + 7, 74, 177, 20),
            text::GO_TO_DEFINITION.get(),
            0x63428e,
            0,
        );
    }
}

impl View {
    fn draw(&self, dc: Handle, area: Rect) {
        let dpi = self.dpi();
        let width = area.right * 96 / dpi;
        unsafe {
            win::SelectObject(dc, win::GetStockObject(17));
            win::SelectObject(dc, win::GetStockObject(18));
            win::SelectObject(dc, win::GetStockObject(19));
            SetBkMode(dc, 1);
        }
        let mut c = Canvas {
            dc,
            dpi: self.scale(),
            origin: Point {
                x: -self.scroll_x * self.scale() / 96,
                y: TOP * dpi / 96 - self.scroll * self.scale() / 96,
            },
        };
        let font = super::theme::ui_font(c.dpi, 400);
        let previous = if font != 0 {
            unsafe { win::SelectObject(dc, font) }
        } else {
            0
        };
        c.fill(area, super::theme::CHROME);
        let (selection_ink, selection_fill) = super::theme::selection_colors();
        let positions = self.graph.positions();
        let viewport = self.viewport();
        for (id, node) in self.graph.nodes.iter().enumerate() {
            if let Some(next) = node.next {
                c.arrow(
                    node.output(positions[id]),
                    Node::input(positions[next]),
                    (positions[id].x + node.width())
                        .max(positions[next].x + self.graph.nodes[next].width()),
                    if id == self.selected {
                        0x275caa
                    } else {
                        0x657895
                    },
                );
            }
        }
        if let Some(Drag::Arrow(id, end)) = self.drag {
            let target = self
                .hit(end, &positions)
                .filter(|&target| target != 0 && target != id);
            c.arrow(
                self.graph.nodes[id].output(positions[id]),
                target.map_or(end, |target| Node::input(positions[target])),
                (positions[id].x + self.graph.nodes[id].width()).max(
                    target.map_or(end.x, |target| {
                        positions[target].x + self.graph.nodes[target].width()
                    }),
                ),
                0x275caa,
            );
        }
        for (id, node) in self.graph.nodes.iter().enumerate() {
            let Point { x, y } = positions[id];
            let extra = node.extra_height();
            let expandable = !node.outline.is_empty();
            if y + HEIGHT + extra < self.scroll || y > self.scroll + viewport.y {
                continue;
            }
            let selected = id == self.selected;
            if extra > 0 {
                let top = y + step_top(1);
                let first = ((self.scroll - top).max(0) / ROW_HEIGHT) as usize;
                let last = ((self.scroll + viewport.y - top).max(0) / ROW_HEIGHT + 1) as usize;
                c.draw_outline(node, Point { x, y }, first, last);
            }
            let (border, fill, ink) = node.kind.colors();
            c.fill(
                c.rect(x, y, WIDTH, HEIGHT),
                if selected { selection_ink } else { border },
            );
            c.fill(
                c.rect(x + 1, y + 1, WIDTH - 2, HEIGHT - 2),
                if selected {
                    selection_fill
                } else if id == 0 {
                    0xeaf2ff
                } else {
                    fill
                },
            );
            if selected {
                c.fill(c.rect(x, y, 4, HEIGHT), selection_ink);
            }
            if id != 0 {
                c.step_marker(node.kind, x + 16, y + 17);
            }
            let label_x = if id == 0 { 12 } else { 27 };
            c.text(
                c.rect(
                    x + label_x,
                    y + 5,
                    WIDTH - label_x - if expandable { 57 } else { 31 },
                    22,
                ),
                node.action.title(),
                if selected { selection_ink } else { ink },
                0,
            );
            c.text(
                c.rect(x + 12, y + 26, WIDTH - 24, 21),
                &node.action.detail(),
                if selected {
                    selection_ink
                } else {
                    super::theme::MUTED
                },
                0,
            );
            c.fill(c.rect(x + WIDTH - 28, y + 10, 23, 24), 0xe1ecfc);
            c.text(c.rect(x + WIDTH - 28, y + 10, 23, 24), "+", 0x164682, 1);
            if let Some(reference) = &node.reference {
                c.draw_reference(reference, x + WIDTH, y + HEIGHT / 2);
            }
            if expandable {
                let button = c.rect(x + WIDTH - 54, y + 10, 23, 24);
                c.fill(button, 0xe1ecfc);
                c.text(button, if node.expanded { "▾" } else { "▸" }, 0x164682, 1);
            }
            if id != 0 {
                c.port(Node::input(positions[id]));
            }
            c.port(node.output(positions[id]));
        }
        if font != 0 {
            unsafe {
                win::SelectObject(dc, previous);
                win::DeleteObject(font);
            }
        }
        c.dpi = dpi;
        c.origin = Point::default();
        c.fill(c.rect(0, 0, width + 1, TOP), super::theme::SURFACE);
        c.fill(c.rect(0, TOP - 1, width + 1, 1), super::theme::BORDER);
        let header_font = super::theme::ui_font(dpi, 400);
        let previous = if header_font != 0 {
            unsafe { win::SelectObject(dc, header_font) }
        } else {
            0
        };
        if self
            .graph
            .nodes
            .iter()
            .any(|node| node.expanded && !node.outline.is_empty())
        {
            c.draw_legend();
        } else {
            let hint = if self.graph.nodes.len() == 1 {
                text::FIRST_BLOCK_HINT
            } else {
                text::DRAG_BLOCK_HINT
            };
            c.text(
                c.rect(15, 48, width - 30, 21),
                hint.get(),
                super::theme::INK,
                0,
            );
            c.text(
                c.rect(15, 73, width - 30, 21),
                text::ZOOM_HINT.get(),
                super::theme::MUTED,
                0,
            );
        }
        if header_font != 0 {
            unsafe {
                win::SelectObject(dc, previous);
                win::DeleteObject(header_font);
            }
        }
    }

    fn paint(&self) {
        let mut paint: Paint = unsafe { std::mem::zeroed() };
        let dc = unsafe { BeginPaint(self.hwnd, &mut paint) };
        if dc != 0
            && let Ok(area) = win::rect(self.hwnd, true)
        {
            let buffer = unsafe { CreateCompatibleDC(dc) };
            let bitmap = unsafe { CreateCompatibleBitmap(dc, area.right, area.bottom) };
            if buffer != 0 && bitmap != 0 {
                let previous = unsafe { win::SelectObject(buffer, bitmap) };
                self.draw(buffer, area);
                unsafe {
                    win::BitBlt(dc, 0, 0, area.right, area.bottom, buffer, 0, 0, 0x00cc0020);
                    win::SelectObject(buffer, previous);
                }
            } else {
                self.draw(dc, area);
            }
            unsafe {
                if bitmap != 0 {
                    win::DeleteObject(bitmap);
                }
                if buffer != 0 {
                    DeleteDC(buffer);
                }
            }
        }
        unsafe { EndPaint(self.hwnd, &paint) };
    }
}

unsafe extern "system" fn canvas_proc(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    if message == 0x14 {
        return 1;
    }
    if message == 0x2b
        && matches!(
            w as u16,
            ADD | EDIT_BLOCK | BACK | ZOOM_OUT | ZOOM_RESET | ZOOM_IN | REMOVE
        )
    {
        return editor_view::draw_flow_button(l, w == usize::from(REMOVE));
    }
    let remove = (message == 0x100 && w == 0x2e) || (message == 0x111 && w == usize::from(REMOVE));
    let back = message == 0x111 && w == usize::from(BACK);
    let add = message == 0x111 && w == usize::from(ADD);
    let edit = message == 0x111 && w == usize::from(EDIT_BLOCK);
    let zoom = match (message, w & 0xffff) {
        (0x111, id) if id == usize::from(ZOOM_OUT) => Some(-1),
        (0x111, id) if id == usize::from(ZOOM_RESET) => Some(0),
        (0x111, id) if id == usize::from(ZOOM_IN) => Some(1),
        (0x20a, flags) if flags & 8 != 0 && w >> 16 != 0 => {
            Some(((w >> 16) as i16).signum() as i32)
        }
        _ => None,
    };
    let block_key = message == 0x100
        && matches!(w, 0x26 | 0x28 | 0x0d)
        && unsafe { win::GetKeyState(17) >= 0 && win::GetKeyState(16) >= 0 };
    if block_key
        || add
        || edit
        || remove
        || back
        || zoom.is_some()
        || matches!(
            message,
            0x0f | 0x200..=0x203 | 0x205 | 0x207 | 0x208 | 0x20a | 0x215
        )
    {
        let handled = super::EDITOR.with(|state| {
            let Ok(mut state) = state.try_borrow_mut() else {
                return false;
            };
            let Some(editor) = state.as_mut() else {
                return false;
            };
            let Editor {
                hwnd: owner,
                flow,
                job,
                recording,
                target,
                ..
            } = editor;
            let owner = *owner;
            let mut cursor = Point {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            if message == 0x20a {
                unsafe { win::ScreenToClient(hwnd, &mut cursor) };
            }
            if message == 0x0f {
                flow.paint();
            } else if back && flow.drag.is_none() {
                flow.go_back();
                flow.update_actions(job.is_none() && !*recording);
                flow.refresh();
            } else if let Some(step) = zoom {
                if flow.drag.is_none() {
                    let next = if step == 0 {
                        100
                    } else {
                        flow.zoom + step * ZOOM_STEP
                    };
                    flow.set_zoom(next, (message == 0x20a).then_some(cursor), step == 0);
                    flow.focus();
                }
            } else if job.is_none() && !*recording {
                let was_modified = flow.is_modified();
                let result = if remove {
                    flow.focus();
                    flow.remove_selected();
                    Ok(())
                } else if add || edit || block_key {
                    if flow.drag.is_some() {
                        Ok(())
                    } else if add {
                        flow.focus();
                        let anchor = Point {
                            x: 14 * flow.dpi() / 96,
                            y: 39 * flow.dpi() / 96,
                        };
                        flow.add(Some(flow.selected), Point::default(), anchor)
                    } else if edit || w == 0x0d {
                        flow.focus();
                        flow.edit(owner, *target, flow.selected)
                    } else {
                        flow.select_connected(w == 0x28);
                        Ok(())
                    }
                } else {
                    flow.mouse(owner, *target, message, w, cursor)
                };
                flow.refresh();
                flow.update_actions(true);
                if flow.dirty {
                    if let Ok(text) = flow.source() {
                        if let Err(message) = editor.apply_flow(text) {
                            super::error(owner, &message);
                        }
                    } else {
                        editor.flow.graph.locations.clear();
                        editor.caption();
                    }
                } else if flow.is_modified() != was_modified {
                    editor.caption();
                }
                if let Err(message) = result {
                    super::error(owner, &message);
                }
            }
            true
        });
        if handled {
            return 0;
        }
    }
    unsafe { win::DefWindowProcW(hwnd, message, w, l) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn flow_toolbar_fits_a_narrow_window_and_reflects_the_selection() {
        register("CmsDeskFlowToolbarTest", win::DefWindowProcW, 0, 0).unwrap();
        let window =
            super::super::top_window("CmsDeskFlowToolbarTest", "", 0, 640, 480, 0).unwrap();
        let mut view = View::new(window).unwrap();
        view.layout(620 * view.dpi() / 96, 0, 350);
        let add = win::rect(view.add_button, false).unwrap();
        let edit = win::rect(view.edit_button, false).unwrap();
        let back = win::rect(view.back_button, false).unwrap();
        assert!(add.right <= edit.left && edit.right <= back.left);
        let enabled = |button| unsafe { super::super::IsWindowEnabled(button) != 0 };
        view.update_actions(true);
        assert!(enabled(view.add_button) && !enabled(view.edit_button));
        view.selected = view
            .graph
            .insert(Some(0), Action::Wait(1), Point::default());
        view.update_actions(true);
        assert!(enabled(view.edit_button) && enabled(view.delete));
        view.update_actions(false);
        assert!(!enabled(view.add_button) && !enabled(view.edit_button) && !enabled(view.delete));
        unsafe { win::DestroyWindow(window) };
    }

    #[test]
    fn keyboard_selection_follows_links_and_reveals_moved_blocks() {
        register("CmsDeskFlowKeysTest", win::DefWindowProcW, 0, 0).unwrap();
        let window = super::super::top_window("CmsDeskFlowKeysTest", "", 0, 800, 600, 0).unwrap();
        let mut view = View::new(window).unwrap();
        view.layout(800, 0, 600);
        view.zoom = 150;
        let near = Point { x: 100, y: 120 };
        let far = Point { x: 2400, y: 3200 };
        let last = view.graph.insert(Some(0), Action::Wait(1), near);
        let first = view.graph.insert(Some(0), Action::Wait(2), far);
        view.select_connected(false);
        assert_eq!(view.selected, 0);
        view.select_connected(true);
        assert_eq!(view.selected, first);
        let viewport = view.viewport();
        assert_eq!(view.scroll_x + viewport.x, far.x + WIDTH);
        assert_eq!(view.scroll + viewport.y, far.y + HEIGHT);
        view.select_connected(true);
        view.select_connected(true);
        assert_eq!(view.selected, last);
        assert_eq!((view.scroll_x, view.scroll), (near.x, near.y));
        view.select_connected(false);
        assert_eq!(view.selected, first);
        assert!(!view.is_modified());
        unsafe { win::DestroyWindow(window) };
    }

    #[test]
    fn nested_routes_follow_branches_joins_and_loop_exits() {
        let source = concat!(
            "SUB(run_profile, $profile)\n",
            "SWITCH($profile)\n",
            "CASE(0)\nPRINT(0)\n",
            "CASE(1)\nPRINT(1)\n",
            "END_SWITCH\n",
            "IF($profile)\n",
            "WHILE(1)\n",
            "PRINT(2)\nBREAK\nEND_CYC\n",
            "ELSE\nPRINT(3)\nEND_IF\n",
            "END_SUB\n",
            "run_profile(0)\n",
        );
        let graph = Graph::from_source(source, Path::new("routes.cms")).unwrap();
        let block = &graph.nodes[1];
        let edge = |from, to, kind| {
            block
                .routes
                .iter()
                .find(|route| route.from == from && route.to == to && route.kind == kind)
        };
        let first_case = edge(1, 2, EdgeKind::Choice).unwrap();
        let second_case = edge(1, 4, EdgeKind::Choice).unwrap();
        assert!(first_case.lane.is_some());
        assert_eq!(first_case.lane, second_case.lane);
        assert!(edge(1, 6, EdgeKind::Unmatched).is_some());
        assert!(edge(3, 6, EdgeKind::Next).is_some());
        assert!(edge(3, 4, EdgeKind::Next).is_none());
        assert!(edge(5, 6, EdgeKind::Next).is_some());
        assert!(edge(7, 8, EdgeKind::Yes).is_some());
        assert!(edge(7, 12, EdgeKind::No).is_some());
        assert!(edge(8, 14, EdgeKind::No).is_some());
        assert!(edge(10, 14, EdgeKind::Jump).is_some());
        assert!(edge(11, 8, EdgeKind::Repeat).is_some());
        assert!(edge(13, 14, EdgeKind::Next).is_some());
        assert!(!block.routes.iter().any(|route| route.from == 15));
        assert_eq!(
            graph
                .resolve(graph.nodes[2].reference.as_ref().unwrap())
                .unwrap()
                .node,
            1
        );
        assert!(source.lines().eq(graph.source().unwrap().lines()));
    }

    #[test]
    fn reference_navigation_tracks_scope_and_source_edits() {
        let path = Path::new("references.cms");
        let source = concat!(
            "THREAD(one, 0)\nSUB(helper)\nPRINT(1)\nEND_SUB\nhelper()\nEND_THREAD\n",
            "THREAD(two, 0)\nSUB(helper)\nPRINT(2)\nEND_SUB\n",
            "again:\nGOSUB(helper)\nGOTO(again)\nEND_THREAD\nSETTHREAD(two, 1)\n",
        );
        let mut graph = Graph::from_source(source, path).unwrap();
        let check = |graph: &Graph| {
            let second = &graph.nodes[2];
            let from_call = second.outline[4].reference.as_ref().unwrap();
            let location = graph.resolve(from_call).unwrap();
            assert_eq!((location.node, location.step), (2, 1));
            assert_eq!(from_call.kind, ReferenceKind::Subroutine);
            let from_jump = second.outline[5].reference.as_ref().unwrap();
            assert_eq!(graph.resolve(from_jump).unwrap().step, 4);
            assert!(
                second
                    .routes
                    .iter()
                    .any(|r| r.from == 6 && r.to == 4 && r.kind == EdgeKind::Jump)
            );
            assert!(second.routes.iter().any(|r| r.from == 0 && r.to == 4));
            assert_eq!(
                graph
                    .resolve(graph.nodes[3].reference.as_ref().unwrap())
                    .unwrap()
                    .node,
                2
            );
        };
        check(&graph);
        graph.nodes[1].leading.push_str("// shift source lines\r\n");
        graph.refresh_layout(&graph.source().unwrap(), path);
        check(&graph);
    }

    #[test]
    fn outline_follows_compiled_nesting_and_keeps_original_code() {
        let path = Path::new("outline.cms");
        let source = concat!(
            "#define REPEAT:WHILE\n",
            "REPEAT(1)\n",
            "IF(1)\n",
            "PRINT(\"https://example.com\") // actual comment\n",
            "ELSE\n",
            "SWITCH(1)\n",
            "CASE(1)\n",
            "WAITMS(10)\n",
            "DEFAULT\n",
            "WAITMS(20)\n",
            "END_SWITCH\n",
            "END_IF\n",
            "END_CYC\n",
            "WAITMS(1)\n",
        );
        let mut graph = Graph::from_source(source, path).unwrap();
        assert_eq!(graph.nodes.len(), 4);
        let block = &graph.nodes[2];
        assert_eq!(block.action.title(), "WHILE");
        assert_eq!(block.kind, StepKind::Condition);
        assert_eq!(block.outline[0].kind, StepKind::Condition);
        assert_eq!(block.outline[1].kind, StepKind::Command);
        assert_eq!(
            block.outline[1].label(),
            ("PRINT", "(\"https://example.com\")")
        );
        assert_eq!(block.outline[2].kind, StepKind::Branch);
        assert_eq!(block.outline[2].label(), ("Else", ""));
        assert_eq!(block.outline[6].label(), ("Default", ""));
        assert_eq!(block.outline[10].kind, StepKind::End);
        assert_eq!(
            block
                .outline
                .iter()
                .map(|row| (row.depth, row.code.as_str()))
                .collect::<Vec<_>>(),
            [
                (1, "IF(1)"),
                (2, "PRINT(\"https://example.com\") // actual comment"),
                (1, "ELSE"),
                (2, "SWITCH(1)"),
                (3, "CASE(1)"),
                (4, "WAITMS(10)"),
                (3, "DEFAULT"),
                (4, "WAITMS(20)"),
                (2, "END_SWITCH"),
                (1, "END_IF"),
                (0, "END_CYC"),
            ]
        );
        assert_eq!(
            graph.positions()[3].y,
            graph.nodes[3].position.y + block.extra_height()
        );
        graph.nodes[2].expanded = false;
        assert_eq!(graph.positions()[3].y, graph.nodes[3].position.y);
        assert!(source.lines().eq(graph.source().unwrap().lines()));
    }

    #[test]
    fn dragging_an_expanded_block_moves_its_outline_and_ports_without_reflowing_neighbors() {
        super::super::register("CmsDeskFlowDragTest", win::DefWindowProcW, 0, 0).unwrap();
        let window = super::super::top_window("CmsDeskFlowDragTest", "", 0, 1000, 800, 0).unwrap();
        let mut view = View::new(window).unwrap();
        view.load(
            "IF(1)\r\nPRINT(1)\r\nEND_IF\r\nWAITMS(20)\r\n".into(),
            Path::new("drag.cms"),
        )
        .unwrap();
        let source = view.source().unwrap();
        let original = view.graph.positions();
        view.zoom = 150;
        view.scroll = 40;
        view.scroll_x = 30;
        let scale = view.scale();
        let grab = Point {
            x: (original[1].x + 50 - view.scroll_x) * scale / 96,
            y: (original[1].y + step_top(1) + 25 - view.scroll) * scale / 96
                + TOP * view.dpi() / 96,
        };
        let drop = Point {
            x: grab.x + 2 * scale,
            y: grab.y + 4 * scale,
        };
        view.mouse(window, (0, 0), 0x201, 1, grab).unwrap();
        assert!(matches!(view.drag, Some(Drag::Block(1, _, false))));
        let halfway = Point {
            x: (grab.x + drop.x) / 2,
            y: (grab.y + drop.y) / 2,
        };
        view.mouse(window, (0, 0), 0x200, 1, halfway).unwrap();
        view.mouse(window, (0, 0), 0x200, 1, drop).unwrap();
        view.mouse(window, (0, 0), 0x202, 0, drop).unwrap();
        assert!(view.drag.is_none());

        let moved = view.graph.positions();
        let xy = |point: Point| (point.x, point.y);
        assert_eq!(xy(moved[0]), xy(original[0]));
        assert_eq!(xy(moved[2]), xy(original[2]));
        assert_eq!(xy(moved[1]), (original[1].x + 192, original[1].y + 384));
        assert_eq!(
            xy(Node::input(moved[1])),
            (moved[1].x + WIDTH / 2, moved[1].y)
        );
        assert_eq!(
            view.graph.nodes[1].output(moved[1]).y,
            moved[1].y + HEIGHT + view.graph.nodes[1].extra_height()
        );
        assert!(!view.dirty);
        assert!(view.is_modified());
        assert_eq!(view.source().unwrap(), source);
        view.undo();
        assert_eq!(xy(view.graph.positions()[1]), xy(original[1]));
        assert!(!view.is_modified());
        assert!(view.undo.is_empty());
        unsafe { win::DestroyWindow(window) };
    }

    #[test]
    fn editor_undo_restores_graph_and_preserves_earlier_code_undo() {
        let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
        assert_ne!(library, 0);
        register("CmsDeskFlowUndoTest", win::DefWindowProcW, 0, 0).unwrap();
        let window = super::super::top_window("CmsDeskFlowUndoTest", "", 0, 1000, 800, 0).unwrap();
        let mut editor = Editor::new(window, String::new()).unwrap();
        let original = "WAITMS(10)\r\nWAITMS(20)\r\n";
        let edited = "WAITMS(10)\r\nWAITMS(25)\r\n";
        editor.set_source(None, original);
        editor.replace_source(edited);
        editor.view.refresh();
        editor.toggle_flow().unwrap();

        editor.flow.selected = 2;
        editor.flow.remove_selected();
        editor.sync_flow().unwrap();
        assert_eq!(editor.flow.source().unwrap(), "WAITMS(10)\r\n");
        editor.toggle_flow().unwrap();
        editor.toggle_flow().unwrap();
        editor.undo().unwrap();
        assert_eq!(editor.flow.source().unwrap(), edited);
        assert_eq!(
            super::super::edit_text(editor.source, language::MAX_SOURCE).unwrap(),
            edited
        );
        assert!(editor.is_modified());

        editor.toggle_flow().unwrap();
        editor.undo().unwrap();
        assert_eq!(
            super::super::edit_text(editor.source, language::MAX_SOURCE).unwrap(),
            original
        );
        assert!(!editor.is_modified());
        unsafe { win::DestroyWindow(window) };
    }

    #[test]
    fn editor_saves_and_reopens_block_layout_in_the_scenario_file() {
        let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
        assert_ne!(library, 0);
        register("CmsDeskFlowSaveTest", win::DefWindowProcW, 0, 0).unwrap();
        let window = super::super::top_window("CmsDeskFlowSaveTest", "", 0, 1000, 800, 0).unwrap();
        let mut editor = Editor::new(window, String::new()).unwrap();
        editor.recent = super::super::RecentFiles::new(None);
        let dir = std::env::temp_dir().join(format!("cmsdesk-flow-save-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("layout.cms");
        let copy = dir.join("copy.cms");
        let source = "IF(1)\r\nPRINT(1)\r\nEND_IF\r\nWAITMS(20)\r\n";
        std::fs::write(&path, source).unwrap();
        editor.load(path.clone()).unwrap();
        editor.toggle_flow().unwrap();
        let xy = |point: Point| (point.x, point.y);
        let start = editor.flow.graph.positions()[1];
        let scale = editor.flow.scale();
        let top = TOP * editor.flow.dpi() / 96;
        let cursor = |x, y| Point {
            x: x * scale / 96,
            y: y * scale / 96 + top,
        };
        let grab = cursor(start.x + 45, start.y + 20);
        let drop = Point {
            x: grab.x + 3 * scale,
            y: grab.y + scale,
        };
        let click = |editor: &mut Editor, msg, point| {
            editor.flow.mouse(window, (0, 0), msg, 0, point).unwrap();
        };
        click(&mut editor, 0x201, grab);
        click(&mut editor, 0x200, drop);
        click(&mut editor, 0x202, drop);
        let moved = editor.flow.graph.positions()[1];
        click(
            &mut editor,
            0x201,
            cursor(moved.x + WIDTH - 43, moved.y + 20),
        );
        assert!(!editor.flow.graph.nodes[1].expanded);
        assert_ne!(xy(moved), xy(start));
        assert!(editor.is_modified());

        assert!(editor.save(false).unwrap());
        assert!(!editor.is_modified());
        let saved = language::read_text(&path).unwrap();
        let (stored_source, layout) = flow_layout::split(&saved);
        assert!(source.lines().eq(stored_source.lines()));
        assert!(layout.is_some());
        let original = language::compile(source, &path).unwrap();
        let compiled = language::compile(&saved, &path).unwrap();
        assert!(
            original
                .code
                .iter()
                .map(|op| op.line)
                .eq(compiled.code.iter().map(|op| op.line))
        );

        std::fs::copy(&path, &copy).unwrap();
        editor.load(copy.clone()).unwrap();
        assert!(editor.save(false).unwrap());
        assert_eq!(language::read_text(&copy).unwrap(), saved);
        let code = super::super::edit_text(editor.source, language::MAX_SOURCE).unwrap();
        assert!(source.lines().eq(code.lines()));
        editor.toggle_flow().unwrap();
        assert_eq!(xy(editor.flow.graph.positions()[1]), xy(moved));
        assert!(!editor.flow.graph.nodes[1].expanded);
        assert!(!editor.is_modified());

        std::fs::write(&copy, saved.replace("WAITMS(20)", "WAITMS(22)")).unwrap();
        editor.load(copy.clone()).unwrap();
        editor.toggle_flow().unwrap();
        assert_eq!(xy(editor.flow.graph.positions()[1]), xy(start));
        assert!(editor.flow.graph.nodes[1].expanded);
        unsafe { win::DestroyWindow(window) };
        std::fs::remove_file(copy).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn local_scenarios_keep_every_step_in_the_outline() {
        fn check_dir(path: &Path) -> usize {
            std::fs::read_dir(path)
                .unwrap()
                .map(|entry| {
                    let path = entry.unwrap().path();
                    if path.is_dir() {
                        return check_dir(&path);
                    }
                    if path.extension().is_none_or(|ext| ext != "cms") {
                        return 0;
                    }
                    let source = language::read_text(&path).unwrap();
                    let graph = Graph::from_source(&source, &path)
                        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
                    let visible = graph.nodes.iter().skip(1).flat_map(|node| {
                        let header = node
                            .original
                            .as_deref()
                            .unwrap()
                            .lines()
                            .next()
                            .unwrap()
                            .trim();
                        std::iter::once(header)
                            .chain(node.outline.iter().map(|row| row.code.as_str()))
                    });
                    let expected = source.lines().map(str::trim).filter(|line| {
                        !line.is_empty() && !line.starts_with("//") && !line.starts_with("#name ")
                    });
                    assert!(visible.eq(expected), "{}", path.display());
                    let output = graph.source().unwrap();
                    assert!(source.lines().eq(output.lines()), "{}", path.display());
                    language::compile(&output, &path).unwrap();
                    1
                })
                .sum()
        }
        if let Some(root) = std::env::var_os("CMSDESK_REFERENCE") {
            let count = check_dir(Path::new(&root));
            println!("{count} reference CMS files mapped and compiled after round trip");
            assert!(count >= 9);
        }
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
        if examples.is_dir() {
            let count = check_dir(&examples);
            println!("{count} CMS examples mapped and compiled after round trip");
        }
    }

    #[test]
    fn code_round_trip_preserves_comments_and_removes_the_selected_command() {
        let path = std::path::Path::new("test.cms");
        let source = "#name \"Проверка\"\r\n\r\nwait (0.5) // полсекунды\r\n// мышь\r\nRCLICK(18, 24) // контекст\r\nLCLICK($_XMOUSE, $_YMOUSE)\r\n";
        let mut graph = Graph::from_source(source, path).unwrap();
        assert_eq!(graph.source().unwrap(), source);
        graph.remove(2);
        assert_eq!(
            graph.source().unwrap(),
            "#name \"Проверка\"\r\n\r\nwait (0.5) // полсекунды\r\n// мышь\r\n// контекст\r\nLCLICK($_XMOUSE, $_YMOUSE)\r\n"
        );
        let structured = Graph::from_source(
            "WAITMS(10)\nIF(1)\nPRINT(\"https://example.com\")\nEND_IF",
            path,
        )
        .unwrap();
        assert_eq!(structured.nodes.len(), 3);
        assert!(
            structured
                .source()
                .unwrap()
                .contains("IF(1)\r\nPRINT(\"https://example.com\")\r\nEND_IF")
        );
        assert_eq!(Graph::from_source("", path).unwrap().source().unwrap(), "");
    }

    #[test]
    fn flow_follows_arrows_and_compiles_to_clickermann() {
        let mut graph = Graph::new();
        let right = graph.insert(
            None,
            Action::Click {
                right: true,
                point: None,
            },
            Point::default(),
        );
        let left = graph.insert(
            Some(right),
            Action::Click {
                right: false,
                point: Some((-5, 20)),
            },
            Point::default(),
        );
        let wait = graph.insert(Some(0), Action::Wait(500), Point::default());
        assert!(graph.source().is_err());
        graph.check_connection(wait, right).unwrap();
        graph.link(wait, right);
        assert!(graph.check_connection(left, wait).is_err());

        let source = graph.source().unwrap();
        assert_eq!(
            source.lines().collect::<Vec<_>>(),
            [
                "WAITMS(500)",
                "RCLICK($_xmouse, $_ymouse)",
                "LCLICK(-5, 20)",
            ]
        );
        assert_eq!(
            super::super::language::compile(&source, std::path::Path::new("flow.cms"))
                .unwrap()
                .code
                .len(),
            3
        );

        let extra = graph.insert(Some(wait), Action::Wait(50), Point::default());
        assert!(
            graph
                .source()
                .unwrap()
                .starts_with("WAITMS(500)\r\nWAITMS(50)\r\n")
        );
        graph.remove(extra);
        assert_eq!(graph.source().unwrap(), source);
        graph.remove(right);
        assert_eq!(graph.source().unwrap(), "WAITMS(500)\r\nLCLICK(-5, 20)\r\n");
    }
}
