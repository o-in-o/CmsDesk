use crate::{
    language::{Expr, MAX_ARRAY, Result, Value, flag, read_text},
    localization::text,
    vm::{Host, Vm},
};
use std::{fs, io::Write, path::Path};

pub(super) fn array_strings<S: AsRef<str>>(
    strings: impl IntoIterator<Item = S>,
) -> Result<Vec<Value>> {
    let mut values = Vec::new();
    for s in strings {
        if values.len() == MAX_ARRAY {
            return Err(text::ARRAY_SIZE.get().into());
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
pub(super) fn files<H: Host>(n: &str, args: &[Expr], vm: &mut Vm<'_, H>) -> Result<Value> {
    let val = |vm: &mut Vm<'_, H>, i: usize| args[i].eval(vm);
    let s = |vm: &mut Vm<'_, H>, i: usize| Ok::<_, String>(val(vm, i)?.to_string());
    let index = |vm: &mut Vm<'_, H>, i: usize| -> Result<usize> {
        let k = val(vm, i)?.integer()?;
        if k < 1 {
            Err(text::LINE_NUMBER.get().into())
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
                    return Err(text::FILE_SIZE.get().into());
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
                    return Err(text::INSERTION_BOUNDS.get().into());
                }
                lines.insert(i, line);
            } else {
                if i >= lines.len() {
                    return Err(text::LINE_BOUNDS.get().into());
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
