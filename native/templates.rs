use crate::win::{self, Handle};

pub const ITEMS: &[(&str, &str)] = &[
    ("Пауза на секунду", "WAIT(1)"),
    (
        "Щелчок в текущей позиции курсора",
        "LCLICK($_XMOUSE, $_YMOUSE)",
    ),
    ("Нажатие клавиши Enter", "KEYPRESS(#ENTER)"),
    ("Ввод строки", "KEYSTRING(\"Текст\")"),
    (
        "Условие IF с двумя ветками",
        "IF($ready = 1)\r\n    PRINT(\"Готово\")\r\nELSE\r\n    PRINT(\"Ожидание\")\r\nEND_IF",
    ),
    (
        "Повторить пять раз",
        "FOR($i=0, $i<5)\r\n    PRINT($i)\r\nEND_CYC",
    ),
    (
        "Объявить и вызвать подпрограмму",
        "SUB(say, $message)\r\n    PRINT($message)\r\nEND_SUB\r\nsay(\"Привет\")",
    ),
    (
        "Записать цвет под курсором в журнал",
        "GETSCREEN\r\nPRINT(PXL($_XMOUSE, $_YMOUSE))",
    ),
    (
        "Найти окно по заголовку",
        "$window = WNDFIND(\"Заголовок\")\r\nPRINT($window)",
    ),
    ("Записать значение в журнал", "PRINT($value)"),
];

pub fn insert(source: Handle, template: &str) {
    const EM_GETSEL: u32 = 0x00b0;
    const EM_SETSEL: u32 = 0x00b1;
    const EM_LINEINDEX: u32 = 0x00bb;
    const EM_LINELENGTH: u32 = 0x00c1;
    const EM_REPLACESEL: u32 = 0x00c2;
    const EM_EXLINEFROMCHAR: u32 = 0x0436;
    let send = |message, w, l| unsafe { win::SendMessageW(source, message, w, l) };
    let mut start = 0u32;
    let mut end = 0u32;
    send(
        EM_GETSEL,
        (&mut start as *mut u32) as usize,
        (&mut end as *mut u32) as isize,
    );
    let line = send(EM_EXLINEFROMCHAR, 0, start as isize);
    let line_start = send(EM_LINEINDEX, line as usize, 0);
    let text = if start as isize == line_start {
        format!("{template}\r\n")
    } else if start == end {
        let line_end = line_start + send(EM_LINELENGTH, start as usize, 0);
        send(EM_SETSEL, line_end as usize, line_end);
        format!("\r\n{template}")
    } else {
        format!("\r\n{template}\r\n")
    };
    send(EM_REPLACESEL, 1, win::wide(&text).as_ptr() as isize);
}

#[cfg(test)]
mod tests {
    use crate::win;
    use std::ptr::{null, null_mut};

    #[test]
    fn every_template_is_valid_cms() {
        for (name, source) in super::ITEMS {
            crate::language::compile(source, std::path::Path::new("template.cms"))
                .unwrap_or_else(|error| panic!("{name}: {error}"));
        }
    }

    #[test]
    fn insertion_keeps_the_line_intact_and_can_be_undone() {
        assert_ne!(
            unsafe { win::LoadLibraryExW(win::wide("msftedit.dll").as_ptr(), 0, 0x800) },
            0
        );
        let comment = format!("//{}\r\n", "x".repeat(1_000));
        let original = format!("{}PRINT(1)", comment.repeat(70));
        let cursor = (1_003 * 70) + 3;
        let editor = unsafe {
            win::CreateWindowExW(
                0,
                win::wide("RICHEDIT50W").as_ptr(),
                null(),
                0x84,
                0,
                0,
                0,
                0,
                0,
                0,
                win::GetModuleHandleW(null()),
                null_mut(),
            )
        };
        assert_ne!(editor, 0);
        unsafe {
            win::SendMessageW(editor, 0x0435, 0, 100_000);
            win::SetWindowTextW(editor, win::wide(&original).as_ptr());
            win::SendMessageW(editor, 0x00b1, cursor, cursor as isize);
        }
        super::insert(editor, "WAIT(1)");
        let inserted = win::control_text(editor).unwrap().replace("\r\n", "\n");
        assert!(inserted.ends_with("\nPRINT(1)\nWAIT(1)"));
        crate::language::compile(&inserted, std::path::Path::new("template.cms")).unwrap();
        assert_ne!(unsafe { win::SendMessageW(editor, 0x00c7, 0, 0) }, 0);
        assert!(win::control_text(editor).unwrap().ends_with("PRINT(1)"));
        unsafe { win::DestroyWindow(editor) };
    }
}
