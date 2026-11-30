use super::Command;
use super::files::{array_strings, files};
use crate::{
    language::{Expr, MAX_TEXT, Result, Value, finite},
    localization::text,
    vm::{Argument, Host, Vm},
};

pub(crate) fn invoke<H: Host>(cmd: &Command, args: &[Expr], vm: &mut Vm<'_, H>) -> Result<Value> {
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
                return Err(text::STRING_TOO_LARGE.get().into());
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
                return Err(text::RND_RANGE.get().into());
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
                    .ok_or(text::CHAR_CODE.get())?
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
                return Err(text::REPLACEMENT_TOO_LONG.get().into());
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
