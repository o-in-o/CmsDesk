use super::model::{Node, OutlineRow, StepKind, step_top};
use super::routes::EdgeKind;
use super::{HEIGHT, REFERENCE_WIDTH, ROUTE_PITCH, ROW_HEIGHT, STEP_PAD, WIDTH};
use crate::language::{ReferenceKind, SourceReference};
use crate::localization::text;
use crate::win::{self, Handle, Point, Rect};
#[repr(C)]
pub(super) struct Paint {
    pub(super) dc: Handle,
    erase: i32,
    rect: Rect,
    restore: i32,
    update: i32,
    reserved: [u8; 32],
}

#[link(name = "user32")]
unsafe extern "system" {
    pub(super) fn FillRect(dc: Handle, rect: *const Rect, brush: Handle) -> i32;
    pub(super) fn DrawTextW(
        dc: Handle,
        text: *const u16,
        len: i32,
        rect: *mut Rect,
        flags: u32,
    ) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    pub(super) fn SetDCBrushColor(dc: Handle, rgb: u32) -> u32;
    pub(super) fn SetDCPenColor(dc: Handle, rgb: u32) -> u32;
    pub(super) fn SetTextColor(dc: Handle, rgb: u32) -> u32;
    pub(super) fn Polyline(dc: Handle, points: *const Point, count: i32) -> i32;
    pub(super) fn Ellipse(dc: Handle, left: i32, top: i32, right: i32, bottom: i32) -> i32;
}

fn color(rgb: u32) -> u32 {
    ((rgb & 0xff0000) >> 16) | (rgb & 0xff00) | ((rgb & 0xff) << 16)
}

pub(super) struct Canvas {
    pub(super) dc: Handle,
    pub(super) dpi: i32,
    pub(super) origin: Point,
}
impl Canvas {
    pub(super) fn rect(&self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        let scale = |n| n * self.dpi / 96;
        Rect {
            left: scale(x) + self.origin.x,
            top: scale(y) + self.origin.y,
            right: scale(x + w) + self.origin.x,
            bottom: scale(y + h) + self.origin.y,
        }
    }
    pub(super) fn fill(&self, rect: Rect, rgb: u32) {
        unsafe {
            SetDCBrushColor(self.dc, color(rgb));
            FillRect(self.dc, &rect, win::GetStockObject(18));
        }
    }
    pub(super) fn text(&self, mut rect: Rect, text: &str, rgb: u32, flags: u32) {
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
    pub(super) fn line<const N: usize>(&self, points: [Point; N], rgb: u32) {
        let points = points.map(|p| Point {
            x: p.x * self.dpi / 96 + self.origin.x,
            y: p.y * self.dpi / 96 + self.origin.y,
        });
        unsafe {
            SetDCPenColor(self.dc, color(rgb));
            Polyline(self.dc, points.as_ptr(), N as i32);
        }
    }
    pub(super) fn arrow(&self, from: Point, to: Point, right: i32, rgb: u32) {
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
    pub(super) fn port(&self, p: Point) {
        let r = self.rect(p.x - 4, p.y - 4, 9, 9);
        unsafe {
            SetDCPenColor(self.dc, color(0x275caa));
            SetDCBrushColor(self.dc, color(0xffffff));
            Ellipse(self.dc, r.left, r.top, r.right, r.bottom);
        }
    }

    pub(super) fn step_marker(&self, kind: StepKind, x: i32, y: i32) {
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

    pub(super) fn draw_step(&self, row: &OutlineRow, x: i32, y: i32) {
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

    pub(super) fn draw_reference(&self, reference: &SourceReference, x: i32, y: i32) {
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

    pub(super) fn draw_outline(&self, node: &Node, origin: Point, first: usize, last: usize) {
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

    pub(super) fn draw_legend(&self) {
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
