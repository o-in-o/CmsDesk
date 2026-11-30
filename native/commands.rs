use crate::{
    language::{Expr, Result},
    localization::text,
};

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
            return Err(text::NO_RETURN.with(self.name));
        }
        if !(self.min..=self.max).contains(&len)
            || matches!(self.name, "GETSCREEN" | "COLORMODE") && len != self.min && len != self.max
            || self.name == "LOGSHOW" && len == 2
        {
            return Err(text::ARGUMENT_COUNT.with(self.name));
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
mod files;
mod invoke;
pub(crate) use invoke::invoke;
