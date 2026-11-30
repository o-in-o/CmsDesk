use crate::localization::Translation;

pub const OUTLINE: Translation = Translation::new(
    "Script outline",
    "Структура сценария",
    "Estructura del script",
    "脚本结构",
    "स्क्रिप्ट की संरचना",
);
pub const RUN_LOG: Translation = Translation::new(
    "Run log",
    "Журнал выполнения",
    "Registro de ejecución",
    "运行日志",
    "रन लॉग",
);
pub const LEFT_CLICK: Translation = Translation::new(
    "Left click",
    "Левый щелчок",
    "Clic izquierdo",
    "左键单击",
    "बायाँ क्लिक",
);
pub const MOUSE_CLICK: Translation = Translation::new(
    "Mouse click",
    "Щелчок мыши",
    "Clic del ratón",
    "鼠标单击",
    "माउस क्लिक",
);
pub const RIGHT_CLICK: Translation = Translation::new(
    "Right click",
    "Правый щелчок",
    "Clic derecho",
    "右键单击",
    "दायाँ क्लिक",
);
pub const DOUBLE_CLICK: Translation = Translation::new(
    "Double-click",
    "Двойной щелчок",
    "Doble clic",
    "双击",
    "डबल क्लिक",
);
pub const WAIT: Translation = Translation::new("Wait", "Ожидание", "Espera", "等待", "इंतज़ार");
pub const TYPE_TEXT: Translation = Translation::new(
    "Type text",
    "Ввод текста",
    "Escribir texto",
    "输入文本",
    "टेक्स्ट टाइप करें",
);
pub const KEY_PRESS: Translation = Translation::new(
    "Key press",
    "Нажатие клавиши",
    "Pulsación de tecla",
    "按键",
    "कुंजी दबाएँ",
);
pub const LOG_MESSAGE: Translation = Translation::new(
    "Log message",
    "Сообщение в журнал",
    "Mensaje de registro",
    "记录消息",
    "लॉग संदेश",
);
pub const REPLACE_LOCKED: Translation = Translation::new(
    "Stop the script or recording before replacing text.",
    "Для замены текста остановите сценарий или запись.",
    "Detén el script o la grabación antes de reemplazar texto.",
    "请先停止脚本或录制，再替换文本。",
    "टेक्स्ट बदलने से पहले स्क्रिप्ट या रिकॉर्डिंग बंद करें।",
);
pub const TEXT_NOT_FOUND: Translation = Translation::new(
    "Text not found.",
    "Текст не найден.",
    "No se encontró el texto.",
    "未找到文本。",
    "टेक्स्ट नहीं मिला।",
);
pub const ALL_REPLACED: Translation = Translation::new(
    "All matches replaced.",
    "Все совпадения заменены.",
    "Se reemplazaron todas las coincidencias.",
    "已替换所有匹配项。",
    "सभी मिलान बदल दिए गए।",
);
pub const TEXT_REPLACED: Translation = Translation::new(
    "Text replaced.",
    "Текст заменён.",
    "Texto reemplazado.",
    "已替换文本。",
    "टेक्स्ट बदल दिया गया।",
);
pub const REPLACE_TOO_LARGE: Translation = Translation::new(
    "Replacing the text would make the script larger than 4 MiB.",
    "После замены сценарий превысит 4 МиБ.",
    "El reemplazo haría que el script superara los 4 MiB.",
    "替换后脚本将超过 4 MiB。",
    "टेक्स्ट बदलने पर स्क्रिप्ट 4 MiB से बड़ी हो जाएगी।",
);
pub const START: Translation = Translation::new("Start", "Старт", "Inicio", "开始", "शुरू");
pub const WAIT_BLOCK: Translation = Translation::new("Delay", "Задержка", "Espera", "延时", "विलंब");
pub const SCRIPT_START: Translation = Translation::new(
    "Start of the script",
    "Начало сценария",
    "Inicio del script",
    "脚本起点",
    "स्क्रिप्ट की शुरुआत",
);
pub const MILLISECONDS: Translation = Translation::new("ms", "мс", "ms", "毫秒", "मि.से.");
pub const CURRENT_POSITION: Translation = Translation::new(
    "Current pointer position",
    "Текущая позиция курсора",
    "Posición actual del puntero",
    "指针当前位置",
    "पॉइंटर की मौजूदा जगह",
);
pub const EXPRESSION: Translation = Translation::new(
    "CMS expression",
    "Выражение CMS",
    "Expresión CMS",
    "CMS 表达式",
    "CMS एक्सप्रेशन",
);
pub const ELSE: Translation = Translation::new("Else", "Иначе", "Si no", "否则", "वरना");
pub const DEFAULT: Translation = Translation::new(
    "Default",
    "По умолчанию",
    "Predeterminado",
    "默认",
    "डिफ़ॉल्ट",
);
pub const YES: Translation = Translation::new("Yes", "Да", "Sí", "是", "हाँ");
pub const NO: Translation = Translation::new("No", "Нет", "No", "否", "नहीं");
pub const UNMATCHED: Translation = Translation::new(
    "No match",
    "Нет совпадения",
    "Sin coincidencia",
    "无匹配",
    "कोई मिलान नहीं",
);
pub const REPEAT: Translation = Translation::new("Repeat", "Повтор", "Repetir", "重复", "दोहराएँ");
pub const ARROW_CYCLE: Translation = Translation::new(
    "This arrow would create a loop.",
    "Эта стрелка замкнёт цепочку.",
    "Esta flecha crearía un bucle.",
    "此箭头会形成环路。",
    "इस तीर से एक लूप बन जाएगा।",
);
pub const CONNECT_ALL: Translation = Translation::new(
    "Use arrows to link all actions in a single chain from Start.",
    "Соедините все действия стрелками в одну цепочку от блока «Старт».",
    "Conecta todas las acciones con flechas en una sola cadena desde Inicio.",
    "请用箭头将所有操作连成一条从“开始”出发的链。",
    "तीरों से सभी कार्रवाइयों को “शुरू” से एक सिलसिले में जोड़ें।",
);
pub const BACK: Translation = Translation::new("Back", "Назад", "Volver", "返回", "वापस");
pub const REMOVE_BLOCK: Translation = Translation::new(
    "Delete block",
    "Удалить блок",
    "Eliminar bloque",
    "删除块",
    "ब्लॉक हटाएँ",
);
pub const LINE: Translation = Translation::new("line", "строка", "línea", "行", "पंक्ति");
pub const INCLUDED_DEFINITION: Translation = Translation::new(
    "Definition in an included file",
    "Определение во включённом файле",
    "Definición en un archivo incluido",
    "定义位于包含的文件中",
    "शामिल फ़ाइल में परिभाषा",
);
pub const TOO_MANY_BLOCKS: Translation = Translation::new(
    "A flowchart can contain up to 200 blocks.",
    "В схеме может быть до 200 блоков.",
    "Un diagrama puede tener hasta 200 bloques.",
    "流程图最多可包含 200 个块。",
    "फ़्लोचार्ट में अधिकतम 200 ब्लॉक हो सकते हैं।",
);
pub const DURATION_PROMPT: Translation = Translation::new(
    "Enter the duration in milliseconds.",
    "Длительность в миллисекундах",
    "Escribe la duración en milisegundos.",
    "请输入时长（毫秒）。",
    "अवधि मिलीसेकंड में डालें।",
);
pub const CLICK_PROMPT: Translation = Translation::new(
    "Enter X and Y separated by a comma. Leave blank to use the pointer position at runtime.",
    "Введите X и Y через запятую. Пустое поле использует позицию курсора во время выполнения.",
    "Escribe X e Y separados por una coma. Deja el campo vacío para usar la posición del puntero al ejecutar.",
    "请输入 X 和 Y，用英文逗号分隔。留空则使用运行时的指针位置。",
    "X और Y कॉमा से अलग करके डालें। रन के समय पॉइंटर की जगह इस्तेमाल करने के लिए खाली छोड़ें।",
);
pub const BLOCK_CODE_PROMPT: Translation = Translation::new(
    "Edit the block’s CMS code.",
    "Измените CMS-код блока.",
    "Edita el código CMS del bloque.",
    "编辑此块的 CMS 代码。",
    "ब्लॉक का CMS कोड संपादित करें।",
);
pub const DURATION_INVALID: Translation = Translation::new(
    "Enter a whole number of milliseconds, zero or greater.",
    "Введите целое неотрицательное число миллисекунд.",
    "Escribe un número entero de milisegundos igual o mayor que cero.",
    "请输入非负的整数毫秒数。",
    "मिलीसेकंड में शून्य या उससे बड़ी पूर्ण संख्या डालें।",
);
pub const COORDINATE_INVALID: Translation = Translation::new(
    "Enter two integer coordinates separated by a comma.",
    "Введите две целые координаты через запятую.",
    "Escribe dos coordenadas enteras separadas por una coma.",
    "请输入两个整数坐标，用英文逗号分隔。",
    "दो पूर्णांक निर्देशांक कॉमा से अलग करके डालें।",
);
pub const CODE_REQUIRED: Translation = Translation::new(
    "Enter the block’s CMS code.",
    "Введите CMS-код блока.",
    "Escribe el código CMS del bloque.",
    "请输入此块的 CMS 代码。",
    "ब्लॉक का CMS कोड डालें।",
);
pub const OPTIONS: Translation =
    Translation::new("Options…", "Параметры…", "Opciones…", "选项…", "विकल्प…");
pub const REMOVE_ARROW: Translation = Translation::new(
    "Remove outgoing arrow",
    "Убрать исходящую стрелку",
    "Quitar flecha saliente",
    "移除出箭头",
    "बाहर जाने वाला तीर हटाएँ",
);
pub const ADD_BLOCK: Translation = Translation::new(
    "Add next block…",
    "Добавить следующий блок…",
    "Añadir el siguiente bloque…",
    "添加下一个块…",
    "अगला ब्लॉक जोड़ें…",
);
pub const JUMP_LABEL: Translation = Translation::new("label", "метка", "etiqueta", "标签", "लेबल");
pub const LEGEND: Translation = Translation::new("Legend", "Легенда", "Leyenda", "图例", "संकेत");
pub const COMMAND: Translation = Translation::new("Command", "Команда", "Comando", "命令", "कमांड");
pub const CONDITION: Translation =
    Translation::new("Condition", "Условие", "Condición", "条件", "शर्त");
pub const BRANCH: Translation = Translation::new("Branch", "Ветка", "Rama", "分支", "शाखा");
pub const BLOCK: Translation = Translation::new("Block", "Блок", "Bloque", "块", "ब्लॉक");
pub const END: Translation = Translation::new("End", "Конец", "Fin", "结束", "अंत");
pub const NEXT_STEP: Translation = Translation::new(
    "Next step",
    "Следующий шаг",
    "Siguiente paso",
    "下一步",
    "अगला कदम",
);
pub const CHOICE_OR_JUMP: Translation = Translation::new(
    "Choice / jump",
    "Выбор / переход",
    "Selección / salto",
    "选择 / 跳转",
    "चयन / जंप",
);
pub const GO_TO_DEFINITION: Translation = Translation::new(
    "↗ Go to definition",
    "↗ К определению",
    "↗ Ir a la definición",
    "↗ 转到定义",
    "↗ परिभाषा पर जाएँ",
);
pub const FIRST_BLOCK_HINT: Translation = Translation::new(
    "Choose “Add next block…” to add your first command.",
    "Нажмите «Добавить следующий блок…» и выберите первую команду.",
    "Pulsa «Añadir el siguiente bloque…» y elige la primera orden.",
    "点击“添加下一个块…”并选择第一条命令。",
    "«अगला ब्लॉक जोड़ें…» दबाएँ और पहला कमांड चुनें।",
);
pub const DRAG_BLOCK_HINT: Translation = Translation::new(
    "Drag a block to move it. Use ▾ / ▸ to collapse or expand it.",
    "Перетащите блок целиком. ▾ / ▸ — свернуть или развернуть.",
    "Arrastra un bloque para moverlo. Usa ▾ / ▸ para contraerlo o expandirlo.",
    "拖动块可移动。使用 ▾ / ▸ 折叠或展开。",
    "ब्लॉक खींचकर ले जाएँ। समेटने या फैलाने के लिए ▾ / ▸ दबाएँ।",
);
pub const ZOOM_HINT: Translation = Translation::new(
    "Use Ctrl + scroll to zoom. Click the percentage to return to the start.",
    "Ctrl + колесо — масштаб. Нажатие на % — к началу.",
    "Usa Ctrl + rueda para acercar o alejar. Haz clic en el porcentaje para volver al inicio.",
    "按 Ctrl 并滚动以缩放。单击百分比可回到起点。",
    "ज़ूम के लिए Ctrl + स्क्रॉल करें। शुरुआत में लौटने के लिए प्रतिशत पर क्लिक करें।",
);
