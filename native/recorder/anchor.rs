//! Ties recorded pointer positions to the top-level window under the pointer.
//!
//! A replayed script finds each window again by its title and adds the recorded
//! offset to the window's current position, so the window may move between
//! recording and replay.
use crate::win::{self, Handle, Point};

#[link(name = "user32")]
unsafe extern "system" {
    fn GetAncestor(hwnd: Handle, flags: u32) -> Handle;
}
const GA_ROOT: u32 = 2;

/// Where a pointer event happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    Screen(i32, i32),
    /// Offset from the top-left corner of the window with this index.
    Window(usize, i32, i32),
}

/// A line the script needs before the next pointer event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    /// Find the window by its title and read its position.
    Find(usize),
    /// Read the position of a window found earlier again.
    Refresh(usize),
}

pub(super) struct Anchors {
    enabled: bool,
    handles: Vec<Handle>,
    pub(super) titles: Vec<String>,
    current: Option<(usize, i32, i32)>,
}

impl Anchors {
    pub(super) fn new(enabled: bool) -> Self {
        Self {
            enabled,
            handles: Vec::new(),
            titles: Vec::new(),
            current: None,
        }
    }

    /// Locates `point` that lies over `under`. While a button is held the window
    /// chosen at the press stays in use, so drags keep the same reference point.
    pub(super) fn place(
        &mut self,
        point: Point,
        under: Handle,
        held: bool,
    ) -> (Option<Step>, Place) {
        if !self.enabled {
            return (None, Place::Screen(point.x, point.y));
        }
        if !held {
            let root = unsafe { GetAncestor(under, GA_ROOT) };
            let window = (root != 0).then(|| (root, win::title(root), win::rect(root, false)));
            return match window {
                Some((root, title, Ok(rect))) => {
                    self.enter(root, &title, rect.left, rect.top, point)
                }
                _ => self.leave(point),
            };
        }
        match self.current {
            Some((index, left, top)) => (None, Place::Window(index, point.x - left, point.y - top)),
            None => (None, Place::Screen(point.x, point.y)),
        }
    }

    fn leave(&mut self, point: Point) -> (Option<Step>, Place) {
        self.current = None;
        (None, Place::Screen(point.x, point.y))
    }

    fn enter(
        &mut self,
        root: Handle,
        title: &str,
        left: i32,
        top: i32,
        point: Point,
    ) -> (Option<Step>, Place) {
        let Some(title) = searchable(title) else {
            return self.leave(point);
        };
        let (index, step) = match self.handles.iter().position(|&h| h == root) {
            Some(index) if self.current == Some((index, left, top)) => (index, None),
            Some(index) => (index, Some(Step::Refresh(index))),
            None => {
                self.handles.push(root);
                self.titles.push(title);
                let index = self.handles.len() - 1;
                (index, Some(Step::Find(index)))
            }
        };
        self.current = Some((index, left, top));
        (step, Place::Window(index, point.x - left, point.y - top))
    }
}

/// Returns the part of a title that a CMS string literal can hold: the longest
/// run without quotes or control characters. WNDFIND matches it as a substring.
pub(super) fn searchable(title: &str) -> Option<String> {
    title
        .split(|c: char| c == '"' || c.is_control())
        .map(str::trim)
        .max_by_key(|part| part.chars().count())
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anchors() -> Anchors {
        let mut anchors = Anchors::new(true);
        anchors.handles.push(7);
        anchors.titles.push("Notepad".into());
        anchors
    }

    #[test]
    fn titles_lose_quotes_and_control_characters() {
        assert_eq!(
            searchable("\"report.txt\" - Notepad").as_deref(),
            Some("report.txt")
        );
        assert_eq!(searchable("  Calc\r\n").as_deref(), Some("Calc"));
        assert_eq!(searchable("\"\""), None);
        assert_eq!(searchable(""), None);
    }

    #[test]
    fn known_window_is_reread_only_when_it_moves_or_changes() {
        let mut a = anchors();
        let p = Point { x: 110, y: 230 };
        assert_eq!(
            a.enter(7, "Notepad", 100, 200, p),
            (Some(Step::Refresh(0)), Place::Window(0, 10, 30))
        );
        assert_eq!(a.enter(7, "Notepad", 100, 200, p).0, None);
        assert_eq!(
            a.enter(7, "Notepad", 50, 200, p),
            (Some(Step::Refresh(0)), Place::Window(0, 60, 30))
        );
        assert_eq!(
            a.enter(9, "Paint", 0, 0, p),
            (Some(Step::Find(1)), Place::Window(1, 110, 230))
        );
        assert_eq!(a.titles[1], "Paint");
    }

    #[test]
    fn held_buttons_keep_the_window_of_the_press() {
        let mut a = anchors();
        a.enter(7, "Notepad", 100, 200, Point { x: 110, y: 210 });
        let far = Point { x: 900, y: 50 };
        assert_eq!(a.place(far, 0, true), (None, Place::Window(0, 800, -150)));
        assert_eq!(a.place(far, 0, false), (None, Place::Screen(900, 50)));
        assert_eq!(a.place(far, 0, true), (None, Place::Screen(900, 50)));
    }

    #[test]
    fn untitled_windows_and_disabled_anchors_use_screen_coordinates() {
        let mut a = anchors();
        assert_eq!(
            a.enter(5, "", 10, 10, Point { x: 1, y: 2 }),
            (None, Place::Screen(1, 2))
        );
        let p = Point { x: 3, y: 4 };
        assert_eq!(
            Anchors::new(false).place(p, 7, false),
            (None, Place::Screen(3, 4))
        );
    }
}
