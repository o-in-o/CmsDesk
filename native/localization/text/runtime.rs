use crate::localization::Translation;

pub const SAVE_FILE: Translation = Translation::new(
    "Saving file",
    "Сохранение файла",
    "Al guardar el archivo",
    "保存文件",
    "फ़ाइल सहेजते समय",
);
pub const EXPECTED_FILE_PATTERN: Translation = Translation::new(
    "Expected a file pattern.",
    "Ожидалась маска файлов.",
    "Se esperaba un patrón de archivos.",
    "需要文件匹配模式。",
    "फ़ाइल पैटर्न अपेक्षित था।",
);
pub const TOO_MANY_FILES: Translation = Translation::new(
    "Too many files.",
    "Слишком много файлов.",
    "Hay demasiados archivos.",
    "文件过多。",
    "बहुत ज़्यादा फ़ाइलें हैं।",
);
pub const RECORD_MOUSE: Translation = Translation::new(
    "Recording mouse input",
    "Запись мыши",
    "Al grabar el ratón",
    "录制鼠标输入",
    "माउस इनपुट रिकॉर्ड करते समय",
);
pub const RECORD_WINDOW_MISSING: Translation = Translation::new(
    "Window not found",
    "Окно не найдено",
    "No se encontró la ventana",
    "未找到窗口",
    "विंडो नहीं मिली",
);
pub const RECORD_KEYBOARD: Translation = Translation::new(
    "Recording keyboard input",
    "Запись клавиатуры",
    "Al grabar el teclado",
    "录制键盘输入",
    "कीबोर्ड इनपुट रिकॉर्ड करते समय",
);
pub const EXPECTED_VALUE: Translation = Translation::new(
    "Expected a value.",
    "Ожидалось значение.",
    "Se esperaba un valor.",
    "需要一个值。",
    "मान अपेक्षित था।",
);
pub const EXPECTED_VARIABLE: Translation = Translation::new(
    "Expected a variable.",
    "Ожидалась переменная.",
    "Se esperaba una variable.",
    "需要一个变量。",
    "वैरिएबल अपेक्षित था।",
);
pub const TOO_MANY_VARIABLES: Translation = Translation::new(
    "Too many variables.",
    "Слишком много переменных.",
    "Hay demasiadas variables.",
    "变量过多。",
    "बहुत ज़्यादा वैरिएबल हैं।",
);
pub const ARRAY_INDEX_RANGE: Translation = Translation::new(
    "The array index is out of range.",
    "Индекс массива вне диапазона.",
    "El índice del arreglo está fuera del rango permitido.",
    "数组索引超出范围。",
    "ऐरे का इंडेक्स सीमा से बाहर है।",
);
pub const DELAY_RANGE: Translation = Translation::new(
    "The delay is out of range.",
    "Задержка вне диапазона.",
    "La espera está fuera del intervalo permitido.",
    "延时超出范围。",
    "विलंब तय सीमा से बाहर है।",
);
pub const CALL_DEPTH: Translation = Translation::new(
    "Subroutine call depth exceeds 128.",
    "Глубина вызовов подпрограмм превышает 128.",
    "La profundidad de llamadas a subrutinas supera 128.",
    "子程序调用深度超过 128。",
    "सबरूटीन कॉल की गहराई 128 से अधिक है।",
);
pub const RETURN_WITHOUT_CALL: Translation = Translation::new(
    "END_SUB without a subroutine call.",
    "END_SUB без вызова.",
    "END_SUB sin una llamada a la subrutina.",
    "END_SUB 没有对应的子程序调用。",
    "सबरूटीन कॉल के बिना END_SUB मिला।",
);
pub const THREAD_STATE: Translation = Translation::new(
    "The thread state must be 0, 1 or 2.",
    "Состояние потока должно быть 0, 1 или 2.",
    "El estado del hilo debe ser 0, 1 o 2.",
    "线程状态必须为 0、1 或 2。",
    "थ्रेड की स्थिति 0, 1 या 2 होनी चाहिए।",
);
pub const SCRIPT_BOUNDS: Translation = Translation::new(
    "Execution went beyond the script bounds.",
    "Выход за границы сценария.",
    "La ejecución salió de los límites del script.",
    "执行超出脚本边界。",
    "स्क्रिप्ट का निष्पादन उसकी सीमा से बाहर चला गया।",
);
pub const INSTRUCTION_LIMIT: Translation = Translation::new(
    "The instruction limit was reached.",
    "Достигнут предел инструкций.",
    "Se alcanzó el límite de instrucciones.",
    "已达到指令上限。",
    "निर्देशों की सीमा पूरी हो गई।",
);
pub const INVALID_WINDOW: Translation = Translation::new(
    "The window is closed or the HWND is invalid.",
    "Окно закрыто или указан неверный HWND.",
    "La ventana está cerrada o el HWND no es válido.",
    "窗口已关闭，或 HWND 无效。",
    "विंडो बंद है या HWND अमान्य है।",
);
pub const RESELECT_WINDOW: Translation = Translation::new(
    "The selected window has closed. Select a window again.",
    "Выбранное окно закрыто. Выберите его снова.",
    "La ventana seleccionada se ha cerrado. Vuelve a seleccionar una ventana.",
    "所选窗口已关闭。请重新选择窗口。",
    "चुनी गई विंडो बंद हो गई है। फिर से कोई विंडो चुनें।",
);
pub const BOUND_WINDOW_CLOSED: Translation = Translation::new(
    "The target window has closed.",
    "Привязанное окно закрыто.",
    "La ventana de destino se ha cerrado.",
    "绑定的窗口已关闭。",
    "लक्ष्य विंडो बंद हो गई है।",
);
pub const MESSAGE_XRANGE: Translation = Translation::new(
    "X is outside the window message range.",
    "X вне диапазона оконного сообщения.",
    "X está fuera del rango del mensaje de ventana.",
    "X 超出窗口消息的取值范围。",
    "X विंडो संदेश की सीमा से बाहर है।",
);
pub const MESSAGE_YRANGE: Translation = Translation::new(
    "Y is outside the window message range.",
    "Y вне диапазона оконного сообщения.",
    "Y está fuera del rango del mensaje de ventana.",
    "Y 超出窗口消息的取值范围。",
    "Y विंडो संदेश की सीमा से बाहर है।",
);
pub const KEY_RANGE: Translation = Translation::new(
    "The key code is out of range.",
    "Код клавиши вне диапазона.",
    "El código de tecla está fuera del rango permitido.",
    "键码超出范围。",
    "कुंजी कोड सीमा से बाहर है।",
);
pub const UNKNOWN_SYSTEM_VARIABLE: Translation = Translation::new(
    "Unknown system variable {value}.",
    "Неизвестная системная переменная {value}.",
    "Variable del sistema desconocida: {value}.",
    "未知系统变量 {value}。",
    "सिस्टम वैरिएबल {value} पहचाना नहीं गया।",
);
pub const NEGATIVE_DELAY: Translation = Translation::new(
    "The delay cannot be negative.",
    "Отрицательная задержка.",
    "La espera no puede ser negativa.",
    "延时不能为负数。",
    "विलंब ऋणात्मक नहीं हो सकता।",
);
pub const BOUND_MOVER: Translation = Translation::new(
    "MOVER is unavailable when a target window is set.",
    "MOVER в режиме привязки недоступен.",
    "MOVER no está disponible cuando hay una ventana de destino.",
    "绑定目标窗口时无法使用 MOVER。",
    "लक्ष्य विंडो सेट होने पर MOVER उपलब्ध नहीं है।",
);
pub const WHEEL_RANGE: Translation = Translation::new(
    "The scroll step is too large.",
    "Слишком большой шаг колеса.",
    "El paso de desplazamiento es demasiado grande.",
    "滚动步长过大。",
    "स्क्रॉल का एक चरण बहुत बड़ा है।",
);
pub const FOREGROUND_DENIED: Translation = Translation::new(
    "Windows did not allow the window to move to the foreground.",
    "Windows не разрешила вывести окно на передний план.",
    "Windows impidió que la ventana pasara a primer plano.",
    "Windows 不允许将窗口移到前台。",
    "Windows ने विंडो को सामने लाने की अनुमति नहीं दी।",
);
pub const WINDOW_STATE: Translation = Translation::new(
    "The window state must be 0 or 1.",
    "Состояние окна должно быть 0 или 1.",
    "El estado de la ventana debe ser 0 o 1.",
    "窗口状态必须为 0 或 1。",
    "विंडो की स्थिति 0 या 1 होनी चाहिए।",
);
pub const BEEP_PARAMETERS: Translation = Translation::new(
    "Invalid BEEP parameters.",
    "Недопустимые параметры BEEP.",
    "Parámetros de BEEP no válidos.",
    "BEEP 参数无效。",
    "BEEP के पैरामीटर अमान्य हैं।",
);
pub const GETSCREEN_FIRST: Translation = Translation::new(
    "Run GETSCREEN first.",
    "Сначала выполните GETSCREEN.",
    "Ejecuta GETSCREEN primero.",
    "请先运行 GETSCREEN。",
    "पहले GETSCREEN चलाएँ।",
);
pub const NO_RETURN: Translation = Translation::new(
    "{value} does not return a value.",
    "{value} не возвращает значение.",
    "{value} no devuelve un valor.",
    "{value} 不返回值。",
    "{value} कोई मान नहीं लौटाता।",
);
pub const ARGUMENT_COUNT: Translation = Translation::new(
    "Incorrect number of arguments for {value}.",
    "Неверное число параметров {value}.",
    "Número incorrecto de argumentos para {value}.",
    "{value} 的参数数量不正确。",
    "{value} के आर्ग्युमेंट की संख्या गलत है।",
);
