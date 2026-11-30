use super::canvas::{ClientToScreen, DestroyMenu, ReleaseCapture, SetCapture, TrackPopupMenu};
use super::graph::Drag;
use super::model::{Action, BlockTitle, step_top};
use super::view::{View, move_cursor, near, pan_cursor};
use super::{BLOCK_PITCH, HEIGHT, LIMIT, PAN_LIMIT, REFERENCE_WIDTH, ROW_HEIGHT, TOP, WIDTH};
use crate::dialogs::{Input, dialog};
use crate::language::{Result, SourceReference};
use crate::localization::text;
use crate::win::{self, Handle, Point};
use std::ptr;

impl View {
    pub(crate) fn hit(&self, p: Point, positions: &[Point]) -> Option<usize> {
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
    pub(crate) fn reference_at(
        &self,
        id: usize,
        p: Point,
        position: Point,
    ) -> Option<&SourceReference> {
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

    pub(crate) fn add(&mut self, after: Option<usize>, p: Point, cursor: Point) -> Result<()> {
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
    pub(crate) fn insert_command(&mut self, entry: crate::catalog::Entry) -> Result<()> {
        self.add_entry(Some(self.selected), Point::default(), entry)?;
        self.refresh();
        Ok(())
    }
    pub(crate) fn add_entry(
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
    pub(crate) fn edit(&mut self, owner: Handle, target: (Handle, u32), id: usize) -> Result<()> {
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

    pub(crate) fn mouse(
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
pub(super) fn popup(hwnd: Handle, mut p: Point, items: &[(usize, &str)]) -> Result<u32> {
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
