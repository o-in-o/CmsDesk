use crate::localization::Translation;

pub const UNTITLED: Translation = Translation::new(
    "Untitled script",
    "Новый сценарий",
    "Script sin título",
    "未命名脚本",
    "बिना शीर्षक की स्क्रिप्ट",
);
pub const NO_RECENT: Translation = Translation::new(
    "No recent scripts",
    "Нет недавних сценариев",
    "No hay scripts recientes",
    "没有最近使用的脚本",
    "हाल की कोई स्क्रिप्ट नहीं है",
);
pub const SCRIPT_SAVED: Translation = Translation::new(
    "Script saved.",
    "Сценарий сохранён.",
    "Script guardado.",
    "脚本已保存。",
    "स्क्रिप्ट सहेजी गई।",
);
pub const SAVE_CHANGES: Translation = Translation::new(
    "Save changes to the script?",
    "Сохранить изменения сценария?",
    "¿Guardar los cambios en el script?",
    "保存对脚本的更改？",
    "स्क्रिप्ट में किए बदलाव सहेजें?",
);
pub const RESUME: Translation =
    Translation::new("Resume", "Продолжить", "Reanudar", "继续", "फिर चलाएँ");
pub const FINISH: Translation =
    Translation::new("Finish", "Завершить", "Finalizar", "结束", "समाप्त करें");
pub const SCRIPT_TOO_LARGE: Translation = Translation::new(
    "The script exceeds 4 MiB.",
    "Сценарий превышает 4 МиБ.",
    "El script supera los 4 MiB.",
    "脚本超过 4 MiB。",
    "स्क्रिप्ट का आकार 4 MiB से अधिक है।",
);
pub const RUN_VALUE_RANGE: Translation = Translation::new(
    "Enter a whole number in the range {value}.",
    "Введите целое число в диапазоне {value}.",
    "Escribe un número entero en el intervalo {value}.",
    "请输入 {value} 范围内的整数。",
    "{value} की सीमा में कोई पूर्णांक डालें।",
);
pub const CHECKING: Translation = Translation::new(
    "Checking…",
    "Проверка…",
    "Verificando…",
    "正在检查…",
    "जाँच हो रही है…",
);
pub const STARTING: Translation = Translation::new(
    "Starting…",
    "Запуск…",
    "Iniciando…",
    "正在启动…",
    "शुरू हो रहा है…",
);
pub const RECORDING_FINISHED: Translation = Translation::new(
    "Recording finished.",
    "Запись завершена.",
    "Grabación finalizada.",
    "录制已结束。",
    "रिकॉर्डिंग पूरी हुई।",
);
pub const RECORDING_LIMIT: Translation = Translation::new(
    "Recording reached its limit. The actions were added to the script.",
    "Запись достигла предела. Действия добавлены в сценарий.",
    "Se alcanzó el límite de grabación. Las acciones se añadieron al script.",
    "录制已达上限。已将操作添加到脚本。",
    "रिकॉर्डिंग की सीमा पूरी हुई। कार्रवाइयाँ स्क्रिप्ट में जोड़ दी गई हैं।",
);
pub const WORKER_TERMINATED: Translation = Translation::new(
    "The script runner was forced to stop.",
    "Исполнитель остановлен принудительно.",
    "Se forzó la detención del ejecutor de scripts.",
    "脚本执行器已被强制停止。",
    "स्क्रिप्ट रनर को जबरन बंद किया गया।",
);
pub const LOG_OVERFLOW: Translation = Translation::new(
    "Log messages skipped: {value}.",
    "Сообщений сверх лимита журнала: {value}.",
    "Mensajes omitidos del registro: {value}.",
    "跳过了 {value} 条日志消息。",
    "छोड़े गए लॉग संदेश: {value}।",
);
pub const WORKER_EXIT: Translation = Translation::new(
    "The script runner exited with code {value}.",
    "Исполнитель завершился с кодом {value}.",
    "El ejecutor de scripts terminó con el código {value}.",
    "脚本执行器已退出，代码为 {value}。",
    "स्क्रिप्ट रनर कोड {value} के साथ बंद हुआ।",
);
pub const STOPPING: Translation = Translation::new(
    "Stopping…",
    "Остановка…",
    "Deteniendo…",
    "正在停止…",
    "बंद हो रहा है…",
);
pub const RUNNING: Translation = Translation::new(
    "Running",
    "Выполняется",
    "En ejecución",
    "正在运行",
    "चल रहा है",
);
pub const RECORDING: Translation = Translation::new(
    "Recording. Press Ctrl+Alt+F8 to finish.",
    "Идёт запись. Ctrl+Alt+F8 — завершить.",
    "Grabando. Pulsa Ctrl+Alt+F8 para terminar.",
    "正在录制。按 Ctrl+Alt+F8 结束。",
    "रिकॉर्डिंग चल रही है। समाप्त करने के लिए Ctrl+Alt+F8 दबाएँ।",
);
pub const WINDOW_TARGET: Translation = Translation::new(
    "Target window",
    "Привязка к окну",
    "Ventana de destino",
    "目标窗口",
    "लक्ष्य विंडो",
);
pub const WINDOW_TARGET_PROMPT: Translation = Translation::new(
    "Where should mouse and keyboard input go?",
    "Куда отправлять мышь и клавиатуру?",
    "¿Dónde quieres enviar las acciones del ratón y del teclado?",
    "将鼠标和键盘输入发送到哪里？",
    "माउस और कीबोर्ड का इनपुट कहाँ भेजें?",
);
pub const INPUT_TARGET: Translation = Translation::new(
    "Input target: {value}",
    "Ввод: {value}",
    "Destino de entrada: {value}",
    "输入目标：{value}",
    "इनपुट का लक्ष्य: {value}",
);
pub const INPUT_TARGET_DESKTOP: Translation = Translation::new(
    "Input target: Desktop",
    "Ввод: Рабочий стол",
    "Destino de entrada: Escritorio",
    "输入目标：桌面",
    "इनपुट का लक्ष्य: डेस्कटॉप",
);
pub const SELECT_WINDOW: Translation = Translation::new(
    "Select an open window in the window manager.",
    "Выберите открытое окно в менеджере окон.",
    "Selecciona una ventana abierta en el administrador de ventanas.",
    "请在窗口管理器中选择一个已打开的窗口。",
    "विंडो प्रबंधक में कोई खुली विंडो चुनें।",
);
pub const GEOMETRY: Translation = Translation::new(
    "Position and size",
    "Положение и размер",
    "Posición y tamaño",
    "位置和大小",
    "जगह और आकार",
);
pub const GEOMETRY_PROMPT: Translation = Translation::new(
    "Enter X, Y, width and height, separated by commas.",
    "X, Y, ширина и высота через запятую",
    "Escribe X, Y, ancho y alto, separados por comas.",
    "请输入 X、Y、宽度和高度，用英文逗号分隔。",
    "X, Y, चौड़ाई और ऊँचाई कॉमा से अलग करके डालें।",
);
pub const GEOMETRY_INVALID: Translation = Translation::new(
    "Enter four integers separated by commas.",
    "Введите четыре целых числа через запятую.",
    "Escribe cuatro números enteros separados por comas.",
    "请输入四个整数，用英文逗号分隔。",
    "चार पूर्ण संख्याएँ कॉमा से अलग करके डालें।",
);
pub const GEOMETRY_POSITIVE: Translation = Translation::new(
    "Width and height must be greater than zero.",
    "Ширина и высота должны быть положительными.",
    "El ancho y el alto deben ser mayores que cero.",
    "宽度和高度必须大于零。",
    "चौड़ाई और ऊँचाई शून्य से अधिक होनी चाहिए।",
);
pub const WINDOW_CLOSED: Translation = Translation::new(
    "The selected window has closed.",
    "Выбранное окно закрыто.",
    "La ventana seleccionada se ha cerrado.",
    "所选窗口已关闭。",
    "चुनी गई विंडो बंद हो गई है।",
);
pub const GEOMETRY_APPLIED: Translation = Translation::new(
    "Position and size updated.",
    "Положение и размер применены.",
    "Posición y tamaño actualizados.",
    "位置和大小已更新。",
    "जगह और आकार अपडेट हो गए।",
);
pub const TEMPLATES: Translation = Translation::new(
    "CMS templates",
    "Шаблоны CMS",
    "Plantillas de CMS",
    "CMS 模板",
    "CMS टेम्पलेट",
);
pub const TEMPLATES_PROMPT: Translation = Translation::new(
    "Choose a script template to insert.",
    "Выберите сценарий для вставки",
    "Elige una plantilla de script para insertar.",
    "选择要插入的脚本模板。",
    "जोड़ने के लिए स्क्रिप्ट टेम्पलेट चुनें।",
);
pub const WINDOW_COORDINATES: Translation = Translation::new(
    "Window coordinates",
    "Координаты окна",
    "Coordenadas de la ventana",
    "窗口坐标",
    "विंडो के निर्देशांक",
);
pub const HOTKEY_UNAVAILABLE: Translation = Translation::new(
    "Unavailable global shortcuts: {value}",
    "Недоступные глобальные сочетания: {value}",
    "Atajos globales no disponibles: {value}",
    "全局快捷键不可用：{value}",
    "ये ग्लोबल शॉर्टकट उपलब्ध नहीं हैं: {value}",
);
pub const RECOVER_DRAFT: Translation = Translation::new(
    "Restore unsaved changes for {value}? Choose No to discard the draft or Cancel to keep it for later.",
    "Восстановить несохранённые изменения в «{value}»? «Нет» удалит черновик. «Отмена» сохранит его на потом.",
    "¿Restaurar los cambios sin guardar de «{value}»? Elige No para descartar el borrador o Cancelar para conservarlo.",
    "要恢复“{value}”中未保存的更改吗？选择“否”可丢弃草稿，选择“取消”可保留草稿。",
    "क्या «{value}» के बिना सहेजे बदलाव वापस लाएँ? ड्राफ़्ट हटाने के लिए “नहीं” या बाद के लिए रखने के लिए “रद्द करें” चुनें।",
);
pub const DRAFT_ERROR: Translation = Translation::new(
    "Draft recovery unavailable: {value}",
    "Восстановление черновика недоступно: {value}",
    "Recuperación del borrador no disponible: {value}",
    "无法恢复草稿：{value}",
    "ड्राफ़्ट वापस लाना उपलब्ध नहीं है: {value}",
);
pub const PICK_ERROR: Translation = Translation::new(
    "Could not start coordinate selection.",
    "Не удалось включить выбор координат.",
    "No se pudo iniciar la selección de coordenadas.",
    "无法开始拾取坐标。",
    "निर्देशांक चुनना शुरू नहीं हो सका।",
);
pub const PICK_PROMPT: Translation = Translation::new(
    "Left-click the desired point. Press Esc to cancel.",
    "Щёлкните левой кнопкой в нужной точке. Esc — отмена.",
    "Haz clic con el botón izquierdo en el punto deseado. Pulsa Esc para cancelar.",
    "在所需位置单击左键。按 Esc 取消。",
    "मनचाही जगह पर बायाँ क्लिक करें। रद्द करने के लिए Esc दबाएँ।",
);
pub const PICK_CANCELLED: Translation = Translation::new(
    "Selection cancelled.",
    "Выбор отменён.",
    "Selección cancelada.",
    "已取消拾取。",
    "चयन रद्द किया गया।",
);
pub const SCREEN: Translation = Translation::new("Screen", "Экран", "Pantalla", "屏幕", "स्क्रीन");
pub const WINDOW: Translation = Translation::new("Window", "Окно", "Ventana", "窗口", "विंडो");
pub const PICK_DONE: Translation = Translation::new(
    "Coordinates selected. Select OK to apply them.",
    "Координаты выбраны. Нажмите ОК, чтобы применить.",
    "Coordenadas seleccionadas. Pulsa Aceptar para aplicarlas.",
    "已拾取坐标。选择“确定”以应用。",
    "निर्देशांक चुन लिए गए। लागू करने के लिए “ठीक है” दबाएँ।",
);
pub const TARGET_UNAVAILABLE: Translation = Translation::new(
    "The target window is unavailable.",
    "Окно назначения недоступно.",
    "La ventana de destino no está disponible.",
    "目标窗口不可用。",
    "लक्ष्य विंडो उपलब्ध नहीं है।",
);
pub const PICK_POSITION: Translation = Translation::new(
    "Pick position",
    "Забрать позицию",
    "Elegir posición",
    "拾取位置",
    "जगह चुनें",
);
pub const OK: Translation = Translation::new("OK", "ОК", "Aceptar", "确定", "ठीक है");
pub const CANCEL: Translation = Translation::new("Cancel", "Отмена", "Cancelar", "取消", "रद्द करें");
pub const STOPPED: Translation = Translation::new(
    "Stopped.",
    "Остановлено.",
    "Detenido.",
    "已停止。",
    "बंद किया गया।",
);
pub const INPUT: Translation = Translation::new("Input", "Ввод", "Entrada", "输入", "इनपुट");
pub const CHOICE: Translation = Translation::new(
    "Choose an option",
    "Выбор",
    "Elegir una opción",
    "选择选项",
    "कोई विकल्प चुनें",
);
