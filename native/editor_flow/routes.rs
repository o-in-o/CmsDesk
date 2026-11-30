use super::model::{OutlineRow, StepKind};
use crate::language::{ReferenceKind, SourceLine};
use crate::localization::text;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EdgeKind {
    Next,
    Yes,
    No,
    Choice,
    Unmatched,
    Repeat,
    Jump,
}

impl EdgeKind {
    pub(super) fn style(self) -> (u32, &'static str) {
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
pub(super) struct Route {
    pub(super) from: usize,
    pub(super) to: usize,
    pub(super) kind: EdgeKind,
    pub(super) lane: Option<usize>,
}

#[derive(Default)]
pub(super) struct Frame {
    pub(super) start: usize,
    pub(super) arms: Vec<usize>,
    pub(super) breaks: Vec<usize>,
}

pub(super) fn routes(root: &str, rows: &[OutlineRow], first_line: Option<usize>) -> Vec<Route> {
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

pub(super) fn code_and_comment(raw: &str) -> (&str, &str) {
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

pub(super) fn outline<'a>(
    lines: impl IntoIterator<Item = &'a str>,
    layout: &[SourceLine],
) -> Vec<OutlineRow> {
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
