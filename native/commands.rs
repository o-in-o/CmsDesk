use crate::language::{Expr, MAX_ARRAY, MAX_TEXT, Result, Value, finite, flag, read_text};
use crate::vm::{Argument, Host, Vm};
use std::{fs, io::Write, path::Path};

#[derive(Debug)]
pub struct Command {
    pub name: &'static str,
    min: usize,
    max: usize,
    function: bool,
    refs: &'static [usize],
}
impl Command {
    const fn new(
        name: &'static str,
        min: usize,
        max: usize,
        function: bool,
        refs: &'static [usize],
    ) -> Self {
        Self {
            name,
            min,
            max,
            function,
            refs,
        }
    }
    pub fn validate(&self, args: &[Expr], need_value: bool) -> Result<()> {
        let len = args.len();
        if need_value && !self.function {
            return Err(format!("{} не возвращает значение.", self.name));
        }
        if !(self.min..=self.max).contains(&len)
            || matches!(self.name, "GETSCREEN" | "COLORMODE") && len != self.min && len != self.max
            || self.name == "LOGSHOW" && len == 2
        {
            return Err(format!("Неверное число параметров {}.", self.name));
        }
        for &i in self.refs {
            if let Some(arg) = args.get(i) {
                arg.slot()?;
            }
        }
        Ok(())
    }
}
pub static COMMANDS: &[Command] = &[
    Command::new("ABS", 1, 1, true, &[]),
    Command::new("ARCCOS", 1, 1, true, &[]),
    Command::new("ARCSIN", 1, 1, true, &[]),
    Command::new("ARRPOP", 1, 1, true, &[0]),
    Command::new("ARRPUSH", 2, 2, false, &[0]),
    Command::new("ARRSIZE", 1, 1, true, &[0]),
    Command::new("ARRSORT", 1, 1, false, &[0]),
    Command::new("BEEP", 1, 2, false, &[]),
    Command::new("CHAR", 1, 1, true, &[]),
    Command::new("COLORB", 1, 1, true, &[]),
    Command::new("COLORG", 1, 1, true, &[]),
    Command::new("COLORGEN", 3, 3, true, &[]),
    Command::new("COLORMODE", 1, 5, false, &[]),
    Command::new("COLORR", 1, 1, true, &[]),
    Command::new("COS", 1, 1, true, &[]),
    Command::new("DBLCLICK", 2, 2, false, &[]),
    Command::new("DEFINE", 1, 2, false, &[0]),
    Command::new("DIALOGBOX", 2, 3, true, &[]),
    Command::new("DIST", 4, 4, true, &[]),
    Command::new("EXECUTE", 1, 2, false, &[]),
    Command::new("FROMCLIP", 0, 0, true, &[]),
    Command::new("GETDIRLIST", 1, 2, false, &[0]),
    Command::new("GETFILELIST", 1, 2, false, &[0]),
    Command::new("GETKBLAYOUT", 1, 1, true, &[]),
    Command::new("GETKEYSDOWN", 1, 1, false, &[0]),
    Command::new("GETMESSAGE", 2, 3, false, &[0, 1, 2]),
    Command::new("GETSCREEN", 0, 4, false, &[]),
    Command::new("GETVAR", 1, 1, true, &[]),
    Command::new("HALT", 0, 1, false, &[]),
    Command::new("HGET", 2, 2, true, &[]),
    Command::new("HGETPID", 1, 1, true, &[]),
    Command::new("HGETTEXT", 1, 1, true, &[]),
    Command::new("HINTPOPUP", 1, 2, false, &[]),
    Command::new("HSET", 2, 2, false, &[]),
    Command::new("HSETTEXT", 2, 2, false, &[]),
    Command::new("HTTPGET", 1, 64, true, &[]),
    Command::new("IF_PICTURE_IN", 5, 7, false, &[]),
    Command::new("IF_PIXEL_IN", 5, 1024, false, &[]),
    Command::new("INC", 1, 2, false, &[0]),
    Command::new("INIREAD", 2, 3, true, &[]),
    Command::new("INIWRITE", 3, 4, false, &[]),
    Command::new("INPUTBOX", 2, 3, true, &[]),
    Command::new("INT", 1, 1, true, &[]),
    Command::new("ISKEYDOWN", 1, 1, true, &[]),
    Command::new("KEYDOWN", 1, 1, false, &[]),
    Command::new("KEYPRESS", 1, 1, false, &[]),
    Command::new("KEYSTRING", 1, 2, false, &[]),
    Command::new("KEYUP", 1, 1, false, &[]),
    Command::new("LCLICK", 2, 2, false, &[]),
    Command::new("LDOWN", 2, 2, false, &[]),
    Command::new("LOGCLEAR", 0, 0, false, &[]),
    Command::new("LOGSHOW", 1, 3, false, &[]),
    Command::new("LOGWRITE", 1, 1024, false, &[]),
    Command::new("LUP", 2, 2, false, &[]),
    Command::new("MCLICK", 2, 2, false, &[]),
    Command::new("MDOWN", 2, 2, false, &[]),
    Command::new("MOVE", 2, 2, false, &[]),
    Command::new("MOVER", 2, 2, false, &[]),
    Command::new("MSGBOX", 1, 1, false, &[]),
    Command::new("MUP", 2, 2, false, &[]),
    Command::new("NUM", 1, 1, true, &[]),
    Command::new("POSTMESSAGE", 4, 4, false, &[]),
    Command::new("POW", 2, 2, true, &[]),
    Command::new("PRINT", 1, 1024, false, &[]),
    Command::new("PXL", 2, 2, true, &[]),
    Command::new("PXLCOUNT", 5, 5, true, &[]),
    Command::new("PXLCRC", 4, 4, true, &[]),
    Command::new("PXLREPLACE", 6, 6, false, &[]),
    Command::new("PXLXOR", 4, 4, true, &[]),
    Command::new("RADIOBOX", 2, 128, true, &[]),
    Command::new("RCLICK", 2, 2, false, &[]),
    Command::new("RDOWN", 2, 2, false, &[]),
    Command::new("RND", 2, 2, true, &[]),
    Command::new("RNDFROM", 1, 1024, true, &[]),
    Command::new("ROUND", 1, 2, true, &[]),
    Command::new("RUP", 2, 2, false, &[]),
    Command::new("SCANPICTURE", 6, 8, false, &[0]),
    Command::new("SCANPXL", 6, 6, false, &[0]),
    Command::new("SCREENSHOT", 0, 1, false, &[]),
    Command::new("SCREENSHOTEX", 4, 6, false, &[]),
    Command::new("SCREENSHOTFIX", 5, 6, false, &[]),
    Command::new("SENDMESSAGE", 4, 4, false, &[]),
    Command::new("SETKBLAYOUT", 2, 2, false, &[]),
    Command::new("SETVAR", 2, 2, false, &[]),
    Command::new("SIN", 1, 1, true, &[]),
    Command::new("SOUND", 1, 1, false, &[]),
    Command::new("SQRT", 1, 1, true, &[]),
    Command::new("STR", 1, 1, true, &[]),
    Command::new("STRCONCAT", 1, 1024, true, &[]),
    Command::new("STRCUT", 3, 3, true, &[]),
    Command::new("STRCUT2", 3, 3, true, &[]),
    Command::new("STRFILTER", 3, 3, true, &[]),
    Command::new("STRLEN", 1, 1, true, &[]),
    Command::new("STRMD5", 1, 1, true, &[]),
    Command::new("STRPOS", 2, 3, true, &[]),
    Command::new("STRREADLN", 2, 2, true, &[]),
    Command::new("STRREPLACE", 3, 3, true, &[]),
    Command::new("STRSEPARATE", 3, 3, false, &[2]),
    Command::new("STRWRITELN", 2, 3, false, &[]),
    Command::new("TFCLEAR", 1, 2, false, &[]),
    Command::new("TFCOUNT", 1, 1, true, &[]),
    Command::new("TFDELETE", 2, 2, false, &[]),
    Command::new("TFREAD", 2, 2, true, &[]),
    Command::new("TFREADARR", 2, 2, false, &[1]),
    Command::new("TFWRITE", 2, 3, false, &[]),
    Command::new("TFWRITEARR", 2, 2, false, &[1]),
    Command::new("TOCLIP", 1, 1, false, &[]),
    Command::new("UNDEFINE", 1, 1, false, &[0]),
    Command::new("WAIT", 1, 1, false, &[]),
    Command::new("WAITMS", 1, 1, false, &[]),
    Command::new("WHEELDOWN", 0, 1, false, &[]),
    Command::new("WHEELUP", 0, 1, false, &[]),
    Command::new("WNDACTIVATE", 1, 1, false, &[]),
    Command::new("WNDBUMP", 1, 1, false, &[]),
    Command::new("WNDFIND", 1, 2, true, &[]),
    Command::new("WNDGETINFO", 5, 5, false, &[1, 2, 3, 4]),
    Command::new("WNDPOS", 3, 3, false, &[]),
    Command::new("WNDSETINFO", 5, 5, false, &[]),
    Command::new("WNDSIZE", 3, 3, false, &[]),
    Command::new("WNDSTATE", 2, 2, false, &[]),
];
pub fn lookup(name: &str) -> Option<&'static Command> {
    COMMANDS
        .binary_search_by_key(&name, |c| c.name)
        .ok()
        .map(|i| &COMMANDS[i])
}
pub fn invoke<H: Host>(cmd: &Command, args: &[Expr], vm: &mut Vm<'_, H>) -> Result<Value> {
    let val = |vm: &mut Vm<'_, H>, i: usize| args[i].eval(vm);
    let string = |vm: &mut Vm<'_, H>, i: usize| Ok::<_, String>(val(vm, i)?.to_string());
    let int = |vm: &mut Vm<'_, H>, i: usize| val(vm, i)?.integer();
    let num = |vm: &mut Vm<'_, H>, i: usize| val(vm, i)?.number();
    let n = cmd.name;
    let len = args.len();
    let number = |f| finite(f).map(Value::Number);
    let join = |vm: &mut Vm<'_, H>| -> Result<String> {
        let mut text = String::new();
        for a in args {
            let s = a.eval(vm)?.to_string();
            if text.len() + s.len() > MAX_TEXT {
                return Err("Строка превышает 1 МиБ.".into());
            }
            text.push_str(&s);
        }
        Ok(text)
    };
    match n {
        "WAIT" | "WAITMS" => {
            let t = num(vm, 0)?;
            vm.delay(t * if n == "WAIT" { 1000.0 } else { 1.0 })?;
        }
        "HALT" => {
            vm.close = len == 1 && val(vm, 0)?.truth()?;
            vm.halted = true;
        }
        "PRINT" | "LOGWRITE" => {
            let s = join(vm)?;
            vm.write(&s)?;
        }
        "DEFINE" => {
            let s = args[0].slot()?;
            if !vm.defined(s) {
                let v = if len == 2 {
                    val(vm, 1)?
                } else {
                    Value::default()
                };
                vm.assign(s, v);
            }
        }
        "UNDEFINE" => vm.remove(args[0].slot()?),
        "INC" => {
            let s = args[0].slot()?;
            let value = vm.get(s)?.number()? + if len == 2 { num(vm, 1)? } else { 1.0 };
            vm.assign(s, number(value)?);
        }
        "ARRSIZE" => return number(vm.array(args[0].slot()?).len() as f64),
        "ARRPOP" => return Ok(vm.array_mut(args[0].slot()?).pop().unwrap_or_default()),
        "ARRPUSH" => {
            let s = args[0].slot()?;
            let v = val(vm, 1)?;
            vm.set_element(s, vm.array(s).len() as i32, v)?;
        }
        "ARRSORT" => vm.array_mut(args[0].slot()?).sort_by(Value::compare),
        "SETVAR" | "GETVAR" => {
            let s = string(vm, 0)?;
            let v = if len == 2 { Some(val(vm, 1)?) } else { None };
            return vm.dynamic(&s, v);
        }
        "INT" => return number(num(vm, 0)?.trunc()),
        "NUM" => return number(num(vm, 0)?),
        "STR" => return Value::text(string(vm, 0)?),
        "ABS" => return number(num(vm, 0)?.abs()),
        "SQRT" => return number(num(vm, 0)?.sqrt()),
        "POW" => return number(num(vm, 0)?.powf(num(vm, 1)?)),
        "DIST" => return number((num(vm, 0)? - num(vm, 2)?).hypot(num(vm, 1)? - num(vm, 3)?)),
        "SIN" => return number(num(vm, 0)?.to_radians().sin()),
        "COS" => return number(num(vm, 0)?.to_radians().cos()),
        "ARCSIN" => return number(num(vm, 0)?.asin().to_degrees()),
        "ARCCOS" => return number(num(vm, 0)?.acos().to_degrees()),
        "ROUND" => {
            let x = num(vm, 0)?;
            let scale = 10f64.powi(if len == 2 { int(vm, 1)? } else { 0 });
            return number((x / scale).round() * scale);
        }
        "RND" => {
            let lo = i64::from(int(vm, 0)?);
            let hi = i64::from(int(vm, 1)?);
            if hi < lo {
                return Err("Обратный диапазон RND.".into());
            }
            return number((lo + vm.random((hi - lo + 1) as u64) as i64) as f64);
        }
        "RNDFROM" => {
            let i = vm.random(len as u64) as usize;
            return val(vm, i);
        }
        "CHAR" => {
            return Value::text(
                char::from_u32(int(vm, 0)? as u32)
                    .ok_or("Неверный код символа.")?
                    .into(),
            );
        }
        "STRLEN" => return number(string(vm, 0)?.encode_utf16().count() as f64),
        "STRCONCAT" => return Value::text(join(vm)?),
        "STRMD5" => return Value::text(crate::win::md5(string(vm, 0)?.as_bytes())?),
        "STRREPLACE" => {
            let s = string(vm, 0)?;
            let from = string(vm, 1)?;
            let to = string(vm, 2)?;
            if from.is_empty() {
                return Value::text(s);
            }
            if s.len() + s.matches(&from).count() * to.len().saturating_sub(from.len()) > MAX_TEXT {
                return Err("Слишком длинный результат замены.".into());
            }
            return Value::text(s.replace(&from, &to));
        }
        "STRCUT" | "STRCUT2" => {
            let s: Vec<_> = string(vm, 0)?.encode_utf16().collect();
            let start = int(vm, 1)?.saturating_sub(1).max(0) as usize;
            let end = int(vm, 2)?.max(0) as usize;
            let start = start.min(s.len());
            let end = if n == "STRCUT" {
                start.saturating_add(end)
            } else {
                end.max(start)
            }
            .min(s.len());
            return Value::text(String::from_utf16_lossy(&s[start..end]));
        }
        "STRPOS" => {
            let s = string(vm, 0)?;
            let needle = string(vm, 1)?;
            let start = if len == 3 {
                int(vm, 2)?.saturating_sub(1).max(0) as usize
            } else {
                0
            };
            let s: Vec<_> = s.encode_utf16().collect();
            let needle: Vec<_> = needle.encode_utf16().collect();
            return number(if start > s.len() {
                0.0
            } else if needle.is_empty() {
                (start + 1) as f64
            } else {
                s[start..]
                    .windows(needle.len())
                    .position(|w| w == needle)
                    .map_or(0.0, |i| (i + start + 1) as f64)
            });
        }
        "STRFILTER" => {
            let s = string(vm, 0)?;
            let set = string(vm, 1)?;
            let keep = val(vm, 2)?.truth()?;
            return Value::text(s.chars().filter(|c| set.contains(*c) == keep).collect());
        }
        "STRSEPARATE" => {
            let s = string(vm, 0)?;
            let sep = string(vm, 1)?;
            *vm.array_mut(args[2].slot()?) = array_strings(s.split(&sep))?;
        }
        "COLORGEN" => {
            return number(f64::from(
                int(vm, 0)?.clamp(0, 255)
                    | int(vm, 1)?.clamp(0, 255) << 8
                    | int(vm, 2)?.clamp(0, 255) << 16,
            ));
        }
        "COLORR" | "COLORG" | "COLORB" => {
            let shift = match n {
                "COLORR" => 0,
                "COLORG" => 8,
                _ => 16,
            };
            return number(f64::from(int(vm, 0)? >> shift & 255));
        }
        "LOGCLEAR" => vm.host.notice("clear", ""),
        "LOGSHOW" => {
            let show = val(vm, 0)?.truth()?;
            vm.host.notice("show", if show { "1" } else { "0" });
        }
        "HINTPOPUP" => {
            let message = string(vm, 0)?;
            let title = if len == 2 {
                string(vm, 1)?
            } else {
                "CmsDesk".into()
            };
            vm.host.notice("hint", &format!("{title}\n{message}"));
        }
        "INIREAD" | "INIWRITE" | "TFREAD" | "STRREADLN" | "TFCOUNT" | "TFREADARR"
        | "TFWRITEARR" | "TFWRITE" | "STRWRITELN" | "TFDELETE" | "TFCLEAR" | "GETFILELIST"
        | "GETDIRLIST" => {
            return files(n, args, vm);
        }
        _ => {
            let mut parameters = Vec::with_capacity(len);
            for (i, expr) in args.iter().enumerate() {
                parameters.push(if cmd.refs.contains(&i) {
                    Argument::Reference(expr.slot()?)
                } else {
                    Argument::Value(expr.eval(vm)?)
                });
            }
            return vm.other(n, &parameters);
        }
    }
    Ok(Value::default())
}
fn array_strings<S: AsRef<str>>(strings: impl IntoIterator<Item = S>) -> Result<Vec<Value>> {
    let mut values = Vec::new();
    for s in strings {
        if values.len() == MAX_ARRAY {
            return Err("Слишком много значений массива.".into());
        }
        values.push(Value::text(s.as_ref().into())?);
    }
    Ok(values)
}
fn text_if_exists(path: &Path) -> Result<String> {
    match path.try_exists() {
        Ok(false) => Ok(String::new()),
        Ok(true) => read_text(path),
        Err(e) => Err(e.to_string()),
    }
}
fn files<H: Host>(n: &str, args: &[Expr], vm: &mut Vm<'_, H>) -> Result<Value> {
    let val = |vm: &mut Vm<'_, H>, i: usize| args[i].eval(vm);
    let s = |vm: &mut Vm<'_, H>, i: usize| Ok::<_, String>(val(vm, i)?.to_string());
    let index = |vm: &mut Vm<'_, H>, i: usize| -> Result<usize> {
        let k = val(vm, i)?.integer()?;
        if k < 1 {
            Err("Номера строк начинаются с 1.".into())
        } else {
            Ok(k as usize - 1)
        }
    };
    let len = args.len();
    if matches!(n, "GETFILELIST" | "GETDIRLIST") {
        let mask = if len == 2 { s(vm, 1)? } else { "*".into() };
        let matches = crate::win::find_files(&vm.directory.join(mask), n == "GETDIRLIST")?;
        *vm.array_mut(args[0].slot()?) = array_strings(matches)?;
        return Ok(Value::default());
    }
    let p = s(vm, 0)?;
    let path = vm.directory.join(p);
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    match n {
        "TFCOUNT" => return Ok(Value::Number(text_if_exists(&path)?.lines().count() as f64)),
        "TFREAD" | "STRREADLN" => {
            let idx = index(vm, 1)?;
            return Value::text(text_if_exists(&path)?.lines().nth(idx).unwrap_or("").into());
        }
        "TFREADARR" => *vm.array_mut(args[1].slot()?) = array_strings(read_text(&path)?.lines())?,
        "TFWRITEARR" => {
            let mut output = String::new();
            for value in vm.array(args[1].slot()?) {
                let line = value.to_string();
                if output.len() + line.len() > crate::language::MAX_SOURCE {
                    return Err("Файл превышает 4 МиБ.".into());
                }
                output.push_str(&line);
                output.push_str("\r\n");
            }
            crate::win::save_file(&path, output.as_bytes())?;
        }
        "TFWRITE" if len == 2 => {
            let line = s(vm, 1)?;
            fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .and_then(|mut f| write!(f, "{line}\r\n"))
                .map_err(err)?;
        }
        "STRWRITELN" => {
            let line = s(vm, 1)?;
            let overwrite = len == 3 && val(vm, 2)?.truth()?;
            if overwrite {
                crate::win::save_file(&path, format!("{line}\r\n").as_bytes())?;
            } else {
                fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(&path)
                    .and_then(|mut f| write!(f, "{line}\r\n"))
                    .map_err(err)?;
            }
        }
        "TFWRITE" | "TFDELETE" => {
            let existing = text_if_exists(&path)?;
            let mut lines: Vec<&str> = existing.lines().collect();
            let new_line = if n == "TFWRITE" {
                Some(s(vm, 1)?)
            } else {
                None
            };
            let i = index(vm, if new_line.is_some() { 2 } else { 1 })?;
            if let Some(ref line) = new_line {
                if i > lines.len() {
                    return Err("Позиция вставки вне файла.".into());
                }
                lines.insert(i, line);
            } else {
                if i >= lines.len() {
                    return Err("Строка вне файла.".into());
                }
                lines.remove(i);
            }
            let mut output = lines.join("\r\n");
            if !lines.is_empty() {
                output.push_str("\r\n");
            }
            crate::win::save_file(&path, output.as_bytes())?;
        }
        "TFCLEAR" => {
            if len == 2 && val(vm, 1)?.truth()? {
                match fs::remove_file(&path) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(err(e)),
                }
            } else {
                crate::win::save_file(&path, b"")?;
            }
        }
        "INIREAD" | "INIWRITE" => {
            let key = s(vm, 1)?;
            let writing = n == "INIWRITE";
            let section_index = if writing { 3 } else { 2 };
            let section = if len > section_index {
                s(vm, section_index)?
            } else {
                "default".into()
            };
            let text = text_if_exists(&path)?;
            let heading = format!("[{section}]");
            let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
            let start = lines
                .iter()
                .position(|l| l.trim().eq_ignore_ascii_case(&heading));
            let end = start.map_or(lines.len(), |i| {
                lines[i + 1..]
                    .iter()
                    .position(|l| l.trim().starts_with('['))
                    .map_or(lines.len(), |j| i + 1 + j)
            });
            let current = start.and_then(|i| {
                (i + 1..end).find(|&j| {
                    let l = lines[j].trim();
                    !l.starts_with([';', '#'])
                        && l.split_once('=')
                            .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(&key))
                })
            });
            if !writing {
                return Value::text(
                    current
                        .and_then(|i| lines[i].split_once('=').map(|(_, v)| v.trim()))
                        .unwrap_or("")
                        .into(),
                );
            }
            let value = s(vm, 2)?;
            let line = format!("{key}={value}");
            if let Some(i) = current {
                lines[i] = line;
            } else if start.is_some() {
                lines.insert(end, line);
            } else {
                lines.push(heading);
                lines.push(line);
            }
            crate::win::save_file(&path, (lines.join("\r\n") + "\r\n").as_bytes())?;
        }
        _ => unreachable!(),
    }
    Ok(flag(false))
}
