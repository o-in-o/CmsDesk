use super::super::graph::Graph;
use super::super::model::Action;
use super::super::{TOP, WIDTH};
use crate::flow_layout;
use crate::gui::Editor;
use crate::language;
use crate::ui::register;
use crate::win::{self, Point};
use std::path::Path;

#[test]
fn editor_undo_restores_graph_and_preserves_earlier_code_undo() {
    let library = unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) };
    assert_ne!(library, 0);
    register("CmsDeskFlowUndoTest", win::DefWindowProcW, 0, 0).unwrap();
    let window =
        super::super::super::top_window("CmsDeskFlowUndoTest", "", 0, 1000, 800, 0).unwrap();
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
        super::super::super::edit_text(editor.source, language::MAX_SOURCE).unwrap(),
        edited
    );
    assert!(editor.is_modified());

    editor.toggle_flow().unwrap();
    editor.undo().unwrap();
    assert_eq!(
        super::super::super::edit_text(editor.source, language::MAX_SOURCE).unwrap(),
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
    let window =
        super::super::super::top_window("CmsDeskFlowSaveTest", "", 0, 1000, 800, 0).unwrap();
    let mut editor = Editor::new(window, String::new()).unwrap();
    editor.recent = super::super::super::RecentFiles::new(None);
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
    let code = super::super::super::edit_text(editor.source, language::MAX_SOURCE).unwrap();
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
                    std::iter::once(header).chain(node.outline.iter().map(|row| row.code.as_str()))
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
        super::super::super::language::compile(&source, std::path::Path::new("flow.cms"))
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
