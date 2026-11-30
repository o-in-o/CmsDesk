use super::graph::Drag;
use super::model::{Node, step_top};
use super::paint::{Canvas, Paint};
use super::view::View;
use super::{
    ADD, BACK, EDIT_BLOCK, HEIGHT, REMOVE, ROW_HEIGHT, TOP, WIDTH, ZOOM_IN, ZOOM_OUT, ZOOM_RESET,
    ZOOM_STEP,
};
use crate::gui::{EDITOR, Editor, editor_view, error};
use crate::localization::text;
use crate::win::{self, Handle, Point, Rect};
#[link(name = "user32")]
unsafe extern "system" {
    pub(super) fn BeginPaint(hwnd: Handle, paint: *mut Paint) -> Handle;
    pub(super) fn EndPaint(hwnd: Handle, paint: *const Paint) -> i32;
    pub(super) fn InvalidateRect(hwnd: Handle, rect: *const Rect, erase: i32) -> i32;
    pub(super) fn SetCapture(hwnd: Handle) -> Handle;
    pub(super) fn SetCursor(cursor: Handle) -> Handle;
    pub(super) fn ReleaseCapture() -> i32;
    pub(super) fn ClientToScreen(hwnd: Handle, point: *mut Point) -> i32;
    pub(super) fn TrackPopupMenu(
        menu: Handle,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        hwnd: Handle,
        rect: *const Rect,
    ) -> u32;
    pub(super) fn DestroyMenu(menu: Handle) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub(super) fn CreateCompatibleDC(dc: Handle) -> Handle;
    pub(super) fn CreateCompatibleBitmap(dc: Handle, width: i32, height: i32) -> Handle;
    pub(super) fn DeleteDC(dc: Handle) -> i32;
}

impl View {
    fn draw(&self, dc: Handle, area: Rect) {
        let dpi = self.dpi();
        let width = area.right * 96 / dpi;
        unsafe {
            win::SelectObject(dc, win::GetStockObject(17));
            win::SelectObject(dc, win::GetStockObject(18));
            win::SelectObject(dc, win::GetStockObject(19));
            crate::theme::SetBkMode(dc, 1);
        }
        let mut c = Canvas {
            dc,
            dpi: self.scale(),
            origin: Point {
                x: -self.scroll_x * self.scale() / 96,
                y: TOP * dpi / 96 - self.scroll * self.scale() / 96,
            },
        };
        let font = crate::theme::ui_font(c.dpi, 400);
        let previous = if font != 0 {
            unsafe { win::SelectObject(dc, font) }
        } else {
            0
        };
        c.fill(area, crate::theme::CHROME);
        let (selection_ink, selection_fill) = crate::theme::selection_colors();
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
                    crate::theme::MUTED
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
        c.fill(c.rect(0, 0, width + 1, TOP), crate::theme::SURFACE);
        c.fill(c.rect(0, TOP - 1, width + 1, 1), crate::theme::BORDER);
        let header_font = crate::theme::ui_font(dpi, 400);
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
                crate::theme::INK,
                0,
            );
            c.text(
                c.rect(15, 73, width - 30, 21),
                text::ZOOM_HINT.get(),
                crate::theme::MUTED,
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
pub(super) unsafe extern "system" fn canvas_proc(
    hwnd: Handle,
    message: u32,
    w: usize,
    l: isize,
) -> isize {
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
        let handled = EDITOR.with(|state| {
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
                            error(owner, &message);
                        }
                    } else {
                        editor.flow.graph.locations.clear();
                        editor.caption();
                    }
                } else if flow.is_modified() != was_modified {
                    editor.caption();
                }
                if let Err(message) = result {
                    error(owner, &message);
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
