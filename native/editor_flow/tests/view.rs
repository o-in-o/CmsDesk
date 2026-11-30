use super::super::graph::{Drag, Graph};
use super::super::model::{Action, Node, StepKind, step_top};
use super::super::routes::EdgeKind;
use super::super::{HEIGHT, TOP, View, WIDTH};
use crate::language::ReferenceKind;
use crate::ui::register;
use crate::win::{self, Point};
use std::path::Path;

#[test]
fn flow_toolbar_fits_a_narrow_window_and_reflects_the_selection() {
    register("CmsDeskFlowToolbarTest", win::DefWindowProcW, 0, 0).unwrap();
    let window =
        super::super::super::top_window("CmsDeskFlowToolbarTest", "", 0, 640, 480, 0).unwrap();
    let mut view = View::new(window).unwrap();
    view.layout(620 * view.dpi() / 96, 0, 350);
    let add = win::rect(view.add_button, false).unwrap();
    let edit = win::rect(view.edit_button, false).unwrap();
    let back = win::rect(view.back_button, false).unwrap();
    assert!(add.right <= edit.left && edit.right <= back.left);
    let enabled = |button| unsafe { super::super::super::IsWindowEnabled(button) != 0 };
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
    let window =
        super::super::super::top_window("CmsDeskFlowKeysTest", "", 0, 800, 600, 0).unwrap();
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
    super::super::super::register("CmsDeskFlowDragTest", win::DefWindowProcW, 0, 0).unwrap();
    let window =
        super::super::super::top_window("CmsDeskFlowDragTest", "", 0, 1000, 800, 0).unwrap();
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
        y: (original[1].y + step_top(1) + 25 - view.scroll) * scale / 96 + TOP * view.dpi() / 96,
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
