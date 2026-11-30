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

#[path = "editor_flow/canvas.rs"]
mod canvas;
#[path = "editor_flow/edit.rs"]
mod edit;
#[path = "editor_flow/graph.rs"]
mod graph;
#[path = "editor_flow/model.rs"]
mod model;
#[path = "editor_flow/paint.rs"]
mod paint;
#[path = "editor_flow/routes.rs"]
mod routes;
#[cfg(test)]
#[path = "editor_flow/tests.rs"]
mod tests;
#[path = "editor_flow/view.rs"]
mod view;

pub(crate) use view::View;
