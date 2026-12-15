//! Turns recorded events into CMS script text.
use super::anchor::{Place, Step};
use super::{Action, Recording};
use crate::localization::text;
use std::fmt::Write;

fn coordinates(place: Place) -> String {
    match place {
        Place::Screen(x, y) => format!("{x}, {y}"),
        Place::Window(index, x, y) => {
            let offset = |n: i32| match n {
                0 => String::new(),
                n if n < 0 => format!(" - {}", -i64::from(n)),
                n => format!(" + {n}"),
            };
            let n = index + 1;
            format!("$window{n}_x{}, $window{n}_y{}", offset(x), offset(y))
        }
    }
}

fn step(text: &mut String, step: Step, titles: &[String]) {
    let (index, find) = match step {
        Step::Find(index) => (index, true),
        Step::Refresh(index) => (index, false),
    };
    let n = index + 1;
    if find {
        let title = &titles[index];
        let missing = text::RECORD_WINDOW_MISSING.get();
        let _ = write!(
            text,
            "$window{n} = WNDFIND(\"{title}\")\r\n\
             IF($window{n} = 0)\r\n    PRINT(\"{missing}: {title}\")\r\n    HALT\r\nEND_IF\r\n"
        );
    }
    let _ = write!(
        text,
        "WNDGETINFO($window{n}, $window{n}_x, $window{n}_y, $window{n}_w, $window{n}_h)\r\n"
    );
}

fn line(text: &mut String, action: Action) {
    let _ = match action {
        Action::Move(p) => write!(text, "MOVE({})\r\n", coordinates(p)),
        Action::Button(b, down, p) => write!(
            text,
            "{}{}({})\r\n",
            ['L', 'R', 'M'][b],
            if down { "DOWN" } else { "UP" },
            coordinates(p)
        ),
        Action::Wheel(delta) => write!(
            text,
            "WHEEL{}({})\r\n",
            if delta > 0 { "UP" } else { "DOWN" },
            (i32::from(delta).abs() / 120).max(1)
        ),
        Action::Key(k, down) => write!(text, "KEY{}({k})\r\n", if down { "DOWN" } else { "UP" }),
    };
}

pub(super) fn render(s: Recording) -> String {
    let mut text = String::new();
    let titles = &s.anchors.titles;
    for event in s.events {
        if event.since > 0 {
            let _ = write!(text, "WAITMS({})\r\n", event.since);
        }
        if let Some(s) = event.step {
            step(&mut text, s, titles);
        }
        line(&mut text, event.action);
    }
    for (k, down) in s.keys.into_iter().enumerate() {
        if down {
            line(&mut text, Action::Key(k as u32, false));
        }
    }
    for (b, p) in s.buttons.into_iter().enumerate() {
        if let Some(p) = p {
            line(&mut text, Action::Button(b, false, p));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::super::{CAP, Event, anchor::Anchors};
    use super::*;
    use std::time::Instant;

    fn recording(relative: bool) -> Recording {
        Recording {
            at: Instant::now(),
            last: 0,
            record_move: false,
            events: Vec::new(),
            keys: [false; 256],
            buttons: [None; 3],
            anchors: Anchors::new(relative),
            mouse: 0,
            key: 0,
        }
    }

    fn compiles(script: &str) {
        crate::language::compile(script, std::path::Path::new("recording.cms")).unwrap();
    }

    #[test]
    fn recording_limit_preserves_releases_for_the_events_actually_saved() {
        let mut recording = recording(false);
        recording.events.resize_with(CAP - 2, || Event {
            since: 0,
            step: None,
            action: Action::Wheel(120),
        });
        let point = Place::Screen(10, 20);
        recording.key(65, true, true);
        recording.button(0, true, None, point);
        recording.key(65, false, false);
        recording.button(0, false, None, point);
        recording.key(66, true, true);
        recording.button(1, true, None, point);
        let script = render(recording);
        assert!(script.ends_with("KEYUP(65)\r\nLUP(10, 20)\r\n"));
        assert!(!script.contains("KEYUP(66)"));
        assert!(!script.contains("RUP("));
        compiles(&script);
    }

    #[test]
    fn window_relative_clicks_find_the_window_and_add_offsets() {
        let mut recording = recording(true);
        recording.anchors.titles.push("Calculator".into());
        let events = [
            (
                Some(Step::Find(0)),
                Action::Button(0, true, Place::Window(0, 12, 0)),
            ),
            (
                Some(Step::Refresh(0)),
                Action::Move(Place::Window(0, -3, 40)),
            ),
        ];
        let events = events.map(|(step, action)| Event {
            since: 0,
            step,
            action,
        });
        recording.events.extend(events);
        recording.buttons[0] = Some(Place::Window(0, -3, 40));
        let script = render(recording);
        assert!(script.starts_with("$window1 = WNDFIND(\"Calculator\")\r\nIF($window1 = 0)\r\n"));
        assert!(script.contains("LDOWN($window1_x + 12, $window1_y)\r\n"));
        assert_eq!(script.matches("WNDGETINFO($window1, ").count(), 2);
        assert!(script.contains("MOVE($window1_x - 3, $window1_y + 40)\r\n"));
        assert!(script.ends_with("LUP($window1_x - 3, $window1_y + 40)\r\n"));
        compiles(&script);
    }
}
