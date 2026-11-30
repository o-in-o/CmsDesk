use crate::localization::Translation;

pub const STRING_TOO_LARGE: Translation = Translation::new(
    "The string exceeds 1 MiB.",
    "Строка превышает 1 МиБ.",
    "La cadena supera 1 MiB.",
    "字符串超过 1 MiB。",
    "स्ट्रिंग का आकार 1 MiB से अधिक है।",
);
pub const RND_RANGE: Translation = Translation::new(
    "The lower bound of RND exceeds the upper bound.",
    "Обратный диапазон RND.",
    "El límite inferior de RND supera al superior.",
    "RND 的下限大于上限。",
    "RND की निचली सीमा ऊपरी सीमा से अधिक है।",
);
pub const CHAR_CODE: Translation = Translation::new(
    "Invalid character code.",
    "Неверный код символа.",
    "Código de carácter no válido.",
    "字符编码无效。",
    "वर्ण कोड अमान्य है।",
);
pub const REPLACEMENT_TOO_LONG: Translation = Translation::new(
    "The replacement result is too long.",
    "Слишком длинный результат замены.",
    "El resultado del reemplazo es demasiado largo.",
    "替换结果过长。",
    "बदलाव के बाद टेक्स्ट बहुत लंबा है।",
);
pub const ARRAY_SIZE: Translation = Translation::new(
    "The array has too many values.",
    "Слишком много значений массива.",
    "El arreglo tiene demasiados valores.",
    "数组中的值过多。",
    "ऐरे में बहुत ज़्यादा मान हैं।",
);
pub const LINE_NUMBER: Translation = Translation::new(
    "Line numbers start at 1.",
    "Номера строк начинаются с 1.",
    "Los números de línea empiezan en 1.",
    "行号从 1 开始。",
    "पंक्ति क्रमांक 1 से शुरू होते हैं।",
);
pub const FILE_SIZE: Translation = Translation::new(
    "The file exceeds 4 MiB.",
    "Файл превышает 4 МиБ.",
    "El archivo supera los 4 MiB.",
    "文件超过 4 MiB。",
    "फ़ाइल का आकार 4 MiB से अधिक है।",
);
pub const INSERTION_BOUNDS: Translation = Translation::new(
    "The insertion point is outside the file.",
    "Позиция вставки вне файла.",
    "El punto de inserción está fuera del archivo.",
    "插入位置超出文件范围。",
    "जोड़ने की जगह फ़ाइल से बाहर है।",
);
pub const LINE_BOUNDS: Translation = Translation::new(
    "The line is outside the file.",
    "Строка вне файла.",
    "La línea está fuera del archivo.",
    "行号超出文件范围。",
    "पंक्ति फ़ाइल से बाहर है।",
);
pub const EXPECTED_NUMBER: Translation = Translation::new(
    "Expected a number.",
    "Ожидалось число.",
    "Se esperaba un número.",
    "需要一个数值。",
    "संख्या अपेक्षित थी।",
);
pub const INTEGER_RANGE: Translation = Translation::new(
    "The number is outside the i32 range.",
    "Число вне диапазона i32.",
    "El número está fuera del rango de i32.",
    "数值超出 i32 范围。",
    "संख्या i32 की सीमा से बाहर है।",
);
pub const NUMBER_RANGE: Translation = Translation::new(
    "The result is outside the numeric range.",
    "Результат вне числового диапазона.",
    "El resultado está fuera del rango numérico.",
    "结果超出数值范围。",
    "नतीजा संख्यात्मक सीमा से बाहर है।",
);
pub const EXPRESSION_DEPTH: Translation = Translation::new(
    "The expression nesting depth exceeds 64.",
    "Вложенность выражения превышает 64.",
    "La profundidad de anidamiento de la expresión supera 64.",
    "表达式嵌套深度超过 64。",
    "एक्सप्रेशन की नेस्टिंग 64 से अधिक है।",
);
pub const EXPECTED_VARIABLE_NAME: Translation = Translation::new(
    "Expected a variable name.",
    "Ожидалось имя переменной.",
    "Se esperaba un nombre de variable.",
    "需要变量名。",
    "वैरिएबल का नाम अपेक्षित था।",
);
pub const NEGATIVE_INDEX: Translation = Translation::new(
    "The array index cannot be negative.",
    "Отрицательный индекс массива.",
    "El índice del arreglo no puede ser negativo.",
    "数组索引不能为负数。",
    "ऐरे का इंडेक्स ऋणात्मक नहीं हो सकता।",
);
pub const UNCLOSED_QUOTE: Translation = Translation::new(
    "Unclosed quotation marks.",
    "Незакрытые кавычки.",
    "Faltan las comillas de cierre.",
    "引号未闭合。",
    "उद्धरण चिह्न बंद नहीं है।",
);
pub const IDENTIFIER_LETTERS: Translation = Translation::new(
    "CMS identifiers use Latin letters.",
    "Идентификаторы .cms используют латинские буквы.",
    "Los identificadores de CMS usan letras latinas.",
    "CMS 标识符使用拉丁字母。",
    "CMS पहचानकर्ता लैटिन अक्षरों का इस्तेमाल करते हैं।",
);
pub const TOO_MANY_TOKENS: Translation = Translation::new(
    "Too many tokens on one line.",
    "Слишком много элементов в строке.",
    "Hay demasiados elementos en una línea.",
    "一行中的语法单元过多。",
    "एक पंक्ति में बहुत ज़्यादा टोकन हैं।",
);
pub const EXPECTED_TOKEN: Translation = Translation::new(
    "Expected “{value}”.",
    "Ожидалось «{value}».",
    "Se esperaba «{value}».",
    "需要“{value}”。",
    "“{value}” अपेक्षित था।",
);
pub const UNEXPECTED_END: Translation = Translation::new(
    "Unexpected end of line.",
    "Неожиданный конец строки.",
    "Fin de línea inesperado.",
    "行意外结束。",
    "पंक्ति अचानक समाप्त हो गई।",
);
pub const UNEXPECTED_TOKEN: Translation = Translation::new(
    "Unexpected token “{value}”.",
    "Лишний элемент «{value}».",
    "Elemento inesperado: «{value}».",
    "意外的语法单元“{value}”。",
    "अनपेक्षित टोकन “{value}” मिला।",
);
pub const EXPECTED_NAME: Translation = Translation::new(
    "Expected a name.",
    "Ожидалось имя.",
    "Se esperaba un nombre.",
    "需要名称。",
    "नाम अपेक्षित था।",
);
pub const INVALID_HEX: Translation = Translation::new(
    "Invalid hexadecimal number.",
    "Неверное шестнадцатеричное число.",
    "Número hexadecimal no válido.",
    "十六进制数无效。",
    "हेक्साडेसिमल संख्या अमान्य है।",
);
pub const INVALID_NUMBER: Translation = Translation::new(
    "Invalid number.",
    "Неверное число.",
    "Número no válido.",
    "数值无效。",
    "संख्या अमान्य है।",
);
pub const UNKNOWN_FUNCTION: Translation = Translation::new(
    "Unknown function {value}.",
    "Неизвестная функция {value}.",
    "Función desconocida: {value}.",
    "未知函数 {value}。",
    "फ़ंक्शन {value} पहचाना नहीं गया।",
);
pub const UNKNOWN_EXPRESSION: Translation = Translation::new(
    "Unknown expression {value}.",
    "Неизвестное выражение {value}.",
    "Expresión desconocida: {value}.",
    "未知表达式 {value}。",
    "एक्सप्रेशन {value} पहचाना नहीं गया।",
);
pub const UNKNOWN_CONSTANT: Translation = Translation::new(
    "Unknown constant {value}.",
    "Неизвестная константа {value}.",
    "Constante desconocida: {value}.",
    "未知常量 {value}。",
    "कॉन्स्टेंट {value} पहचाना नहीं गया।",
);
pub const BLOCK_MISMATCH: Translation = Translation::new(
    "Unclosed or unmatched block.",
    "Незакрытая или лишняя конструкция.",
    "Bloque sin cerrar o sin apertura.",
    "代码块未闭合或不匹配。",
    "कोई ब्लॉक बंद नहीं है या उसका मिलान नहीं है।",
);
pub const INCLUDE_DEPTH: Translation = Translation::new(
    "An include cycle was found or files are nested too deeply.",
    "Цикл или слишком глубокое включение файлов.",
    "Hay un ciclo de inclusión o demasiados niveles de archivos incluidos.",
    "文件包含存在循环或嵌套过深。",
    "फ़ाइलों को शामिल करने में चक्र है या नेस्टिंग बहुत गहरी है।",
);
pub const EXPECTED_DEFINE: Translation = Translation::new(
    "Expected #define original:replacement.",
    "Ожидалось #define исходное:замена.",
    "Se esperaba #define original:reemplazo.",
    "需要 #define 原内容:替换内容。",
    "#define मूल:प्रतिस्थापन अपेक्षित था।",
);
pub const INVALID_SUBSTITUTION: Translation = Translation::new(
    "Invalid substitution.",
    "Недопустимая подстановка.",
    "Sustitución no válida.",
    "替换无效。",
    "प्रतिस्थापन अमान्य है।",
);
pub const SUBSTITUTION_LENGTH: Translation = Translation::new(
    "The substitution is too long.",
    "Слишком длинная подстановка.",
    "La sustitución es demasiado larga.",
    "替换内容过长。",
    "प्रतिस्थापन बहुत लंबा है।",
);
pub const EXPECTED_STRING: Translation = Translation::new(
    "Expected a string.",
    "Ожидалась строка.",
    "Se esperaba una cadena.",
    "需要字符串。",
    "स्ट्रिंग अपेक्षित थी।",
);
pub const UNSUPPORTED_DIRECTIVE: Translation = Translation::new(
    "Unsupported directive {value}.",
    "Неподдерживаемая директива {value}.",
    "Directiva no compatible: {value}.",
    "不支持指令 {value}。",
    "डायरेक्टिव {value} समर्थित नहीं है।",
);
pub const DUPLICATE_LABEL: Translation = Translation::new(
    "Duplicate label {value}.",
    "Повторная метка {value}.",
    "Etiqueta duplicada: {value}.",
    "标签 {value} 重复。",
    "लेबल {value} दोबारा इस्तेमाल हुआ है।",
);
pub const ONE_CONDITION: Translation = Translation::new(
    "Exactly one condition is required.",
    "Нужно одно условие.",
    "Se necesita una sola condición.",
    "需要且只能有一个条件。",
    "ठीक एक शर्त चाहिए।",
);
pub const UNEXPECTED_ELSE: Translation = Translation::new(
    "Unexpected ELSE.",
    "Лишний ELSE.",
    "ELSE inesperado.",
    "意外的 ELSE。",
    "अनपेक्षित ELSE मिला।",
);
pub const UNEXPECTED_END_IF: Translation = Translation::new(
    "Unexpected END_IF.",
    "Лишний END_IF.",
    "END_IF inesperado.",
    "意外的 END_IF。",
    "अनपेक्षित END_IF मिला।",
);
pub const UNEXPECTED_END_CYC: Translation = Translation::new(
    "Unexpected END_CYC.",
    "Лишний END_CYC.",
    "END_CYC inesperado.",
    "意外的 END_CYC。",
    "अनपेक्षित END_CYC मिला।",
);
pub const BREAK_OUTSIDE_LOOP: Translation = Translation::new(
    "BREAK outside a loop.",
    "BREAK вне цикла.",
    "BREAK fuera de un bucle.",
    "BREAK 位于循环之外。",
    "BREAK लूप के बाहर है।",
);
pub const SWITCH_EXPRESSION: Translation = Translation::new(
    "SWITCH requires one expression.",
    "SWITCH требует одно выражение.",
    "SWITCH necesita una sola expresión.",
    "SWITCH 需要一个表达式。",
    "SWITCH को एक एक्सप्रेशन चाहिए।",
);
pub const CASE_OUTSIDE_SWITCH: Translation = Translation::new(
    "CASE or DEFAULT outside SWITCH.",
    "CASE или DEFAULT вне SWITCH.",
    "CASE o DEFAULT fuera de SWITCH.",
    "CASE 或 DEFAULT 位于 SWITCH 之外。",
    "CASE या DEFAULT, SWITCH के बाहर है।",
);
pub const EXPECTED_CASE: Translation = Translation::new(
    "Expected CASE or DEFAULT after SWITCH.",
    "После SWITCH ожидается CASE или DEFAULT.",
    "Se esperaba CASE o DEFAULT después de SWITCH.",
    "SWITCH 后需要 CASE 或 DEFAULT。",
    "SWITCH के बाद CASE या DEFAULT अपेक्षित था।",
);
pub const CASE_VALUE: Translation = Translation::new(
    "CASE requires one value.",
    "CASE требует одно значение.",
    "CASE necesita un solo valor.",
    "CASE 需要一个值。",
    "CASE को एक मान चाहिए।",
);
pub const UNEXPECTED_END_SWITCH: Translation = Translation::new(
    "Unexpected END_SWITCH.",
    "Лишний END_SWITCH.",
    "END_SWITCH inesperado.",
    "意外的 END_SWITCH。",
    "अनपेक्षित END_SWITCH मिला।",
);
pub const DECLARATION_SCOPE: Translation = Translation::new(
    "Declare THREAD at the top level. Declare SUB at the top level or directly inside THREAD.",
    "Объявите THREAD на верхнем уровне, а SUB — на верхнем уровне или прямо внутри THREAD.",
    "Declara THREAD en el nivel superior. Declara SUB en ese mismo nivel o directamente dentro de THREAD.",
    "请在顶层声明 THREAD，SUB 可在顶层或直接在 THREAD 内声明。",
    "THREAD को सबसे ऊपरी स्तर पर घोषित करें। SUB को सबसे ऊपरी स्तर पर या सीधे THREAD के अंदर घोषित करें।",
);
pub const DUPLICATE_PARAMETER: Translation = Translation::new(
    "Duplicate parameter.",
    "Повторный параметр.",
    "Parámetro duplicado.",
    "参数重复。",
    "पैरामीटर दोबारा इस्तेमाल हुआ है।",
);
pub const DUPLICATE_SUBROUTINE: Translation = Translation::new(
    "Duplicate subroutine name.",
    "Повторное имя подпрограммы.",
    "Nombre de subrutina duplicado.",
    "子程序名称重复。",
    "सबरूटीन का नाम दोबारा इस्तेमाल हुआ है।",
);
pub const EXPECTED_ZERO_OR_ONE: Translation = Translation::new(
    "Expected 0 or 1.",
    "Ожидалось 0 или 1.",
    "Se esperaba 0 o 1.",
    "需要 0 或 1。",
    "0 या 1 अपेक्षित था।",
);
pub const THREAD_LIMIT: Translation = Translation::new(
    "Too many threads or a duplicate thread name.",
    "Слишком много потоков или повторное имя.",
    "Hay demasiados hilos o un nombre de hilo duplicado.",
    "线程过多或线程名称重复。",
    "या तो बहुत ज़्यादा थ्रेड हैं या थ्रेड का नाम दोबारा इस्तेमाल हुआ है।",
);
pub const UNEXPECTED_END_SUB: Translation = Translation::new(
    "Unexpected END_SUB.",
    "Лишний END_SUB.",
    "END_SUB inesperado.",
    "意外的 END_SUB。",
    "अनपेक्षित END_SUB मिला।",
);
pub const UNEXPECTED_END_THREAD: Translation = Translation::new(
    "Unexpected END_THREAD.",
    "Лишний END_THREAD.",
    "END_THREAD inesperado.",
    "意外的 END_THREAD。",
    "अनपेक्षित END_THREAD मिला。",
);
pub const UNCLOSED_BLOCK: Translation = Translation::new(
    "Unclosed block.",
    "незакрытый блок.",
    "Bloque sin cerrar.",
    "代码块未闭合。",
    "ब्लॉक बंद नहीं है।",
);
pub const UNAVAILABLE_LABEL: Translation = Translation::new(
    "Label {value} is unavailable.",
    "недоступная метка {value}.",
    "La etiqueta {value} no está disponible.",
    "标签 {value} 不可用。",
    "लेबल {value} उपलब्ध नहीं है।",
);
pub const INVALID_COMMAND: Translation = Translation::new(
    "Unknown command or invalid arguments: {value}.",
    "неизвестная команда или неверные параметры {value}.",
    "Comando desconocido o argumentos no válidos: {value}.",
    "未知命令或参数无效：{value}。",
    "कमांड पहचानी नहीं गई या आर्ग्युमेंट अमान्य हैं: {value}।",
);
pub const UNKNOWN_THREAD: Translation = Translation::new(
    "Unknown thread {value}.",
    "неизвестный поток {value}.",
    "Hilo desconocido: {value}.",
    "未知线程 {value}。",
    "थ्रेड {value} पहचाना नहीं गया।",
);
