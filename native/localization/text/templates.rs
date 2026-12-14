use crate::localization::Translation;

pub const LAYOUT_TOO_LARGE: Translation = Translation::new(
    "The flowchart layout file exceeds 4 MiB.",
    "Файл с раскладкой превышает 4 МиБ.",
    "El archivo de diseño del diagrama supera los 4 MiB.",
    "流程图布局文件超过 4 MiB。",
    "फ़्लोचार्ट लेआउट फ़ाइल 4 MiB से बड़ी है।",
);
pub const SCRIPT_OPENED: Translation = Translation::new(
    "Script opened.",
    "Сценарий открыт.",
    "Script abierto.",
    "脚本已打开。",
    "स्क्रिप्ट खोली गई।",
);
pub const SYNTAX_CHECKED: Translation = Translation::new(
    "Syntax check passed. Instructions: {value}.",
    "Проверка синтаксиса прошла успешно. Инструкций: {value}.",
    "Sintaxis verificada. Instrucciones: {value}.",
    "语法检查通过。指令数：{value}。",
    "सिंटैक्स जाँच सफल रही। निर्देश: {value}।",
);
pub const RUN_COMPLETED: Translation = Translation::new(
    "Run completed.",
    "Выполнение завершено.",
    "Ejecución finalizada.",
    "运行完毕。",
    "रन पूरा हुआ।",
);
pub const TEMPLATE_WAIT: Translation = Translation::new(
    "Wait one second",
    "Пауза на секунду",
    "Esperar un segundo",
    "等待一秒",
    "एक सेकंड रुकें",
);
pub const TEMPLATE_CLICK: Translation = Translation::new(
    "Click at the current pointer position",
    "Щелчок в текущей позиции курсора",
    "Hacer clic donde está el puntero",
    "在指针当前位置单击",
    "पॉइंटर की मौजूदा जगह पर क्लिक करें",
);
pub const TEMPLATE_ENTER: Translation = Translation::new(
    "Press Enter",
    "Нажатие клавиши Enter",
    "Pulsar Enter",
    "按 Enter 键",
    "Enter दबाएँ",
);
pub const TEMPLATE_TYPING: Translation = Translation::new(
    "Type a string",
    "Ввод строки",
    "Escribir una cadena",
    "输入字符串",
    "स्ट्रिंग टाइप करें",
);
pub const TEMPLATE_IF: Translation = Translation::new(
    "IF condition with two branches",
    "Условие IF с двумя ветками",
    "Condición IF con dos ramas",
    "带两个分支的 IF 条件",
    "दो शाखाओं वाली IF शर्त",
);
pub const TEMPLATE_REPEAT: Translation = Translation::new(
    "Repeat five times",
    "Повторить пять раз",
    "Repetir cinco veces",
    "重复五次",
    "पाँच बार दोहराएँ",
);
pub const TEMPLATE_SUB: Translation = Translation::new(
    "Define and call a subroutine",
    "Объявить и вызвать подпрограмму",
    "Definir y llamar a una subrutina",
    "定义并调用子程序",
    "सबरूटीन बनाएँ और कॉल करें",
);
pub const TEMPLATE_COLOR: Translation = Translation::new(
    "Log the color under the pointer",
    "Записать цвет под курсором в журнал",
    "Registrar el color bajo el puntero",
    "记录指针下方的颜色",
    "पॉइंटर के नीचे का रंग लॉग करें",
);
pub const TEMPLATE_WINDOW: Translation = Translation::new(
    "Find a window by its title",
    "Найти окно по заголовку",
    "Buscar una ventana por su título",
    "按标题查找窗口",
    "शीर्षक से विंडो ढूँढें",
);
pub const TEMPLATE_LOG: Translation = Translation::new(
    "Log a value",
    "Записать значение в журнал",
    "Registrar un valor",
    "记录数值",
    "मान लॉग करें",
);
