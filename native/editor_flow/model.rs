use super::routes::{Route, code_and_comment, outline};
use super::{
    DIAGRAM_PAD, END_WIDTH, HEIGHT, MAX_DRAW_DEPTH, NEST_INDENT, REFERENCE_WIDTH, ROUTE_PITCH,
    ROW_HEIGHT, STEP_WIDTH, WIDTH,
};
use crate::language::{SourceLine, SourceReference};
use crate::localization::{Translation, text};
use crate::win::Point;

#[derive(Clone)]
pub(super) enum Action {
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
pub(super) enum BlockTitle {
    Source(String),
    Localized(Translation),
}

impl Action {
    pub(super) fn cms(title: BlockTitle, code: &str) -> Self {
        Self::Cms {
            title,
            code: code.into(),
        }
    }
    pub(super) fn from_code(code: &str) -> Option<Self> {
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
    pub(super) fn title(&self) -> &str {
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
    pub(super) fn detail(&self) -> String {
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
    pub(super) fn command(&self) -> String {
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
pub(super) struct Node {
    pub(super) action: Action,
    pub(super) leading: String,
    pub(super) original: Option<String>,
    pub(super) comment: String,
    pub(super) position: Point,
    pub(super) placed: Option<Point>,
    pub(super) next: Option<usize>,
    pub(super) outline: Vec<OutlineRow>,
    pub(super) outline_width: i32,
    pub(super) routes: Vec<Route>,
    pub(super) diagram_width: i32,
    pub(super) reference: Option<SourceReference>,
    pub(super) kind: StepKind,
    pub(super) expanded: bool,
}
impl Node {
    pub(super) fn new(action: Action, position: Point) -> Self {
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
    pub(super) fn set_draft_outline(&mut self) {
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
    pub(super) fn set_outline(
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
        self.routes = super::routes::routes(root, &self.outline, first_line);
        let lanes = self.routes.iter().filter_map(|route| route.lane).max();
        self.diagram_width =
            self.outline_width + lanes.map_or(0, |lane| 32 + lane as i32 * ROUTE_PITCH + 122);
    }
    pub(super) fn extra_height(&self) -> i32 {
        if self.expanded && !self.outline.is_empty() {
            self.outline.len() as i32 * ROW_HEIGHT + 2 * DIAGRAM_PAD
        } else {
            0
        }
    }
    pub(super) fn width(&self) -> i32 {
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
    pub(super) fn input(position: Point) -> Point {
        Point {
            x: position.x + WIDTH / 2,
            y: position.y,
        }
    }
    pub(super) fn output(&self, position: Point) -> Point {
        Point {
            x: position.x + WIDTH / 2,
            y: position.y + HEIGHT + self.extra_height(),
        }
    }
}

pub(super) fn step_top(step: usize) -> i32 {
    HEIGHT + DIAGRAM_PAD + (step as i32 - 1) * ROW_HEIGHT
}

#[derive(Clone)]
pub(super) struct OutlineRow {
    pub(super) depth: usize,
    pub(super) code: String,
    pub(super) name: String,
    pub(super) kind: StepKind,
    pub(super) source: usize,
    pub(super) reference: Option<SourceReference>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum StepKind {
    Command,
    Condition,
    Scope,
    Branch,
    End,
}

impl StepKind {
    pub(super) fn from_source(line: &SourceLine) -> Self {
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

    pub(super) fn colors(self) -> (u32, u32, u32) {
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
    pub(super) fn inset(&self) -> i32 {
        36 + self.depth.min(MAX_DRAW_DEPTH) as i32 * NEST_INDENT
    }

    pub(super) fn width(&self) -> i32 {
        self.card_width()
            + if self.reference.is_some() {
                8 + REFERENCE_WIDTH
            } else {
                0
            }
    }

    pub(super) fn card_width(&self) -> i32 {
        if self.kind == StepKind::End {
            END_WIDTH
        } else {
            STEP_WIDTH
        }
    }

    pub(super) fn label(&self) -> (&str, &str) {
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
