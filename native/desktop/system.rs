use super::*;

impl Desktop {
    pub(super) fn system(&mut self, name: &str) -> Result<Value> {
        let integer = match name {
            "$_XMOUSE" | "$_YMOUSE" => {
                let p = if self.target()? == 0 {
                    win::cursor()?
                } else {
                    self.position
                };
                if name == "$_XMOUSE" { p.x } else { p.y }
            }
            "$_XMIN" => self.area()?.left,
            "$_XMAX" => self.area()?.right - 1,
            "$_YMIN" => self.area()?.top,
            "$_YMAX" => self.area()?.bottom - 1,
            "$_HWND" => return Ok(handle_value(self.target()?)),
            "$_HWND_SELF" => return Ok(handle_value(self.owner)),
            "$_MS" => return Ok(Value::Number(unsafe { win::GetTickCount64() } as f64)),
            "$_TIME_T" => {
                return Ok(Value::Number(
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs() as f64,
                ));
            }
            "$_VER_SYS" => return Value::text(win::windows_version()),
            "$_CURSOR" => return Ok(handle_value(win::cursor_kind())),
            _ => {
                let mut now = win::SystemTime::default();
                unsafe {
                    win::GetLocalTime(&mut now);
                }
                i32::from(match name {
                    "$_TIME_H" => now.hour,
                    "$_TIME_M" => now.minute,
                    "$_TIME_S" => now.second,
                    "$_DATE_Y" => now.year,
                    "$_DATE_M" => now.month,
                    "$_DATE_D" => now.day,
                    "$_TIME_STR" => {
                        return Value::text(format!(
                            "{:02}:{:02}:{:02}",
                            now.hour, now.minute, now.second
                        ));
                    }
                    "$_DATE_STR" => {
                        return Value::text(format!(
                            "{:02}.{:02}.{}",
                            now.day, now.month, now.year
                        ));
                    }
                    _ => return Err(text::UNKNOWN_SYSTEM_VARIABLE.with(name)),
                })
            }
        };
        Ok(number(integer))
    }
    pub(super) fn notice(&mut self, kind: &str, message: &str) {
        let _ = crate::protocol::notice(&mut self.output, kind, message);
    }
}
