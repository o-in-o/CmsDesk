use super::*;
use crate::language::Value;

impl<H: Host> Vm<'_, H> {
    pub(super) fn wait_until(&mut self, until: Instant, last: Option<(usize, usize)>) -> bool {
        self.control.wait_until(
            until,
            Some(&mut || {
                let snapshot = self.variables(last.map_or(self.current, |(fiber, _)| fiber));
                let location = last
                    .map(|(_, pc)| {
                        let ins = &self.script.code[pc];
                        format!("{}\t{}", ins.line, self.script.files[ins.file].display())
                    })
                    .unwrap_or_default();
                self.host.notice("variables", &snapshot);
                self.host.notice("paused", &location);
            }),
        )
    }

    pub(super) fn variables(&self, fiber: usize) -> String {
        use std::fmt::Write as _;
        fn preview(value: &Value) -> String {
            match value {
                Value::Number(number) => number.to_string(),
                Value::Text(value) => {
                    let end = value.floor_char_boundary(value.len().min(160));
                    format!(
                        "{:?}{}",
                        &value[..end],
                        if end < value.len() { "…" } else { "" }
                    )
                }
            }
        }
        fn truncate(output: &mut String) -> bool {
            if output.len() <= 7000 {
                return false;
            }
            output.truncate(output.floor_char_boundary(7000));
            output.push_str("\n…");
            true
        }
        let mut output = String::new();
        for (slot, name) in self.script.slots.iter().enumerate() {
            let local = self.fibers[fiber].frames.last().and_then(|frame| {
                frame
                    .locals
                    .iter()
                    .find(|(index, _)| *index == slot)
                    .map(|(_, value)| value)
            });
            let value = local.or(self.globals[slot].as_ref());
            let array = self.arrays.get(&slot);
            if let Some(value) = value {
                let _ = writeln!(output, "{name} = {}", preview(value));
            }
            if let Some(array) = array {
                let values = array
                    .iter()
                    .take(5)
                    .map(preview)
                    .collect::<Vec<_>>()
                    .join(", ");
                let tail = if array.len() > 5 { ", …" } else { "" };
                let _ = writeln!(output, "{name}[{}] = [{values}{tail}]", array.len());
            }
            if truncate(&mut output) {
                return output;
            }
        }
        let mut dynamic = self.dynamic.iter().collect::<Vec<_>>();
        dynamic.sort_unstable_by_key(|(name, _)| *name);
        for (name, value) in dynamic {
            let _ = writeln!(output, "{name} = {}", preview(value));
            if truncate(&mut output) {
                break;
            }
        }
        output
    }
}
