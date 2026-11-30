use crate::{
    language::Result,
    win::{self, Handle, Point},
};

#[derive(Clone, Copy)]
pub struct Entry {
    pub label: &'static str,
    pub code: Option<&'static str>,
}

struct Group {
    title: &'static str,
    commands: &'static [Entry],
    groups: &'static [Group],
}

macro_rules! entries {
    ($($name:literal $(=> $code:literal)?),* $(,)?) => { &[$(entry!($name $(=> $code)?)),*] };
}
macro_rules! entry {
    ($name:literal => $code:literal) => {
        Entry {
            label: $name,
            code: Some($code),
        }
    };
    ($name:literal) => {
        Entry {
            label: $name,
            code: None,
        }
    };
}
macro_rules! group {
    ($title:literal, $entries:expr $(, $groups:expr)?) => {
        Group { title: $title, commands: $entries, groups: group!(@children $($groups)?) }
    };
    (@children $groups:expr) => { $groups };
    (@children) => { &[] };
}
macro_rules! keys {
    ($($key:literal),* $(,)?) => { &[$(Entry { label: concat!("#", $key), code: Some(concat!("KEYPRESS(#", $key, ")")) }),*] };
}
macro_rules! variables {
    ($($name:literal),* $(,)?) => { &[$(Entry { label: concat!("$_", $name), code: Some(concat!("$value = $_", $name)) }),*] };
}

const ROOT: Group = group!(
    "Вставка",
    entries!["Разделитель" => "// ──────────────────────────────"],
    &[
        group!(
            "Мышь",
            entries![
                "LCLICK · Левый щелчок" => "LCLICK(100, 100)",
                "LCLICK · Щелчок под курсором" => "LCLICK($_XMOUSE, $_YMOUSE)",
                "RCLICK · Правый щелчок" => "RCLICK(100, 100)",
                "RCLICK · Щелчок под курсором" => "RCLICK($_XMOUSE, $_YMOUSE)",
                "MCLICK · Средняя кнопка" => "MCLICK(100, 100)",
                "DBLCLICK · Двойной щелчок" => "DBLCLICK(100, 100)",
                "LDOWN · Зажать левую кнопку" => "LDOWN(100, 100)",
                "LUP · Отпустить левую кнопку" => "LUP(100, 100)",
                "RDOWN · Зажать правую кнопку" => "RDOWN(100, 100)",
                "RUP · Отпустить правую кнопку" => "RUP(100, 100)",
                "MDOWN · Зажать среднюю кнопку" => "MDOWN(100, 100)",
                "MUP · Отпустить среднюю кнопку" => "MUP(100, 100)",
                "MOVE · Переместить курсор" => "MOVE(100, 100)",
                "MOVER · Сдвинуть курсор" => "MOVER(10, 0)",
                "WHEELDOWN · Прокрутить вниз" => "WHEELDOWN(1)",
                "WHEELUP · Прокрутить вверх" => "WHEELUP(1)",
            ]
        ),
        group!(
            "Клавиатура",
            entries![
                "KEYPRESS · Нажать клавишу" => "KEYPRESS(#A)",
                "KEYDOWN · Зажать клавишу" => "KEYDOWN(#A)",
                "KEYUP · Отпустить клавишу" => "KEYUP(#A)",
                "KEYSTRING · Ввести строку" => "KEYSTRING(\"Текст\")",
                "ISKEYDOWN · Проверить клавишу" => "$pressed = ISKEYDOWN(#A)",
                "GETKEYSDOWN · Получить зажатые клавиши" => "GETKEYSDOWN($keys)",
                "GETKBLAYOUT · Получить раскладку" => "$layout = GETKBLAYOUT($_HWND)",
                "SETKBLAYOUT · Выбрать раскладку" => "SETKBLAYOUT($_HWND, 1033)",
            ],
            &[group!(
                "Набор клавиш",
                keys![
                    "SHIFT",
                    "CTRL",
                    "ALT",
                    "WIN",
                    "RWIN",
                    "ENTER",
                    "SPACE",
                    "TAB",
                    "BACKSPACE",
                    "ESC",
                    "PAGEUP",
                    "PAGEDOWN",
                    "HOME",
                    "END",
                    "INSERT",
                    "DELETE",
                    "UP",
                    "DOWN",
                    "LEFT",
                    "RIGHT",
                    "CAPSLOCK",
                    "NUMLOCK",
                    "SCROLLLOCK",
                    "PRINTSCREEN",
                    "PAUSE",
                ],
                &[
                    group!(
                        "Цифры",
                        keys!["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]
                    ),
                    group!(
                        "Буквы",
                        keys![
                            "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N",
                            "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z"
                        ]
                    ),
                    group!(
                        "F1–F12",
                        keys![
                            "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11",
                            "F12"
                        ]
                    ),
                ]
            )]
        ),
        group!(
            "Экран",
            entries![
                "GETSCREEN · Снять экран в буфер" => "GETSCREEN",
                "GETSCREEN · Снять область в буфер" => "GETSCREEN(0, 0, 100, 100)",
                "SCREENSHOT · Сохранить снимок" => "SCREENSHOT",
                "SCREENSHOTEX · Сохранить область" => "SCREENSHOTEX(0, 0, 100, 100, \"screen_\", 0)",
                "SCREENSHOTFIX · Сохранить в заданный файл" => "SCREENSHOTFIX(0, 0, 100, 100, \"screen.bmp\")",
            ],
            &[
                group!(
                    "Поиск и пиксели",
                    entries![
                        "PXL · Прочитать цвет" => "$color = PXL(10, 10)",
                        "SCANPXL · Найти все пиксели цвета" => "SCANPXL($points, 0, 0, 100, 100, 255)",
                        "SCANPICTURE · Найти все совпадения BMP" => "SCANPICTURE($points, 0, 0, 100, 100, \"image.bmp\")",
                        "IF_PIXEL_IN · Проверить наличие цвета" => "IF_PIXEL_IN(0, 0, 100, 100, 255)\r\n    PRINT($_RETURN1, $_RETURN2)\r\nEND_IF",
                        "IF_PICTURE_IN · Проверить наличие BMP" => "IF_PICTURE_IN(0, 0, 100, 100, \"image.bmp\")\r\n    PRINT($_RETURN1, $_RETURN2)\r\nEND_IF",
                        "PXLCOUNT · Посчитать пиксели" => "$count = PXLCOUNT(0, 0, 100, 100, 255)",
                        "PXLXOR · Вычислить XOR цветов" => "$hash = PXLXOR(0, 0, 100, 100)",
                        "PXLCRC · Вычислить CRC32" => "$hash = PXLCRC(0, 0, 100, 100)",
                        "PXLREPLACE · Заменить цвет" => "PXLREPLACE(0, 0, 100, 100, 255, 0)",
                    ]
                ),
                group!(
                    "Цветокоррекция",
                    entries![
                        "COLORMODE · Сократить палитру" => "COLORMODE(6, 0, 0, 100, 100)",
                        "COLORGEN · Собрать цвет из RGB" => "$color = COLORGEN(255, 255, 255)",
                        "COLORR · Красный канал" => "$red = COLORR($color)",
                        "COLORG · Зелёный канал" => "$green = COLORG($color)",
                        "COLORB · Синий канал" => "$blue = COLORB($color)",
                    ]
                ),
            ]
        ),
        group!(
            "Вычисления",
            entries![
                "DEFINE · Объявить переменную" => "DEFINE($value, 0)",
                "UNDEFINE · Удалить переменную" => "UNDEFINE($value)",
                "INC · Изменить число" => "INC($value, 1)",
                "RND · Выбрать число из диапазона" => "$value = RND(1, 5)",
                "RNDFROM · Выбрать из списка" => "$value = RNDFROM(1, 3, 5)",
                "DIST · Измерить расстояние" => "$value = DIST(0, 0, 3, 3)",
                "ABS · Модуль" => "$value = ABS(-10)",
                "INT · Целая часть" => "$value = INT(25.5)",
                "NUM · Преобразовать в число" => "$value = NUM(\"25.5\")",
                "SIN · Синус" => "$value = SIN(45)",
                "COS · Косинус" => "$value = COS(45)",
                "ARCSIN · Арксинус" => "$value = ARCSIN(0.5)",
                "ARCCOS · Арккосинус" => "$value = ARCCOS(0.5)",
                "SQRT · Квадратный корень" => "$value = SQRT(4)",
                "POW · Степень" => "$value = POW(4, 2)",
                "ROUND · Округлить" => "$value = ROUND(25.5, 0)",
                "ARRPUSH · Добавить элемент" => "ARRPUSH($array, 123)",
                "ARRPOP · Извлечь последний элемент" => "$value = ARRPOP($array)",
                "ARRSIZE · Размер массива" => "$size = ARRSIZE($array)",
                "ARRSORT · Отсортировать массив" => "ARRSORT($array)",
                "TFREADARR · Загрузить массив" => "TFREADARR(\"input.txt\", $array)",
                "TFWRITEARR · Сохранить массив" => "TFWRITEARR(\"output.txt\", $array)",
                "STRSEPARATE · Разбить строку" => "STRSEPARATE(\"1:2:3\", \":\", $array)",
            ]
        ),
        group!(
            "Условия, циклы и подпрограммы",
            entries![
                "IF · Условие" => "IF($value = 1)\r\n    PRINT($value)\r\nEND_IF",
                "IF / ELSE · Две ветви" => "IF($value = 1)\r\n    PRINT(\"Да\")\r\nELSE\r\n    PRINT(\"Нет\")\r\nEND_IF",
                "IF_KEYDOWN · Условие по клавише" => "IF_KEYDOWN(#ESC)\r\n    HALT\r\nEND_IF",
                "SWITCH · Выбор варианта" => "SWITCH($value)\r\nCASE(1)\r\n    PRINT(1)\r\nDEFAULT\r\n    PRINT(0)\r\nEND_SWITCH",
                "FOR · Цикл со счётчиком" => "FOR($i=0, $i<5)\r\n    PRINT($i)\r\nEND_CYC",
                "WHILE · Цикл с условием" => "WHILE($i < 5)\r\n    INC($i, 1)\r\nEND_CYC",
                "BREAK · Выйти из цикла" => "WHILE(1)\r\n    BREAK\r\nEND_CYC",
                "SUB · Подпрограмма" => "SUB(work, $value)\r\n    PRINT($value)\r\nEND_SUB\r\nwork(1)",
                "GOSUB · Вызов без аргументов" => "SUB(work)\r\n    PRINT(1)\r\nEND_SUB\r\nGOSUB(work)",
                "THREAD · Поток и управление" => "THREAD(work, 0)\r\n    WAIT(1)\r\nEND_THREAD\r\nSETTHREAD(work, 1)\r\nWAIT(2)",
                "IF_TIME · Синтаксис 4.13 не подтверждён",
            ]
        ),
        group!(
            "Строки и файлы",
            entries![
                "SETVAR · Записать по имени" => "SETVAR(\"value\", 1)",
                "GETVAR · Прочитать по имени" => "$value = GETVAR(\"value\")",
                "CHAR · Символ по коду" => "$text = CHAR(65)",
                "STR · Преобразовать в строку" => "$text = STR(123)",
                "FROMCLIP · Прочитать буфер обмена" => "$text = FROMCLIP()",
                "TOCLIP · Записать в буфер обмена" => "TOCLIP(\"Текст\")",
                "HTTPGET · Выполнить HTTP GET" => "$response = HTTPGET(\"https://example.com/\")",
                "HTTPPOST · Синтаксис 4.13 не подтверждён",
                "INIREAD · Прочитать настройку" => "$value = INIREAD(\"config.ini\", \"name\", \"section\")",
                "INIWRITE · Записать настройку" => "INIWRITE(\"config.ini\", \"name\", \"value\", \"section\")",
            ],
            &[
                group!(
                    "Функции строк",
                    entries![
                        "STRLEN · Длина" => "$length = STRLEN(\"текст\")",
                        "STRCUT · Фрагмент по длине" => "$text = STRCUT(\"текст\", 1, 3)",
                        "STRCUT2 · Фрагмент по границам" => "$text = STRCUT2(\"текст\", 1, 3)",
                        "STRFILTER · Отфильтровать символы" => "$text = STRFILTER(\"abc\", \"a\", 0)",
                        "STRPOS · Найти подстроку" => "$position = STRPOS(\"текст\", \"кс\")",
                        "STRCONCAT · Объединить строки" => "$text = STRCONCAT(\"а\", \"б\")",
                        "STRREPLACE · Заменить подстроку" => "$text = STRREPLACE(\"abc\", \"a\", \"b\")",
                        "STRMD5 · Вычислить MD5" => "$hash = STRMD5(\"текст\")",
                        "STRSEPARATE · Разбить строку" => "STRSEPARATE(\"1:2:3\", \":\", $array)",
                    ]
                ),
                group!(
                    "Текстовые файлы",
                    entries![
                        "STRREADLN · Прочитать строку" => "$text = STRREADLN(\"input.txt\", 1)",
                        "STRWRITELN · Записать строку" => "STRWRITELN(\"output.txt\", \"текст\", 0)",
                        "TFREAD · Прочитать строку по номеру" => "$text = TFREAD(\"input.txt\", 1)",
                        "TFWRITE · Записать строку по номеру" => "TFWRITE(\"output.txt\", \"текст\", 1)",
                        "TFREADARR · Загрузить массив" => "TFREADARR(\"input.txt\", $array)",
                        "TFWRITEARR · Сохранить массив" => "TFWRITEARR(\"output.txt\", $array)",
                        "TFCOUNT · Посчитать строки" => "$count = TFCOUNT(\"input.txt\")",
                        "TFDELETE · Удалить строку" => "TFDELETE(\"output.txt\", 1)",
                        "TFCLEAR · Очистить файл" => "TFCLEAR(\"output.txt\", 0)",
                    ]
                ),
            ]
        ),
        group!(
            "Окна WinAPI",
            entries![
                "HGET · Окно по координатам" => "$window = HGET($_XMOUSE, $_YMOUSE)",
                "HSET · Привязать выполнение к окну" => "HSET($window, 1)",
                "HSET · Снять привязку" => "HSET(0, 0)",
                "HGETTEXT · Прочитать текст элемента" => "$text = HGETTEXT($window)",
                "HSETTEXT · Задать текст элемента" => "HSETTEXT($window, \"Текст\")",
                "HGETPID · Получить PID окна" => "$pid = HGETPID($window)",
                "WNDFIND · Найти окно по заголовку" => "$window = WNDFIND(\"Заголовок\")",
                "WNDPOS · Переместить окно" => "WNDPOS($window, 100, 100)",
                "WNDSIZE · Изменить размер окна" => "WNDSIZE($window, 800, 600)",
                "WNDSTATE · Изменить состояние окна" => "WNDSTATE($window, 1)",
                "WNDGETINFO · Прочитать геометрию" => "WNDGETINFO($window, $x, $y, $width, $height)",
                "WNDSETINFO · Задать геометрию" => "WNDSETINFO($window, 100, 100, 800, 600)",
                "WNDBUMP · Активировать окно" => "WNDBUMP($window)",
                "WNDACTIVATE · Активировать окно" => "WNDACTIVATE($window)",
                "SENDMESSAGE · Синхронное сообщение" => "SENDMESSAGE($_HWND_SELF, 1024, 1, 2)",
                "POSTMESSAGE · Сообщение через очередь" => "POSTMESSAGE($_HWND_SELF, 1024, 1, 2)",
                "GETMESSAGE · Прочитать сообщение" => "GETMESSAGE($w, $l, $fresh)",
            ]
        ),
        group!(
            "Журнал",
            entries![
                "PRINT · Вывести значение" => "PRINT($value)",
                "LOGWRITE · Записать сообщение" => "LOGWRITE(\"Сообщение\")",
                "LOGCLEAR · Очистить журнал" => "LOGCLEAR",
                "LOGSHOW · Показать журнал" => "LOGSHOW(1)",
                "LOGSHOW · Скрыть журнал" => "LOGSHOW(0)",
            ]
        ),
        group!(
            "Сигналы",
            entries![
                "SOUND · Воспроизвести WAV" => "SOUND(\"sound.wav\")",
                "BEEP · Издать сигнал" => "BEEP(800, 200)",
                "HINTPOPUP · Показать уведомление" => "HINTPOPUP(\"Сообщение\", \"Заголовок\")",
                "TRAYSAY · Синтаксис 4.13 не подтверждён",
            ]
        ),
        group!(
            "Задержки",
            entries![
                "50 мс" => "WAITMS(50)", "100 мс" => "WAITMS(100)", "300 мс" => "WAITMS(300)",
                "500 мс" => "WAITMS(500)", "1 секунда" => "WAIT(1)", "1 минута" => "WAIT(60)",
                "5 минут" => "WAIT(300)", "10 минут" => "WAIT(600)", "15 минут" => "WAIT(900)",
                "30 минут" => "WAIT(1800)", "1 час" => "WAIT(3600)",
            ]
        ),
        group!(
            "Системные переменные",
            variables![
                "XMOUSE",
                "YMOUSE",
                "XMIN",
                "YMIN",
                "XMAX",
                "YMAX",
                "RETURN1",
                "RETURN2",
                "CURSOR",
                "MS",
                "TIME_T",
                "TIME_H",
                "TIME_M",
                "TIME_S",
                "DATE_D",
                "DATE_M",
                "DATE_Y",
                "DATE_STR",
                "TIME_STR",
                "HWND",
                "HWND_SELF",
                "VER_SELF",
                "VER_SYS",
                "ARCH_SYS",
                "PDIR",
                "PARAM_STR",
                "LINE",
            ]
        ),
        group!(
            "Прочее",
            entries![
                "#name · Название сценария" => "#name \"Сценарий\"",
                "#include · Подключить файл" => "// #include \"library.cms\"",
                "#logfile · Сохранить журнал" => "#logfile \"journal.txt\"",
                "#autorun · Запускать при открытии извне" => "#autorun",
                "#define · Подставить значение" => "#define delay:100\r\nWAITMS(delay)",
                "EXECUTE · Открыть внешний файл" => "EXECUTE(\"document.txt\")",
                "INPUTBOX · Запросить строку" => "$text = INPUTBOX(\"Введите текст\", \"\", 10)",
                "DIALOGBOX · Показать диалог" => "$answer = DIALOGBOX(\"Продолжить?\", 4, 2)",
                "MSGBOX · Показать сообщение" => "MSGBOX(\"Готово\")",
                "RADIOBOX · Выбрать вариант" => "$answer = RADIOBOX(\"Выберите вариант\", \"Первый\", \"Второй\")",
                "GETFILELIST · Получить список файлов" => "GETFILELIST($files)",
                "GETDIRLIST · Получить список каталогов" => "GETDIRLIST($directories)",
                "GOTO · Перейти к метке" => "GOTO(next)\r\nPRINT(\"Пропущено\")\r\nnext:",
                "HALT · Остановить сценарий" => "HALT",
                "HALT(1) · Остановить и закрыть" => "HALT(1)",
                "CALL · Старые плагины пока недоступны",
                "READMEM · Пока недоступна",
                "WRITEMEM · Пока недоступна",
                "#ps2_mouse · Требуется старый драйвер",
                "#ps2_keyboard · Требуется старый драйвер",
            ]
        ),
    ]
);

const FIRST_ID: u16 = 2000;

pub fn entry(id: u16) -> Option<Entry> {
    fn at(group: &Group, index: &mut usize) -> Option<Entry> {
        for child in group.groups {
            if let Some(entry) = at(child, index) {
                return Some(entry);
            }
        }
        if let Some(entry) = group.commands.get(*index) {
            return Some(*entry);
        }
        *index -= group.commands.len();
        None
    }
    at(&ROOT, &mut usize::from(id.checked_sub(FIRST_ID)?))
}

#[link(name = "user32")]
unsafe extern "system" {
    fn DestroyMenu(menu: Handle) -> i32;
    fn TrackPopupMenu(
        menu: Handle,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        owner: Handle,
        rect: *const win::Rect,
    ) -> u32;
}

struct Popup(Handle);

impl Drop for Popup {
    fn drop(&mut self) {
        unsafe { DestroyMenu(self.0) };
    }
}

fn build(group: &Group, index: &mut u16) -> Result<Popup> {
    let menu = Popup(unsafe { win::CreatePopupMenu() });
    win::require(menu.0 != 0, "CreatePopupMenu")?;
    for child in group.groups {
        attach(menu.0, child.title, build(child, index)?)?;
    }
    for command in group.commands {
        let flags = if command.code.is_some() { 0 } else { 3 };
        append(menu.0, flags, usize::from(*index), command.label)?;
        *index += 1;
    }
    Ok(menu)
}

fn append(menu: Handle, flags: u32, id: usize, title: &str) -> Result<()> {
    win::require(
        unsafe { win::AppendMenuW(menu, flags, id, win::wide(title).as_ptr()) } != 0,
        "AppendMenuW",
    )
}

fn attach(parent: Handle, title: &str, menu: Popup) -> Result<()> {
    append(parent, 0x10, menu.0 as usize, title)?;
    std::mem::forget(menu);
    Ok(())
}

pub fn add_to(menu: Handle) -> Result<()> {
    let mut first = FIRST_ID;
    attach(menu, ROOT.title, build(&ROOT, &mut first)?)
}

pub fn choose(owner: Handle, screen: Point) -> Result<Option<Entry>> {
    let mut first = FIRST_ID;
    let menu = build(&ROOT, &mut first)?;
    let id = unsafe {
        TrackPopupMenu(
            menu.0,
            0x182,
            screen.x,
            screen.y,
            0,
            owner,
            std::ptr::null(),
        )
    };
    Ok(entry(id as u16).filter(|entry| entry.code.is_some()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_covers_every_builtin_and_offers_compilable_examples() {
        let examples: Vec<_> = (FIRST_ID..=u16::MAX)
            .map_while(entry)
            .filter_map(|entry| entry.code.map(|code| (entry.label, code)))
            .collect();
        println!("{} enabled entries in the shared catalogue", examples.len());
        for (label, code) in &examples {
            crate::language::compile(code, std::path::Path::new("catalog.cms"))
                .unwrap_or_else(|error| panic!("{label}: {error}"));
        }
        for command in crate::commands::COMMANDS {
            assert!(
                examples.iter().any(|(_, code)| code
                    .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .any(|word| word == command.name)),
                "{}",
                command.name
            );
        }
        let mut first = FIRST_ID;
        let menu = build(&ROOT, &mut first).unwrap();
        assert_ne!(menu.0, 0);
        assert!(entry(FIRST_ID).is_some());
    }
}
