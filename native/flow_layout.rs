use crate::localization::text;
use crate::{language::MAX_SOURCE, win};
use std::fmt::Write as _;
use win::Point;

const HEADER: &str = "// CmsDesk layout v1 ";
const BLOCK: &str = "// ";
const END: &str = "// CmsDesk layout end";

pub struct Placement {
    pub index: usize,
    pub position: Point,
    pub placed: Option<Point>,
    pub expanded: bool,
}

pub fn split(text: &str) -> (&str, Option<&str>) {
    let trimmed = text.trim_end_matches(['\r', '\n']);
    if trimmed.lines().next_back() == Some(END)
        && let Some(start) = trimmed.rfind(HEADER)
        && let Some(source) = trimmed[..start].strip_suffix('\n')
        && trimmed[start..].lines().all(|line| line.starts_with(BLOCK))
        && header(&trimmed[start..]).is_some()
    {
        return (
            source.strip_suffix('\r').unwrap_or(source),
            Some(&trimmed[start..]),
        );
    }
    (text, None)
}

fn fingerprint(source: &str) -> crate::language::Result<String> {
    win::md5(source.replace("\r\n", "\n").as_bytes())
}

fn header(footer: &str) -> Option<(&str, usize)> {
    let (hash, count) = footer
        .lines()
        .next()?
        .strip_prefix(HEADER)?
        .split_once(' ')?;
    if hash.len() != 32 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some((hash, count.parse().ok()?))
}

pub fn matches(source: &str, footer: &str) -> bool {
    header(footer).is_some_and(|(hash, _)| fingerprint(source).is_ok_and(|value| value == hash))
}

pub fn placements(source: &str, footer: &str, count: usize) -> Option<Vec<Placement>> {
    let (hash, nodes) = header(footer)?;
    if nodes != count || fingerprint(source).ok()? != hash {
        return None;
    }
    let mut placements: Vec<Placement> = Vec::new();
    let mut lines = footer.lines().skip(1);
    for line in lines.by_ref() {
        if line == END {
            return lines.next().is_none().then_some(placements);
        }
        let mut parts = line.strip_prefix(BLOCK)?.split_whitespace();
        let index: usize = parts.next()?.parse().ok()?;
        if index >= count || placements.last().is_some_and(|last| last.index >= index) {
            return None;
        }
        let position = point(&mut parts)?;
        let expanded = match parts.next()? {
            "1" => true,
            "0" => false,
            _ => return None,
        };
        let placed = if parts.clone().next().is_some() {
            Some(point(&mut parts)?)
        } else {
            None
        };
        if parts.next().is_some() {
            return None;
        }
        placements.push(Placement {
            index,
            position,
            placed,
            expanded,
        });
    }
    None
}

fn point(parts: &mut std::str::SplitWhitespace<'_>) -> Option<Point> {
    let x: i32 = parts.next()?.parse().ok()?;
    let y: i32 = parts.next()?.parse().ok()?;
    ((0..=100_000).contains(&x) && (0..=10_000_000).contains(&y)).then_some(Point { x, y })
}

pub fn write(
    source: String,
    count: usize,
    placements: impl Iterator<Item = Placement>,
) -> crate::language::Result<String> {
    let mut placements = placements.peekable();
    if placements.peek().is_none() {
        return append(source, None);
    }
    let hash = fingerprint(&source)?;
    let mut footer = format!("{HEADER}{hash} {count}\r\n");
    for record in placements {
        let Point { x, y } = record.position;
        write!(
            footer,
            "{BLOCK}{} {x} {y} {}",
            record.index,
            u8::from(record.expanded)
        )
        .unwrap();
        if let Some(Point { x, y }) = record.placed {
            write!(footer, " {x} {y}").unwrap();
        }
        footer.push_str("\r\n");
    }
    footer.push_str(END);
    append(source, Some(&footer))
}

pub fn append(mut source: String, footer: Option<&str>) -> crate::language::Result<String> {
    if let Some(footer) = footer {
        if source.len() + footer.len() + 4 > MAX_SOURCE {
            return Err(text::LAYOUT_TOO_LARGE.get().into());
        }
        source.push_str("\r\n");
        source.push_str(footer);
        source.push_str("\r\n");
    }
    Ok(source)
}
