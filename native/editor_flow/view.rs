use super::canvas::{InvalidateRect, SetCapture, SetCursor, canvas_proc};
use super::graph::{Drag, Graph, UndoStep};
use super::model::step_top;
use super::{
    ADD, BACK, EDIT_BLOCK, HEIGHT, MAX_ZOOM, MIN_ZOOM, PAN_LIMIT, REMOVE, TOP, UNDO_LIMIT, WIDTH,
    ZOOM_IN, ZOOM_OUT, ZOOM_RESET,
};
use crate::dialogs::notice;
use crate::flow_layout;
use crate::gui::editor_view;
use crate::language::{Result, SourceReference};
use crate::localization::text;
use crate::ui::{create, position, register, set_text};
use crate::win::{self, Handle, Point};
use std::{collections::VecDeque, ptr, rc::Rc};
pub(crate) struct View {
    pub(crate) hwnd: Handle,
    pub(crate) delete: Handle,
    pub(crate) add_button: Handle,
    pub(crate) edit_button: Handle,
    pub(crate) zoom_buttons: [Handle; 3],
    pub(crate) back_button: Handle,
    pub(crate) location_history: Vec<(usize, i32, i32)>,
    pub(crate) graph: Graph,
    pub(crate) loaded: Option<Rc<str>>,
    pub(crate) undo: VecDeque<UndoStep>,
    pub(crate) saved_layout: Option<String>,
    pub(crate) active: bool,
    pub(crate) dirty: bool,
    pub(crate) layout_revision: u64,
    pub(crate) saved_layout_revision: u64,
    pub(crate) next_layout_revision: u64,
    pub(crate) selected: usize,
    pub(crate) drag: Option<Drag>,
    pub(crate) scroll: i32,
    pub(crate) scroll_x: i32,
    pub(crate) zoom: i32,
}
impl View {
    pub(crate) fn new(parent: Handle) -> Result<Self> {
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
    pub(crate) fn source(&self) -> Result<String> {
        self.graph.source()
    }
    pub(crate) fn load(&mut self, text: String, path: &std::path::Path) -> Result<()> {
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
    pub(crate) fn reset<'a>(&mut self, text: &'a str) -> &'a str {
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
    pub(crate) fn is_modified(&self) -> bool {
        self.dirty || self.layout_revision != self.saved_layout_revision
    }
    pub(crate) fn mark_saved(&mut self) {
        self.saved_layout_revision = self.layout_revision;
    }
    pub(crate) fn source_for_save(&self, source: String) -> Result<String> {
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
    pub(crate) fn synced(&mut self, text: String, path: &std::path::Path) {
        if self.loaded.as_deref() != Some(text.as_str()) {
            self.graph.refresh_layout(&text, path);
            self.loaded = Some(text.into());
        }
        self.dirty = false;
    }
    pub(crate) fn remember_edit(&mut self) {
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
    pub(crate) fn change_layout(&mut self) {
        self.layout_revision = self.next_layout_revision;
        self.next_layout_revision += 1;
    }
    pub(crate) fn undo(&mut self) -> Option<Rc<str>> {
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
    pub(crate) fn update_actions(&self, idle: bool) {
        unsafe {
            win::EnableWindow(self.delete, i32::from(idle && self.selected != 0));
            win::EnableWindow(self.edit_button, i32::from(idle && self.selected != 0));
            win::EnableWindow(self.add_button, i32::from(idle));
        }
    }
    pub(crate) fn localize(&self) {
        set_text(self.back_button, text::BACK.get());
        set_text(self.delete, text::REMOVE_BLOCK.get());
        set_text(self.add_button, text::ADD_BLOCK.get());
        set_text(self.edit_button, text::OPTIONS.get());
        unsafe { InvalidateRect(self.hwnd, ptr::null(), 0) };
    }
    pub(crate) fn focus(&self) {
        unsafe { win::SetFocus(self.hwnd) };
    }
    pub(crate) fn buttons(&self) -> [Handle; 7] {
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
    pub(crate) fn layout(&self, width: i32, top: i32, height: i32) {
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
    pub(crate) fn refresh(&self) {
        unsafe { InvalidateRect(self.hwnd, ptr::null(), 0) };
    }
    pub(crate) fn clear_history(&mut self) {
        self.location_history.clear();
        unsafe { win::EnableWindow(self.back_button, 0) };
    }
    pub(crate) fn go_back(&mut self) {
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
    pub(crate) fn dpi(&self) -> i32 {
        unsafe { win::GetDpiForWindow(self.hwnd) }.max(96) as i32
    }
    pub(crate) fn scale(&self) -> i32 {
        self.dpi() * self.zoom / 100
    }
    pub(crate) fn viewport(&self) -> Point {
        let scale = self.scale();
        win::rect(self.hwnd, true).map_or(Point::default(), |r| Point {
            x: r.right * 96 / scale,
            y: (r.bottom - TOP * self.dpi() / 96).max(0) * 96 / scale,
        })
    }
    pub(crate) fn set_zoom(&mut self, value: i32, anchor: Option<Point>, reset: bool) {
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
        set_text(self.zoom_buttons[1], &format!("{}%", self.zoom));
        unsafe {
            win::EnableWindow(self.zoom_buttons[0], i32::from(self.zoom > MIN_ZOOM));
            win::EnableWindow(self.zoom_buttons[2], i32::from(self.zoom < MAX_ZOOM));
        }
        self.refresh();
    }
    pub(crate) fn max_scroll(&self) -> i32 {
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
    pub(crate) fn max_scroll_x(&self) -> i32 {
        let last = self
            .graph
            .nodes
            .iter()
            .map(|node| node.placed.unwrap_or(node.position).x + node.width())
            .max()
            .unwrap_or_default();
        (last + 36 - self.viewport().x).max(0)
    }
    pub(crate) fn select_connected(&mut self, forward: bool) {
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
    pub(crate) fn remove_selected(&mut self) {
        if self.selected != 0 && self.drag.is_none() {
            self.remember_edit();
            self.graph.remove(self.selected);
            self.selected = 0;
            self.dirty = true;
            self.clear_history();
        }
    }
    pub(crate) fn start_pan(&mut self, cursor: Point, release: u32) {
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
    pub(crate) fn follow_reference(&mut self, owner: Handle, reference: SourceReference) {
        if let Some(file) = &reference.file {
            let detail = format!(
                "{}\n{} · {} {}",
                reference.name,
                file.display(),
                text::LINE.get(),
                reference.line
            );
            notice(owner, text::INCLUDED_DEFINITION.get(), &detail, 0x40);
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
}
pub(crate) fn near(a: Point, b: Point) -> bool {
    (a.x - b.x).abs() <= 10 && (a.y - b.y).abs() <= 9
}

pub(crate) fn pan_cursor() {
    unsafe { SetCursor(win::LoadCursorW(0, 32649 as *const u16)) };
}

pub(crate) fn move_cursor() {
    unsafe { SetCursor(win::LoadCursorW(0, 32646 as *const u16)) };
}
