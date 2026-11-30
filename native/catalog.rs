use crate::{
    language::Result,
    localization::Translation,
    win::{self, Handle, Point},
};

#[derive(Clone, Copy)]
pub struct Entry {
    pub label: Translation,
    pub code: Option<&'static str>,
}

struct Group {
    title: Translation,
    commands: &'static [Entry],
    groups: &'static [Group],
}

macro_rules! entries {
    ($($name:expr $(=> $code:literal)?),* $(,)?) => { &[$(entry!($name $(=> $code)?)),*] };
}
macro_rules! entry {
    ($name:expr => $code:literal) => {
        Entry {
            label: $name,
            code: Some($code),
        }
    };
    ($name:expr) => {
        Entry {
            label: $name,
            code: None,
        }
    };
}
macro_rules! group {
    ($title:expr, $entries:expr $(, $groups:expr)?) => {
        Group { title: $title, commands: $entries, groups: group!(@children $($groups)?) }
    };
    (@children $groups:expr) => { $groups };
    (@children) => { &[] };
}
macro_rules! keys {
    ($($key:literal),* $(,)?) => { &[$(Entry { label: Translation::invariant(concat!("#", $key)), code: Some(concat!("KEYPRESS(#", $key, ")")) }),*] };
}
macro_rules! variables {
    ($($name:literal),* $(,)?) => { &[$(Entry { label: Translation::invariant(concat!("$_", $name)), code: Some(concat!("$value = $_", $name)) }),*] };
}

macro_rules! label {
    ($command:literal; $en:literal, $ru:literal, $es:literal, $zh:literal, $hi:literal) => {
        Translation::new(
            concat!($command, " · ", $en),
            concat!($command, " · ", $ru),
            concat!($command, " · ", $es),
            concat!($command, " · ", $zh),
            concat!($command, " · ", $hi),
        )
    };
}

const ROOT: Group = group!(
    Translation::new("Insert", "Вставка", "Insertar", "插入", "डालें"),
    entries![Translation::new("Separator", "Разделитель", "Separador", "分隔线", "विभाजक") => "// ──────────────────────────────"],
    &[
        group!(
            Translation::new("Mouse", "Мышь", "Ratón", "鼠标", "माउस"),
            entries![
                label!("LCLICK"; "Left click", "Левый щелчок", "Clic izquierdo", "左键单击", "बायाँ क्लिक") => "LCLICK(100, 100)",
                label!("LCLICK"; "Click at the pointer", "Щелчок под курсором", "Clic en la posición del puntero", "在指针处单击", "पॉइंटर की जगह पर क्लिक") => "LCLICK($_XMOUSE, $_YMOUSE)",
                label!("RCLICK"; "Right click", "Правый щелчок", "Clic derecho", "右键单击", "दायाँ क्लिक") => "RCLICK(100, 100)",
                label!("RCLICK"; "Click at the pointer", "Щелчок под курсором", "Clic en la posición del puntero", "在指针处单击", "पॉइंटर की जगह पर क्लिक") => "RCLICK($_XMOUSE, $_YMOUSE)",
                label!("MCLICK"; "Middle click", "Средняя кнопка", "Clic central", "中键单击", "बीच वाले बटन से क्लिक") => "MCLICK(100, 100)",
                label!("DBLCLICK"; "Double-click", "Двойной щелчок", "Doble clic", "双击", "डबल क्लिक") => "DBLCLICK(100, 100)",
                label!("LDOWN"; "Hold the left button", "Зажать левую кнопку", "Mantener pulsado el botón izquierdo", "按住左键", "बायाँ बटन दबाए रखें") => "LDOWN(100, 100)",
                label!("LUP"; "Release the left button", "Отпустить левую кнопку", "Soltar el botón izquierdo", "松开左键", "बायाँ बटन छोड़ें") => "LUP(100, 100)",
                label!("RDOWN"; "Hold the right button", "Зажать правую кнопку", "Mantener pulsado el botón derecho", "按住右键", "दायाँ बटन दबाए रखें") => "RDOWN(100, 100)",
                label!("RUP"; "Release the right button", "Отпустить правую кнопку", "Soltar el botón derecho", "松开右键", "दायाँ बटन छोड़ें") => "RUP(100, 100)",
                label!("MDOWN"; "Hold the middle button", "Зажать среднюю кнопку", "Mantener pulsado el botón central", "按住中键", "बीच वाला बटन दबाए रखें") => "MDOWN(100, 100)",
                label!("MUP"; "Release the middle button", "Отпустить среднюю кнопку", "Soltar el botón central", "松开中键", "बीच वाला बटन छोड़ें") => "MUP(100, 100)",
                label!("MOVE"; "Move the pointer", "Переместить курсор", "Mover el puntero", "移动指针", "पॉइंटर ले जाएँ") => "MOVE(100, 100)",
                label!("MOVER"; "Move the pointer by an offset", "Сдвинуть курсор", "Desplazar el puntero", "按偏移量移动指针", "पॉइंटर को तय दूरी से खिसकाएँ") => "MOVER(10, 0)",
                label!("WHEELDOWN"; "Scroll down", "Прокрутить вниз", "Desplazar hacia abajo", "向下滚动", "नीचे स्क्रॉल करें") => "WHEELDOWN(1)",
                label!("WHEELUP"; "Scroll up", "Прокрутить вверх", "Desplazar hacia arriba", "向上滚动", "ऊपर स्क्रॉल करें") => "WHEELUP(1)",
            ]
        ),
        group!(
            Translation::new("Keyboard", "Клавиатура", "Teclado", "键盘", "कीबोर्ड"),
            entries![
                label!("KEYPRESS"; "Press a key", "Нажать клавишу", "Pulsar una tecla", "按键", "कुंजी दबाएँ") => "KEYPRESS(#A)",
                label!("KEYDOWN"; "Hold a key", "Зажать клавишу", "Mantener pulsada una tecla", "按住键", "कुंजी दबाए रखें") => "KEYDOWN(#A)",
                label!("KEYUP"; "Release a key", "Отпустить клавишу", "Soltar una tecla", "松开键", "कुंजी छोड़ें") => "KEYUP(#A)",
                label!("KEYSTRING"; "Type a string", "Ввести строку", "Escribir una cadena", "输入字符串", "स्ट्रिंग टाइप करें") => "KEYSTRING(\"Текст\")",
                label!("ISKEYDOWN"; "Check a key’s state", "Проверить клавишу", "Comprobar el estado de una tecla", "检查按键状态", "कुंजी की स्थिति जाँचें") => "$pressed = ISKEYDOWN(#A)",
                label!("GETKEYSDOWN"; "Get the keys held down", "Получить зажатые клавиши", "Obtener las teclas pulsadas", "获取按住的键", "दबी हुई कुंजियाँ पाएँ") => "GETKEYSDOWN($keys)",
                label!("GETKBLAYOUT"; "Get the keyboard layout", "Получить раскладку", "Obtener la distribución del teclado", "获取键盘布局", "कीबोर्ड लेआउट पाएँ") => "$layout = GETKBLAYOUT($_HWND)",
                label!("SETKBLAYOUT"; "Set the keyboard layout", "Выбрать раскладку", "Cambiar la distribución del teclado", "设置键盘布局", "कीबोर्ड लेआउट सेट करें") => "SETKBLAYOUT($_HWND, 1033)",
            ],
            &[group!(
                Translation::new("Keys", "Набор клавиш", "Teclas", "按键", "कुंजियाँ"),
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
                        Translation::new("Digits", "Цифры", "Dígitos", "数字", "अंक"),
                        keys!["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]
                    ),
                    group!(
                        Translation::new("Letters", "Буквы", "Letras", "字母", "अक्षर"),
                        keys![
                            "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N",
                            "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z"
                        ]
                    ),
                    group!(
                        Translation::invariant("F1–F12"),
                        keys![
                            "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11",
                            "F12"
                        ]
                    ),
                ]
            )]
        ),
        group!(
            Translation::new("Screen", "Экран", "Pantalla", "屏幕", "स्क्रीन"),
            entries![
                label!("GETSCREEN"; "Capture the screen to a buffer", "Снять экран в буфер", "Capturar la pantalla en el búfer", "将屏幕捕获到缓冲区", "स्क्रीन को बफ़र में कैप्चर करें") => "GETSCREEN",
                label!("GETSCREEN"; "Capture an area to a buffer", "Снять область в буфер", "Capturar un área en el búfer", "将区域捕获到缓冲区", "स्क्रीन का क्षेत्र बफ़र में कैप्चर करें") => "GETSCREEN(0, 0, 100, 100)",
                label!("SCREENSHOT"; "Save a screenshot", "Сохранить снимок", "Guardar una captura de pantalla", "保存屏幕截图", "स्क्रीनशॉट सहेजें") => "SCREENSHOT",
                label!("SCREENSHOTEX"; "Save a screen area", "Сохранить область", "Guardar una región de la pantalla", "保存屏幕区域", "स्क्रीन का क्षेत्र सहेजें") => "SCREENSHOTEX(0, 0, 100, 100, \"screen_\", 0)",
                label!("SCREENSHOTFIX"; "Save to a specified file", "Сохранить в заданный файл", "Guardar en el archivo indicado", "保存到指定文件", "तय फ़ाइल में सहेजें") => "SCREENSHOTFIX(0, 0, 100, 100, \"screen.bmp\")",
            ],
            &[
                group!(
                    Translation::new(
                        "Search and pixels",
                        "Поиск и пиксели",
                        "Búsqueda y píxeles",
                        "查找和像素",
                        "खोज और पिक्सेल"
                    ),
                    entries![
                        label!("PXL"; "Read a color", "Прочитать цвет", "Leer un color", "读取颜色", "रंग पढ़ें") => "$color = PXL(10, 10)",
                        label!("SCANPXL"; "Find all pixels of a color", "Найти все пиксели цвета", "Buscar todos los píxeles de un color", "查找指定颜色的所有像素", "किसी रंग के सभी पिक्सेल ढूँढें") => "SCANPXL($points, 0, 0, 100, 100, 255)",
                        label!("SCANPICTURE"; "Find all BMP matches", "Найти все совпадения BMP", "Buscar todas las coincidencias BMP", "查找所有 BMP 匹配项", "सभी BMP मिलान ढूँढें") => "SCANPICTURE($points, 0, 0, 100, 100, \"image.bmp\")",
                        label!("IF_PIXEL_IN"; "Check for a color", "Проверить наличие цвета", "Comprobar si hay un color", "检查是否存在指定颜色", "रंग की मौजूदगी जाँचें") => "IF_PIXEL_IN(0, 0, 100, 100, 255)\r\n    PRINT($_RETURN1, $_RETURN2)\r\nEND_IF",
                        label!("IF_PICTURE_IN"; "Check for a BMP match", "Проверить наличие BMP", "Comprobar si hay una coincidencia BMP", "检查是否有 BMP 匹配项", "BMP मिलान जाँचें") => "IF_PICTURE_IN(0, 0, 100, 100, \"image.bmp\")\r\n    PRINT($_RETURN1, $_RETURN2)\r\nEND_IF",
                        label!("PXLCOUNT"; "Count pixels", "Посчитать пиксели", "Contar píxeles", "统计像素", "पिक्सेल गिनें") => "$count = PXLCOUNT(0, 0, 100, 100, 255)",
                        label!("PXLXOR"; "Compute the XOR of colors", "Вычислить XOR цветов", "Calcular el XOR de los colores", "计算颜色的异或", "रंगों का XOR निकालें") => "$hash = PXLXOR(0, 0, 100, 100)",
                        label!("PXLCRC"; "Compute CRC32", "Вычислить CRC32", "Calcular CRC32", "计算 CRC32", "CRC32 निकालें") => "$hash = PXLCRC(0, 0, 100, 100)",
                        label!("PXLREPLACE"; "Replace a color", "Заменить цвет", "Reemplazar un color", "替换颜色", "रंग बदलें") => "PXLREPLACE(0, 0, 100, 100, 255, 0)",
                    ]
                ),
                group!(
                    Translation::new(
                        "Color adjustments",
                        "Цветокоррекция",
                        "Ajustes de color",
                        "颜色调整",
                        "रंग समायोजन"
                    ),
                    entries![
                        label!("COLORMODE"; "Reduce the palette", "Сократить палитру", "Reducir la paleta", "减少调色板颜色", "पैलेट में रंग घटाएँ") => "COLORMODE(6, 0, 0, 100, 100)",
                        label!("COLORGEN"; "Build a color from RGB", "Собрать цвет из RGB", "Crear un color a partir de RGB", "用 RGB 生成颜色", "RGB से रंग बनाएँ") => "$color = COLORGEN(255, 255, 255)",
                        label!("COLORR"; "Red channel", "Красный канал", "Canal rojo", "红色通道", "लाल चैनल") => "$red = COLORR($color)",
                        label!("COLORG"; "Green channel", "Зелёный канал", "Canal verde", "绿色通道", "हरा चैनल") => "$green = COLORG($color)",
                        label!("COLORB"; "Blue channel", "Синий канал", "Canal azul", "蓝色通道", "नीला चैनल") => "$blue = COLORB($color)",
                    ]
                ),
            ]
        ),
        group!(
            Translation::new("Calculations", "Вычисления", "Cálculos", "计算", "गणनाएँ"),
            entries![
                label!("DEFINE"; "Declare a variable", "Объявить переменную", "Declarar una variable", "声明变量", "वैरिएबल घोषित करें") => "DEFINE($value, 0)",
                label!("UNDEFINE"; "Remove a variable", "Удалить переменную", "Eliminar una variable", "删除变量", "वैरिएबल हटाएँ") => "UNDEFINE($value)",
                label!("INC"; "Change a number", "Изменить число", "Cambiar un número", "更改数值", "संख्या बदलें") => "INC($value, 1)",
                label!("RND"; "Pick a number in a range", "Выбрать число из диапазона", "Elegir un número de un intervalo", "从范围内选取数值", "सीमा से संख्या चुनें") => "$value = RND(1, 5)",
                label!("RNDFROM"; "Pick from a list", "Выбрать из списка", "Elegir de una lista", "从列表中选取", "सूची से चुनें") => "$value = RNDFROM(1, 3, 5)",
                label!("DIST"; "Measure distance", "Измерить расстояние", "Medir la distancia", "测量距离", "दूरी मापें") => "$value = DIST(0, 0, 3, 3)",
                label!("ABS"; "Absolute value", "Модуль", "Valor absoluto", "绝对值", "निरपेक्ष मान") => "$value = ABS(-10)",
                label!("INT"; "Integer part", "Целая часть", "Parte entera", "整数部分", "पूर्णांक भाग") => "$value = INT(25.5)",
                label!("NUM"; "Convert to a number", "Преобразовать в число", "Convertir en número", "转换为数值", "संख्या में बदलें") => "$value = NUM(\"25.5\")",
                label!("SIN"; "Sine", "Синус", "Seno", "正弦", "साइन") => "$value = SIN(45)",
                label!("COS"; "Cosine", "Косинус", "Coseno", "余弦", "कोसाइन") => "$value = COS(45)",
                label!("ARCSIN"; "Arcsine", "Арксинус", "Arcoseno", "反正弦", "आर्कसाइन") => "$value = ARCSIN(0.5)",
                label!("ARCCOS"; "Arccosine", "Арккосинус", "Arcocoseno", "反余弦", "आर्ककोसाइन") => "$value = ARCCOS(0.5)",
                label!("SQRT"; "Square root", "Квадратный корень", "Raíz cuadrada", "平方根", "वर्गमूल") => "$value = SQRT(4)",
                label!("POW"; "Raise to a power", "Степень", "Elevar a una potencia", "乘方", "घात निकालें") => "$value = POW(4, 2)",
                label!("ROUND"; "Round a number", "Округлить", "Redondear un número", "舍入数值", "संख्या को राउंड करें") => "$value = ROUND(25.5, 0)",
                label!("ARRPUSH"; "Append an item", "Добавить элемент", "Añadir un elemento", "追加元素", "आइटम जोड़ें") => "ARRPUSH($array, 123)",
                label!("ARRPOP"; "Pop the last item", "Извлечь последний элемент", "Extraer el último elemento", "弹出末尾元素", "आखिरी आइटम निकालें") => "$value = ARRPOP($array)",
                label!("ARRSIZE"; "Array size", "Размер массива", "Tamaño del arreglo", "数组大小", "ऐरे का आकार") => "$size = ARRSIZE($array)",
                label!("ARRSORT"; "Sort an array", "Отсортировать массив", "Ordenar un arreglo", "对数组排序", "ऐरे को क्रम में लगाएँ") => "ARRSORT($array)",
                label!("TFREADARR"; "Load an array", "Загрузить массив", "Cargar un arreglo", "加载数组", "ऐरे लोड करें") => "TFREADARR(\"input.txt\", $array)",
                label!("TFWRITEARR"; "Save an array", "Сохранить массив", "Guardar un arreglo", "保存数组", "ऐरे सहेजें") => "TFWRITEARR(\"output.txt\", $array)",
                label!("STRSEPARATE"; "Split a string", "Разбить строку", "Dividir una cadena", "拆分字符串", "स्ट्रिंग बाँटें") => "STRSEPARATE(\"1:2:3\", \":\", $array)",
            ]
        ),
        group!(
            Translation::new(
                "Conditions, loops and subroutines",
                "Условия, циклы и подпрограммы",
                "Condiciones, bucles y subrutinas",
                "条件、循环和子程序",
                "शर्तें, लूप और सबरूटीन"
            ),
            entries![
                label!("IF"; "Condition", "Условие", "Condición", "条件", "शर्त") => "IF($value = 1)\r\n    PRINT($value)\r\nEND_IF",
                label!("IF / ELSE"; "Two branches", "Две ветви", "Dos ramas", "两个分支", "दो शाखाएँ") => "IF($value = 1)\r\n    PRINT(\"Да\")\r\nELSE\r\n    PRINT(\"Нет\")\r\nEND_IF",
                label!("IF_KEYDOWN"; "Key state condition", "Условие по клавише", "Condición según una tecla", "按键状态条件", "कुंजी की स्थिति की शर्त") => "IF_KEYDOWN(#ESC)\r\n    HALT\r\nEND_IF",
                label!("SWITCH"; "Select a case", "Выбор варианта", "Seleccionar un caso", "按分支选择", "केस चुनें") => "SWITCH($value)\r\nCASE(1)\r\n    PRINT(1)\r\nDEFAULT\r\n    PRINT(0)\r\nEND_SWITCH",
                label!("FOR"; "Counted loop", "Цикл со счётчиком", "Bucle con contador", "计数循环", "काउंटर वाला लूप") => "FOR($i=0, $i<5)\r\n    PRINT($i)\r\nEND_CYC",
                label!("WHILE"; "Conditional loop", "Цикл с условием", "Bucle condicional", "条件循环", "शर्त वाला लूप") => "WHILE($i < 5)\r\n    INC($i, 1)\r\nEND_CYC",
                label!("BREAK"; "Exit a loop", "Выйти из цикла", "Salir de un bucle", "退出循环", "लूप से बाहर निकलें") => "WHILE(1)\r\n    BREAK\r\nEND_CYC",
                label!("SUB"; "Subroutine", "Подпрограмма", "Subrutina", "子程序", "सबरूटीन") => "SUB(work, $value)\r\n    PRINT($value)\r\nEND_SUB\r\nwork(1)",
                label!("GOSUB"; "Call without arguments", "Вызов без аргументов", "Llamada sin argumentos", "无参数调用", "बिना आर्ग्युमेंट के कॉल") => "SUB(work)\r\n    PRINT(1)\r\nEND_SUB\r\nGOSUB(work)",
                label!("THREAD"; "Thread and control", "Поток и управление", "Hilo y control", "线程及控制", "थ्रेड और नियंत्रण") => "THREAD(work, 0)\r\n    WAIT(1)\r\nEND_THREAD\r\nSETTHREAD(work, 1)\r\nWAIT(2)",
                label!("IF_TIME"; "4.13 syntax is unverified", "Синтаксис 4.13 не подтверждён", "Sintaxis de 4.13 sin verificar", "4.13 语法尚未验证", "4.13 सिंटैक्स की पुष्टि बाकी है"),
            ]
        ),
        group!(
            Translation::new(
                "Strings and files",
                "Строки и файлы",
                "Cadenas y archivos",
                "字符串和文件",
                "स्ट्रिंग और फ़ाइलें"
            ),
            entries![
                label!("SETVAR"; "Write by variable name", "Записать по имени", "Escribir por nombre de variable", "按变量名写入", "वैरिएबल के नाम से लिखें") => "SETVAR(\"value\", 1)",
                label!("GETVAR"; "Read by variable name", "Прочитать по имени", "Leer por nombre de variable", "按变量名读取", "वैरिएबल के नाम से पढ़ें") => "$value = GETVAR(\"value\")",
                label!("CHAR"; "Character from code", "Символ по коду", "Carácter a partir de su código", "从编码获取字符", "कोड से वर्ण पाएँ") => "$text = CHAR(65)",
                label!("STR"; "Convert to a string", "Преобразовать в строку", "Convertir en cadena", "转换为字符串", "स्ट्रिंग में बदलें") => "$text = STR(123)",
                label!("FROMCLIP"; "Read the clipboard", "Прочитать буфер обмена", "Leer el portapapeles", "读取剪贴板", "क्लिपबोर्ड पढ़ें") => "$text = FROMCLIP()",
                label!("TOCLIP"; "Write to the clipboard", "Записать в буфер обмена", "Escribir en el portapapeles", "写入剪贴板", "क्लिपबोर्ड में लिखें") => "TOCLIP(\"Текст\")",
                label!("HTTPGET"; "Send an HTTP GET request", "Выполнить HTTP GET", "Enviar una solicitud HTTP GET", "发送 HTTP GET 请求", "HTTP GET अनुरोध भेजें") => "$response = HTTPGET(\"https://example.com/\")",
                label!("HTTPPOST"; "4.13 syntax is unverified", "Синтаксис 4.13 не подтверждён", "Sintaxis de 4.13 sin verificar", "4.13 语法尚未验证", "4.13 सिंटैक्स की पुष्टि बाकी है"),
                label!("INIREAD"; "Read a setting", "Прочитать настройку", "Leer un ajuste", "读取设置", "सेटिंग पढ़ें") => "$value = INIREAD(\"config.ini\", \"name\", \"section\")",
                label!("INIWRITE"; "Write a setting", "Записать настройку", "Escribir un ajuste", "写入设置", "सेटिंग लिखें") => "INIWRITE(\"config.ini\", \"name\", \"value\", \"section\")",
            ],
            &[
                group!(
                    Translation::new(
                        "String functions",
                        "Функции строк",
                        "Funciones de cadenas",
                        "字符串函数",
                        "स्ट्रिंग फ़ंक्शन"
                    ),
                    entries![
                        label!("STRLEN"; "Length", "Длина", "Longitud", "长度", "लंबाई") => "$length = STRLEN(\"текст\")",
                        label!("STRCUT"; "Substring by length", "Фрагмент по длине", "Subcadena por longitud", "按长度截取", "लंबाई से सबस्ट्रिंग निकालें") => "$text = STRCUT(\"текст\", 1, 3)",
                        label!("STRCUT2"; "Substring by endpoints", "Фрагмент по границам", "Subcadena por límites", "按起止位置截取", "शुरुआत और अंत से सबस्ट्रिंग निकालें") => "$text = STRCUT2(\"текст\", 1, 3)",
                        label!("STRFILTER"; "Filter characters", "Отфильтровать символы", "Filtrar caracteres", "过滤字符", "वर्ण फ़िल्टर करें") => "$text = STRFILTER(\"abc\", \"a\", 0)",
                        label!("STRPOS"; "Find a substring", "Найти подстроку", "Buscar una subcadena", "查找子字符串", "सबस्ट्रिंग ढूँढें") => "$position = STRPOS(\"текст\", \"кс\")",
                        label!("STRCONCAT"; "Join strings", "Объединить строки", "Unir cadenas", "连接字符串", "स्ट्रिंग जोड़ें") => "$text = STRCONCAT(\"а\", \"б\")",
                        label!("STRREPLACE"; "Replace a substring", "Заменить подстроку", "Reemplazar una subcadena", "替换子字符串", "सबस्ट्रिंग बदलें") => "$text = STRREPLACE(\"abc\", \"a\", \"b\")",
                        label!("STRMD5"; "Compute MD5", "Вычислить MD5", "Calcular MD5", "计算 MD5", "MD5 निकालें") => "$hash = STRMD5(\"текст\")",
                        label!("STRSEPARATE"; "Split a string", "Разбить строку", "Dividir una cadena", "拆分字符串", "स्ट्रिंग बाँटें") => "STRSEPARATE(\"1:2:3\", \":\", $array)",
                    ]
                ),
                group!(
                    Translation::new(
                        "Text files",
                        "Текстовые файлы",
                        "Archivos de texto",
                        "文本文件",
                        "टेक्स्ट फ़ाइलें"
                    ),
                    entries![
                        label!("STRREADLN"; "Read a line", "Прочитать строку", "Leer una línea", "读取一行", "पंक्ति पढ़ें") => "$text = STRREADLN(\"input.txt\", 1)",
                        label!("STRWRITELN"; "Write a line", "Записать строку", "Escribir una línea", "写入一行", "पंक्ति लिखें") => "STRWRITELN(\"output.txt\", \"текст\", 0)",
                        label!("TFREAD"; "Read a line by number", "Прочитать строку по номеру", "Leer una línea por su número", "按行号读取", "नंबर से पंक्ति पढ़ें") => "$text = TFREAD(\"input.txt\", 1)",
                        label!("TFWRITE"; "Write a line by number", "Записать строку по номеру", "Escribir una línea por su número", "按行号写入", "नंबर से पंक्ति लिखें") => "TFWRITE(\"output.txt\", \"текст\", 1)",
                        label!("TFREADARR"; "Load an array", "Загрузить массив", "Cargar un arreglo", "加载数组", "ऐरे लोड करें") => "TFREADARR(\"input.txt\", $array)",
                        label!("TFWRITEARR"; "Save an array", "Сохранить массив", "Guardar un arreglo", "保存数组", "ऐरे सहेजें") => "TFWRITEARR(\"output.txt\", $array)",
                        label!("TFCOUNT"; "Count lines", "Посчитать строки", "Contar líneas", "统计行数", "पंक्तियाँ गिनें") => "$count = TFCOUNT(\"input.txt\")",
                        label!("TFDELETE"; "Delete a line", "Удалить строку", "Eliminar una línea", "删除一行", "पंक्ति हटाएँ") => "TFDELETE(\"output.txt\", 1)",
                        label!("TFCLEAR"; "Clear a file", "Очистить файл", "Vaciar un archivo", "清空文件", "फ़ाइल खाली करें") => "TFCLEAR(\"output.txt\", 0)",
                    ]
                ),
            ]
        ),
        group!(
            Translation::new(
                "WinAPI windows",
                "Окна WinAPI",
                "Ventanas de WinAPI",
                "WinAPI 窗口",
                "WinAPI विंडो"
            ),
            entries![
                label!("HGET"; "Find a window at a point", "Окно по координатам", "Buscar la ventana en un punto", "按坐标查找窗口", "निर्देशांक पर विंडो ढूँढें") => "$window = HGET($_XMOUSE, $_YMOUSE)",
                label!("HSET"; "Target a window", "Привязать выполнение к окну", "Vincular a una ventana", "绑定到窗口", "विंडो को लक्ष्य बनाएँ") => "HSET($window, 1)",
                label!("HSET"; "Clear the target window", "Снять привязку", "Quitar el vínculo con la ventana", "取消窗口绑定", "लक्ष्य विंडो हटाएँ") => "HSET(0, 0)",
                label!("HGETTEXT"; "Read a control’s text", "Прочитать текст элемента", "Leer el texto de un control", "读取控件文本", "कंट्रोल का टेक्स्ट पढ़ें") => "$text = HGETTEXT($window)",
                label!("HSETTEXT"; "Set a control’s text", "Задать текст элемента", "Cambiar el texto de un control", "设置控件文本", "कंट्रोल का टेक्स्ट सेट करें") => "HSETTEXT($window, \"Текст\")",
                label!("HGETPID"; "Get a window’s process ID", "Получить PID окна", "Obtener el PID de una ventana", "获取窗口的进程 ID", "विंडो का प्रोसेस ID पाएँ") => "$pid = HGETPID($window)",
                label!("WNDFIND"; "Find a window by title", "Найти окно по заголовку", "Buscar una ventana por su título", "按标题查找窗口", "शीर्षक से विंडो ढूँढें") => "$window = WNDFIND(\"Заголовок\")",
                label!("WNDPOS"; "Move a window", "Переместить окно", "Mover una ventana", "移动窗口", "विंडो खिसकाएँ") => "WNDPOS($window, 100, 100)",
                label!("WNDSIZE"; "Resize a window", "Изменить размер окна", "Cambiar el tamaño de una ventana", "调整窗口大小", "विंडो का आकार बदलें") => "WNDSIZE($window, 800, 600)",
                label!("WNDSTATE"; "Set a window’s state", "Изменить состояние окна", "Cambiar el estado de una ventana", "设置窗口状态", "विंडो की स्थिति सेट करें") => "WNDSTATE($window, 1)",
                label!("WNDGETINFO"; "Get position and size", "Прочитать геометрию", "Obtener la posición y el tamaño", "获取位置和大小", "जगह और आकार पाएँ") => "WNDGETINFO($window, $x, $y, $width, $height)",
                label!("WNDSETINFO"; "Set position and size", "Задать геометрию", "Cambiar la posición y el tamaño", "设置位置和大小", "जगह और आकार सेट करें") => "WNDSETINFO($window, 100, 100, 800, 600)",
                label!("WNDBUMP"; "Activate a window", "Активировать окно", "Activar una ventana", "激活窗口", "विंडो सक्रिय करें") => "WNDBUMP($window)",
                label!("WNDACTIVATE"; "Activate a window", "Активировать окно", "Activar una ventana", "激活窗口", "विंडो सक्रिय करें") => "WNDACTIVATE($window)",
                label!("SENDMESSAGE"; "Send a synchronous message", "Синхронное сообщение", "Enviar un mensaje síncrono", "发送同步消息", "सिंक्रोनस संदेश भेजें") => "SENDMESSAGE($_HWND_SELF, 1024, 1, 2)",
                label!("POSTMESSAGE"; "Post a queued message", "Сообщение через очередь", "Poner un mensaje en cola", "将消息加入队列", "संदेश कतार में डालें") => "POSTMESSAGE($_HWND_SELF, 1024, 1, 2)",
                label!("GETMESSAGE"; "Read a message", "Прочитать сообщение", "Leer un mensaje", "读取消息", "संदेश पढ़ें") => "GETMESSAGE($w, $l, $fresh)",
            ]
        ),
        group!(
            Translation::new("Log", "Журнал", "Registro", "日志", "लॉग"),
            entries![
                label!("PRINT"; "Print a value", "Вывести значение", "Mostrar un valor", "输出数值", "मान प्रिंट करें") => "PRINT($value)",
                label!("LOGWRITE"; "Log a message", "Записать сообщение", "Registrar un mensaje", "记录消息", "संदेश लॉग करें") => "LOGWRITE(\"Сообщение\")",
                label!("LOGCLEAR"; "Clear the log", "Очистить журнал", "Borrar el registro", "清空日志", "लॉग साफ़ करें") => "LOGCLEAR",
                label!("LOGSHOW"; "Show the log", "Показать журнал", "Mostrar el registro", "显示日志", "लॉग दिखाएँ") => "LOGSHOW(1)",
                label!("LOGSHOW"; "Hide the log", "Скрыть журнал", "Ocultar el registro", "隐藏日志", "लॉग छिपाएँ") => "LOGSHOW(0)",
            ]
        ),
        group!(
            Translation::new("Alerts", "Сигналы", "Alertas", "提示", "अलर्ट"),
            entries![
                label!("SOUND"; "Play a WAV file", "Воспроизвести WAV", "Reproducir un archivo WAV", "播放 WAV 文件", "WAV फ़ाइल चलाएँ") => "SOUND(\"sound.wav\")",
                label!("BEEP"; "Play a beep", "Издать сигнал", "Emitir un pitido", "播放蜂鸣声", "बीप बजाएँ") => "BEEP(800, 200)",
                label!("HINTPOPUP"; "Show a notification", "Показать уведомление", "Mostrar una notificación", "显示通知", "सूचना दिखाएँ") => "HINTPOPUP(\"Сообщение\", \"Заголовок\")",
                label!("TRAYSAY"; "4.13 syntax is unverified", "Синтаксис 4.13 не подтверждён", "Sintaxis de 4.13 sin verificar", "4.13 语法尚未验证", "4.13 सिंटैक्स की पुष्टि बाकी है"),
            ]
        ),
        group!(
            Translation::new("Delays", "Задержки", "Esperas", "延时", "विलंब"),
            entries![
                Translation::new("50 ms", "50 мс", "50 ms", "50 毫秒", "50 मि.से.") => "WAITMS(50)", Translation::new("100 ms", "100 мс", "100 ms", "100 毫秒", "100 मि.से.") => "WAITMS(100)", Translation::new("300 ms", "300 мс", "300 ms", "300 毫秒", "300 मि.से.") => "WAITMS(300)",
                Translation::new("500 ms", "500 мс", "500 ms", "500 毫秒", "500 मि.से.") => "WAITMS(500)", Translation::new("1 second", "1 секунда", "1 segundo", "1 秒", "1 सेकंड") => "WAIT(1)", Translation::new("1 minute", "1 минута", "1 minuto", "1 分钟", "1 मिनट") => "WAIT(60)",
                Translation::new("5 minutes", "5 минут", "5 minutos", "5 分钟", "5 मिनट") => "WAIT(300)", Translation::new("10 minutes", "10 минут", "10 minutos", "10 分钟", "10 मिनट") => "WAIT(600)", Translation::new("15 minutes", "15 минут", "15 minutos", "15 分钟", "15 मिनट") => "WAIT(900)",
                Translation::new("30 minutes", "30 минут", "30 minutos", "30 分钟", "30 मिनट") => "WAIT(1800)", Translation::new("1 hour", "1 час", "1 hora", "1 小时", "1 घंटा") => "WAIT(3600)",
            ]
        ),
        group!(
            Translation::new(
                "System variables",
                "Системные переменные",
                "Variables del sistema",
                "系统变量",
                "सिस्टम वैरिएबल"
            ),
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
            Translation::new("Miscellaneous", "Прочее", "Otros", "其他", "अन्य"),
            entries![
                label!("#name"; "Script title", "Название сценария", "Título del script", "脚本标题", "स्क्रिप्ट का शीर्षक") => "#name \"Сценарий\"",
                label!("#include"; "Include a file", "Подключить файл", "Incluir un archivo", "包含文件", "फ़ाइल शामिल करें") => "// #include \"library.cms\"",
                label!("#logfile"; "Save the log", "Сохранить журнал", "Guardar el registro", "保存日志", "लॉग सहेजें") => "#logfile \"journal.txt\"",
                label!("#autorun"; "Run when opened externally", "Запускать при открытии извне", "Ejecutar al abrir el script externamente", "从外部打开时运行", "बाहर से खोलने पर चलाएँ") => "#autorun",
                label!("#define"; "Substitute a value", "Подставить значение", "Sustituir un valor", "替换值", "मान प्रतिस्थापित करें") => "#define delay:100\r\nWAITMS(delay)",
                label!("EXECUTE"; "Open an external file", "Открыть внешний файл", "Abrir un archivo externo", "打开外部文件", "बाहरी फ़ाइल खोलें") => "EXECUTE(\"document.txt\")",
                label!("INPUTBOX"; "Prompt for text", "Запросить строку", "Pedir texto", "提示输入文本", "टेक्स्ट माँगें") => "$text = INPUTBOX(\"Введите текст\", \"\", 10)",
                label!("DIALOGBOX"; "Show a dialog", "Показать диалог", "Mostrar un diálogo", "显示对话框", "संवाद दिखाएँ") => "$answer = DIALOGBOX(\"Продолжить?\", 4, 2)",
                label!("MSGBOX"; "Show a message", "Показать сообщение", "Mostrar un mensaje", "显示消息", "संदेश दिखाएँ") => "MSGBOX(\"Готово\")",
                label!("RADIOBOX"; "Choose an option", "Выбрать вариант", "Elegir una opción", "选择选项", "विकल्प चुनें") => "$answer = RADIOBOX(\"Выберите вариант\", \"Первый\", \"Второй\")",
                label!("GETFILELIST"; "List files", "Получить список файлов", "Listar archivos", "列出文件", "फ़ाइलों की सूची पाएँ") => "GETFILELIST($files)",
                label!("GETDIRLIST"; "List folders", "Получить список каталогов", "Listar carpetas", "列出文件夹", "फ़ोल्डर की सूची पाएँ") => "GETDIRLIST($directories)",
                label!("GOTO"; "Jump to a label", "Перейти к метке", "Saltar a una etiqueta", "跳转到标签", "लेबल पर जाएँ") => "GOTO(next)\r\nPRINT(\"Пропущено\")\r\nnext:",
                label!("HALT"; "Stop the script", "Остановить сценарий", "Detener el script", "停止脚本", "स्क्रिप्ट बंद करें") => "HALT",
                label!("HALT(1)"; "Stop and exit", "Остановить и закрыть", "Detener y salir", "停止并退出", "बंद करें और बाहर निकलें") => "HALT(1)",
                label!("CALL"; "Legacy plugins are unavailable", "Старые плагины пока недоступны", "Los complementos antiguos no están disponibles", "旧版插件不可用", "पुराने प्लगइन उपलब्ध नहीं हैं"),
                label!("READMEM"; "Unavailable", "Пока недоступна", "No disponible", "不可用", "उपलब्ध नहीं"),
                label!("WRITEMEM"; "Unavailable", "Пока недоступна", "No disponible", "不可用", "उपलब्ध नहीं"),
                label!("#ps2_mouse"; "Requires a legacy driver", "Требуется старый драйвер", "Requiere un controlador antiguo", "需要旧版驱动", "पुराना ड्राइवर चाहिए"),
                label!("#ps2_keyboard"; "Requires a legacy driver", "Требуется старый драйвер", "Requiere un controlador antiguo", "需要旧版驱动", "पुराना ड्राइवर चाहिए"),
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
        attach(menu.0, child.title.get(), build(child, index)?)?;
    }
    for command in group.commands {
        let flags = if command.code.is_some() { 0 } else { 3 };
        append(menu.0, flags, usize::from(*index), command.label.get())?;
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
    attach(menu, ROOT.title.get(), build(&ROOT, &mut first)?)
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
            .filter_map(|entry| entry.code.map(|code| (entry.label.get(), code)))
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
