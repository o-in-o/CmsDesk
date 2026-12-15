use crate::localization::Translation;

pub const CHOOSE_SCRIPT_FILE: Translation = Translation::new(
    "Specify a script file.",
    "Укажите файл сценария.",
    "Indica un archivo de script.",
    "请指定脚本文件。",
    "स्क्रिप्ट फ़ाइल बताएँ।",
);
pub const MINIMIZE_TO_TRAY: Translation = Translation::new(
    "Minimize to the system tray",
    "Сворачивать в трей",
    "Minimizar a la bandeja del sistema",
    "最小化到系统托盘",
    "सिस्टम ट्रे में छोटा करें",
);
pub const START_WITH_WINDOWS: Translation = Translation::new(
    "Start CmsDesk at Windows sign-in",
    "Запускать CmsDesk при входе в Windows",
    "Iniciar CmsDesk al iniciar sesión en Windows",
    "登录 Windows 时启动 CmsDesk",
    "Windows में साइन इन करने पर CmsDesk शुरू करें",
);
pub const RUN_LAST_AT_STARTUP: Translation = Translation::new(
    "Run the last script at Windows sign-in",
    "Запускать последний сценарий при входе в Windows",
    "Ejecutar el último script al iniciar sesión en Windows",
    "登录 Windows 时运行上次执行的脚本",
    "Windows में साइन इन करने पर पिछली स्क्रिप्ट चलाएँ",
);
pub const STARTUP_SETTING_ERROR: Translation = Translation::new(
    "Could not access the Windows startup setting. {value}",
    "Не удалось получить доступ к настройке автозапуска Windows. {value}",
    "No se pudo acceder a la configuración de inicio de Windows. {value}",
    "无法访问 Windows 启动设置。{value}",
    "Windows की स्टार्टअप सेटिंग तक पहुँच नहीं मिली। {value}",
);
pub const STARTUP_PATH_TOO_LONG: Translation = Translation::new(
    "The path to CmsDesk is too long for Windows startup.",
    "Путь к CmsDesk слишком длинный для автозапуска Windows.",
    "La ruta de CmsDesk es demasiado larga para el inicio de Windows.",
    "CmsDesk 的路径过长，无法添加到 Windows 启动项。",
    "Windows स्टार्टअप के लिए CmsDesk का पथ बहुत लंबा है।",
);
pub const STARTUP_SCRIPT_ERROR: Translation = Translation::new(
    "Could not run the last script. {value}",
    "Не удалось запустить последний сценарий. {value}",
    "No se pudo ejecutar el último script. {value}",
    "无法运行上次执行的脚本。{value}",
    "पिछली स्क्रिप्ट नहीं चल सकी। {value}",
);
pub const STARTUP_DRAFT_RECOVERED: Translation = Translation::new(
    "The last script did not run because an unsaved draft was recovered.",
    "Последний сценарий не запущен, потому что восстановлен несохранённый черновик.",
    "El último script no se ejecutó porque se recuperó un borrador sin guardar.",
    "由于恢复了未保存的草稿，上次执行的脚本未运行。",
    "पिछली स्क्रिप्ट नहीं चली क्योंकि बिना सहेजा गया ड्राफ़्ट पुनर्प्राप्त किया गया।",
);
pub const REMEMBER_SCRIPT_ERROR: Translation = Translation::new(
    "Could not remember the last script for startup. {value}",
    "Не удалось запомнить последний сценарий для автозапуска. {value}",
    "No se pudo recordar el último script para el inicio. {value}",
    "无法记录上次执行的脚本以便在启动时运行。{value}",
    "स्टार्टअप के लिए पिछली स्क्रिप्ट सहेजी नहीं जा सकी। {value}",
);
pub const TEXT_TOO_LARGE: Translation = Translation::new(
    "The text exceeds the size limit.",
    "Текст превышает допустимый размер.",
    "El texto supera el límite de tamaño.",
    "文本超过大小限制。",
    "टेक्स्ट आकार सीमा से अधिक है।",
);
pub const CMS_FILES: Translation = Translation::new(
    "Clickermann scripts",
    "Сценарии Clickermann",
    "Scripts de Clickermann",
    "Clickermann 脚本",
    "Clickermann स्क्रिप्ट",
);
pub const TEXT_FILES: Translation = Translation::new(
    "Text files",
    "Текстовые файлы",
    "Archivos de texto",
    "文本文件",
    "टेक्स्ट फ़ाइलें",
);
pub const ALL_FILES: Translation = Translation::new(
    "All files",
    "Все файлы",
    "Todos los archivos",
    "所有文件",
    "सभी फ़ाइलें",
);
pub const FILE_DIALOG: Translation = Translation::new(
    "File dialog",
    "Диалог файлов",
    "Cuadro de diálogo de archivos",
    "文件对话框",
    "फ़ाइल संवाद",
);
pub const RUN: Translation = Translation::new(
    "▶  Run  F5",
    "▶  Запустить  F5",
    "▶  Ejecutar  F5",
    "▶  运行  F5",
    "▶  चलाएँ  F5",
);
pub const PAUSE: Translation = Translation::new("Pause", "Пауза", "Pausar", "暂停", "रोकें");
pub const PAUSED: Translation = Translation::new("Paused", "Пауза", "En pausa", "已暂停", "रुका हुआ");
pub const DEBUG: Translation = Translation::new("Debug", "Отладка", "Depurar", "调试", "डीबग");
pub const HELP: Translation = Translation::new("Help", "Справка", "Ayuda", "帮助", "सहायता");
pub const ABOUT: Translation =
    Translation::new("About", "О программе", "Acerca de", "关于", "परिचय");
pub const ABOUT_VERSION: Translation = Translation::new(
    "Version {value}",
    "Версия {value}",
    "Versión {value}",
    "版本 {value}",
    "संस्करण {value}",
);
pub const STEP: Translation = Translation::new(
    "Step\tF10",
    "Выполнить шаг\tF10",
    "Ejecutar paso\tF10",
    "单步执行\tF10",
    "एक चरण चलाएँ\tF10",
);
pub const STEPPING: Translation = Translation::new(
    "Executing one instruction…",
    "Выполняется одна инструкция…",
    "Ejecutando una instrucción…",
    "正在执行一条指令…",
    "एक निर्देश चल रहा है…",
);
pub const VARIABLES: Translation =
    Translation::new("Variables", "Переменные", "Variables", "变量", "चर");
pub const NO_VARIABLES: Translation = Translation::new(
    "No variables have been assigned yet.",
    "Переменным ещё не присвоены значения.",
    "Todavía no se ha asignado ningún valor a las variables.",
    "尚未给变量赋值。",
    "अभी तक किसी चर को मान नहीं दिया गया है।",
);
pub const PAUSED_AT: Translation = Translation::new(
    "Paused · {value}",
    "Пауза · {value}",
    "En pausa · {value}",
    "已暂停 · {value}",
    "रुका हुआ · {value}",
);
pub const STOP: Translation = Translation::new("Stop", "Стоп", "Detener", "停止", "बंद करें");
pub const RECORD: Translation = Translation::new(
    "●  Record",
    "●  Запись",
    "●  Grabar",
    "●  录制",
    "●  रिकॉर्ड करें",
);
pub const CHECK: Translation = Translation::new(
    "✓  Check",
    "✓  Проверить",
    "✓  Verificar",
    "✓  检查",
    "✓  जाँचें",
);
pub const DESKTOP: Translation =
    Translation::new("Desktop", "Рабочий стол", "Escritorio", "桌面", "डेस्कटॉप");
pub const FLOW: Translation =
    Translation::new("Flowchart", "Схема", "Diagrama", "流程图", "फ़्लोचार्ट");
pub const CODE: Translation = Translation::new("Code", "Код", "Código", "代码", "कोड");
pub const RUN_OPTIONS: Translation = Translation::new(
    "Run options",
    "Параметры запуска",
    "Opciones de ejecución",
    "运行选项",
    "चलाने के विकल्प",
);
pub const CUSTOM_RUN_OPTIONS: Translation = Translation::new(
    "Run options (custom settings)",
    "Параметры запуска изменены",
    "Opciones de ejecución personalizadas",
    "运行选项已修改",
    "चलाने के विकल्प बदले गए हैं",
);
pub const REPEATS: Translation = Translation::new(
    "Number of runs",
    "Число запусков",
    "Número de ejecuciones",
    "运行次数",
    "चलाने की संख्या",
);
pub const RUN_UNTIL_STOPPED: Translation = Translation::new(
    "Run until stopped",
    "До остановки",
    "Ejecutar hasta detener",
    "运行直到停止",
    "रोकने तक चलाएँ",
);
pub const DELAY: Translation = Translation::new(
    "Start delay (s)",
    "Задержка старта, с",
    "Retraso de inicio (s)",
    "启动延迟（秒）",
    "शुरू होने में देरी (से.)",
);
pub const INTERVAL: Translation = Translation::new(
    "Interval (s)",
    "Интервал, с",
    "Intervalo (s)",
    "间隔（秒）",
    "अंतराल (से.)",
);
pub const READY: Translation = Translation::new("Ready", "Готово", "Listo", "就绪", "तैयार");
pub const FILE: Translation = Translation::new("File", "Файл", "Archivo", "文件", "फ़ाइल");
pub const NEW: Translation = Translation::new(
    "New\tCtrl+N",
    "Новый\tCtrl+N",
    "Nuevo\tCtrl+N",
    "新建\tCtrl+N",
    "नई स्क्रिप्ट\tCtrl+N",
);
pub const OPEN: Translation = Translation::new(
    "Open…\tCtrl+O",
    "Открыть…\tCtrl+O",
    "Abrir…\tCtrl+O",
    "打开…\tCtrl+O",
    "खोलें…\tCtrl+O",
);
pub const SAVE: Translation = Translation::new(
    "Save\tCtrl+S",
    "Сохранить\tCtrl+S",
    "Guardar\tCtrl+S",
    "保存\tCtrl+S",
    "सहेजें\tCtrl+S",
);
pub const SAVE_AS: Translation = Translation::new(
    "Save as…",
    "Сохранить как…",
    "Guardar como…",
    "另存为…",
    "इस रूप में सहेजें…",
);
pub const EXIT: Translation = Translation::new("Exit", "Выход", "Salir", "退出", "बाहर निकलें");
pub const RECENT: Translation = Translation::new(
    "Recent scripts",
    "Недавние сценарии",
    "Scripts recientes",
    "最近的脚本",
    "हाल की स्क्रिप्ट",
);
pub const EDIT: Translation = Translation::new("Edit", "Правка", "Editar", "编辑", "संपादन");
pub const SEARCH: Translation = Translation::new(
    "Find and replace…\tCtrl+F / Ctrl+H",
    "Поиск и замена…\tCtrl+F / Ctrl+H",
    "Buscar y reemplazar…\tCtrl+F / Ctrl+H",
    "查找和替换…\tCtrl+F / Ctrl+H",
    "ढूँढें और बदलें…\tCtrl+F / Ctrl+H",
);
pub const FIND_NEXT: Translation = Translation::new(
    "Find next\tF3",
    "Найти далее\tF3",
    "Buscar siguiente\tF3",
    "查找下一个\tF3",
    "अगला मिलान\tF3",
);
pub const INSERT_COORDINATES: Translation = Translation::new(
    "Insert coordinates\tCtrl+Shift+Q",
    "Вставить координаты\tCtrl+Shift+Q",
    "Insertar coordenadas\tCtrl+Shift+Q",
    "插入坐标\tCtrl+Shift+Q",
    "निर्देशांक डालें\tCtrl+Shift+Q",
);
pub const INSERT_TEMPLATE: Translation = Translation::new(
    "Insert template…",
    "Вставить шаблон…",
    "Insertar plantilla…",
    "插入模板…",
    "टेम्पलेट डालें…",
);
pub const WINDOWS: Translation = Translation::new("Windows", "Окна", "Ventanas", "窗口", "विंडो");
pub const WINDOW_MANAGER: Translation = Translation::new(
    "Window manager…",
    "Менеджер окон…",
    "Administrador de ventanas…",
    "窗口管理器…",
    "विंडो प्रबंधक…",
);
pub const WINDOW_GEOMETRY: Translation = Translation::new(
    "Selected window position and size…",
    "Положение и размер выбранного окна…",
    "Posición y tamaño de la ventana seleccionada…",
    "所选窗口的位置和大小…",
    "चुनी गई विंडो की जगह और आकार…",
);
pub const ALWAYS_ON_TOP: Translation = Translation::new(
    "Always on top",
    "Поверх остальных окон",
    "Siempre visible",
    "始终置顶",
    "हमेशा ऊपर रखें",
);
pub const LOG: Translation = Translation::new("Log", "Журнал", "Registro", "日志", "लॉग");
pub const CLEAR: Translation = Translation::new("Clear", "Очистить", "Borrar", "清空", "साफ़ करें");
pub const SAVE_LOG: Translation =
    Translation::new("Save…", "Сохранить…", "Guardar…", "保存…", "सहेजें…");
pub const GO_TO_ERROR: Translation = Translation::new(
    "Go to last error",
    "Перейти к последней ошибке",
    "Ir al último error",
    "转到上一个错误",
    "पिछली त्रुटि पर जाएँ",
);
pub const NO_ERROR_LOCATION: Translation = Translation::new(
    "No error line to open",
    "Нет строки ошибки для перехода",
    "No hay una línea de error a la que ir",
    "没有可跳转的错误行",
    "खोलने के लिए त्रुटि की कोई पंक्ति नहीं है",
);
pub const SETTINGS: Translation =
    Translation::new("Settings", "Настройки", "Configuración", "设置", "सेटिंग्स");
pub const RECORD_MOVEMENT: Translation = Translation::new(
    "Record pointer movement",
    "Записывать перемещения курсора",
    "Grabar el movimiento del puntero",
    "录制指针移动",
    "पॉइंटर की गतिविधि रिकॉर्ड करें",
);
pub const RECORD_RELATIVE: Translation = Translation::new(
    "Record clicks relative to the window",
    "Записывать клики относительно окна",
    "Grabar clics respecto a la ventana",
    "相对于窗口录制点击",
    "विंडो के सापेक्ष क्लिक रिकॉर्ड करें",
);
pub const INTERFACE_LANGUAGE: Translation = Translation::new(
    "Interface language…",
    "Язык интерфейса…",
    "Idioma de la interfaz…",
    "界面语言…",
    "इंटरफ़ेस की भाषा…",
);
pub const LANGUAGE_PROMPT: Translation = Translation::new(
    "Choose the interface language.",
    "Выберите язык интерфейса.",
    "Elige el idioma de la interfaz.",
    "选择界面语言。",
    "इंटरफ़ेस की भाषा चुनें।",
);
pub const LANGUAGE_SAVE_ERROR: Translation = Translation::new(
    "Could not save the interface language.",
    "Не удалось сохранить язык интерфейса.",
    "No se pudo guardar el idioma de la interfaz.",
    "无法保存界面语言。",
    "इंटरफ़ेस की भाषा सहेजी नहीं जा सकी।",
);
