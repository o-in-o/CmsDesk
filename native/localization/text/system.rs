use crate::localization::Translation;

pub const TRAY_SAVE_ERROR: Translation = Translation::new(
    "Could not save the system tray setting.",
    "Не удалось сохранить настройку трея.",
    "No se pudo guardar el ajuste de la bandeja del sistema.",
    "无法保存系统托盘设置。",
    "सिस्टम ट्रे की सेटिंग सहेजी नहीं जा सकी।",
);
pub const CLOSE_DIALOG_ERROR: Translation = Translation::new(
    "Could not open the CmsDesk close dialog.",
    "Не удалось открыть диалог закрытия CmsDesk.",
    "No se pudo abrir el diálogo de cierre de CmsDesk.",
    "无法打开 CmsDesk 的关闭对话框。",
    "CmsDesk बंद करने का संवाद नहीं खुल सका।",
);
pub const OPEN_APP: Translation = Translation::new(
    "Open CmsDesk",
    "Открыть CmsDesk",
    "Abrir CmsDesk",
    "打开 CmsDesk",
    "CmsDesk खोलें",
);
pub const TRAY_CLOSE_PROMPT: Translation = Translation::new(
    "Minimize CmsDesk to the system tray or exit the app?",
    "Свернуть CmsDesk в трей или выйти из программы?",
    "¿Minimizar CmsDesk a la bandeja del sistema o salir de la aplicación?",
    "将 CmsDesk 最小化到系统托盘，还是退出应用？",
    "CmsDesk को सिस्टम ट्रे में छोटा करें या ऐप से बाहर निकलें?",
);
pub const MINIMIZE_BUTTON: Translation = Translation::new(
    "Minimize to tray",
    "Свернуть в трей",
    "Minimizar a la bandeja",
    "最小化到托盘",
    "ट्रे में छोटा करें",
);
pub const SOURCE_LIMIT: Translation = Translation::new(
    "The script exceeds the source limit.",
    "Превышен размер сценария.",
    "El script supera el límite de código fuente.",
    "脚本超过源代码限制。",
    "स्क्रिप्ट सोर्स कोड की सीमा से अधिक है।",
);
pub const FLOW_LABEL: Translation = Translation::new("Label", "Метка", "Etiqueta", "标签", "लेबल");
pub const INVALID_WORKER_REQUEST: Translation = Translation::new(
    "Invalid script runner request.",
    "Неверный запрос исполнителя.",
    "Solicitud no válida del ejecutor de scripts.",
    "脚本执行请求无效。",
    "स्क्रिप्ट रनर का अनुरोध अमान्य है।",
);
pub const INVALID_REQUEST_NUMBER: Translation = Translation::new(
    "Invalid number in the request.",
    "Неверное число в запросе.",
    "Número no válido en la solicitud.",
    "请求中的数值无效。",
    "अनुरोध में संख्या अमान्य है।",
);
pub const REQUEST_TOO_LARGE: Translation = Translation::new(
    "The input exceeds the size limit.",
    "Превышен размер входных данных.",
    "Los datos de entrada superan el límite de tamaño.",
    "输入超过大小限制。",
    "इनपुट आकार सीमा से अधिक है।",
);
pub const EXPECTED_UTF8: Translation = Translation::new(
    "Expected UTF-8.",
    "Ожидался UTF-8.",
    "Se esperaba UTF-8.",
    "需要 UTF-8 编码。",
    "UTF-8 अपेक्षित था।",
);
pub const INVALID_HWND: Translation = Translation::new(
    "Invalid HWND.",
    "Неверный HWND.",
    "HWND no válido.",
    "HWND 无效。",
    "HWND अमान्य है।",
);
pub const MESSAGE_RANGE: Translation = Translation::new(
    "A message parameter is outside the CMS integer range.",
    "Параметр сообщения не помещается в целое число CMS.",
    "Un parámetro del mensaje está fuera del rango de enteros de CMS.",
    "消息参数超出 CMS 整数范围。",
    "संदेश का पैरामीटर CMS की पूर्णांक सीमा से बाहर है।",
);
pub const MESSAGE_ID: Translation = Translation::new(
    "The message ID must be an integer from 0 to 65535.",
    "Номер сообщения должен быть целым числом от 0 до 65535.",
    "El identificador del mensaje debe ser un número entero entre 0 y 65535.",
    "消息编号必须是 0 到 65535 之间的整数。",
    "संदेश ID 0 से 65535 के बीच की पूर्ण संख्या होनी चाहिए।",
);
pub const MESSAGE_PARAMETERS: Translation = Translation::new(
    "Message parameters must be exact CMS integers.",
    "Параметры сообщения должны быть точными целыми числами CMS.",
    "Los parámetros del mensaje deben ser enteros exactos de CMS.",
    "消息参数必须是精确的 CMS 整数。",
    "संदेश के पैरामीटर सटीक CMS पूर्णांक होने चाहिए।",
);
pub const SYSTEM_MESSAGE: Translation = Translation::new(
    "CmsDesk cannot send this system message using numeric parameters.",
    "Системное сообщение не поддерживает числовую передачу в CmsDesk.",
    "CmsDesk no puede enviar este mensaje del sistema con parámetros numéricos.",
    "CmsDesk 无法通过数值参数发送此系统消息。",
    "CmsDesk इस सिस्टम संदेश को संख्यात्मक पैरामीटर से नहीं भेज सकता।",
);
pub const RESERVED_MESSAGE: Translation = Translation::new(
    "This message is reserved for internal CmsDesk windows.",
    "Сообщение зарезервировано для внутренних окон CmsDesk.",
    "Este mensaje está reservado para las ventanas internas de CmsDesk.",
    "此消息保留给 CmsDesk 内部窗口。",
    "यह संदेश CmsDesk की आंतरिक विंडो के लिए आरक्षित है।",
);
pub const MESSAGE_TIMEOUT: Translation = Translation::new(
    "SendMessageTimeoutW: The window was unavailable or did not respond within 200 ms.",
    "SendMessageTimeoutW: окно недоступно или не ответило за 200 мс.",
    "SendMessageTimeoutW: La ventana no estaba disponible o no respondió en 200 ms.",
    "SendMessageTimeoutW：窗口不可用，或未在 200 毫秒内响应。",
    "SendMessageTimeoutW: विंडो उपलब्ध नहीं थी या उसने 200 मि.से. में जवाब नहीं दिया।",
);
pub const SCREENSHOT_SIZE: Translation = Translation::new(
    "Invalid screenshot size.",
    "Недопустимый размер снимка.",
    "Tamaño de captura no válido.",
    "截图大小无效。",
    "स्क्रीनशॉट का आकार अमान्य है।",
);
pub const SCREENSHOT_BOUNDS: Translation = Translation::new(
    "The area extends beyond the screenshot.",
    "Область выходит за границы снимка.",
    "El área queda fuera de los límites de la captura.",
    "区域超出截图边界。",
    "क्षेत्र स्क्रीनशॉट की सीमा से बाहर है।",
);
pub const COLOR_MODE: Translation = Translation::new(
    "The color mode must be between 0 and 8.",
    "Режим цвета должен быть от 0 до 8.",
    "El modo de color debe estar entre 0 y 8.",
    "颜色模式必须介于 0 和 8 之间。",
    "कलर मोड 0 से 8 के बीच होना चाहिए।",
);
pub const PIXEL_BOUNDS: Translation = Translation::new(
    "The pixel is outside the screenshot.",
    "Пиксель за пределами снимка.",
    "El píxel está fuera de la captura.",
    "像素位于截图之外。",
    "पिक्सेल स्क्रीनशॉट से बाहर है।",
);
pub const SCREENSHOT_FORMAT: Translation = Translation::new(
    "The screenshot format must be 0 (BMP) or 1 (JPEG).",
    "Формат снимка должен быть 0 (BMP) или 1 (JPEG).",
    "El formato de captura debe ser 0 (BMP) o 1 (JPEG).",
    "截图格式必须为 0（BMP）或 1（JPEG）。",
    "स्क्रीनशॉट का फ़ॉर्मैट 0 (BMP) या 1 (JPEG) होना चाहिए।",
);
pub const SCREENSHOT_NAME: Translation = Translation::new(
    "Invalid screenshot name.",
    "Недопустимое имя снимка.",
    "Nombre de captura no válido.",
    "截图名称无效。",
    "स्क्रीनशॉट का नाम अमान्य है।",
);
pub const MATCH_ACCURACY: Translation = Translation::new(
    "Accuracy must be between 1 and 100.",
    "Точность должна быть от 1 до 100.",
    "La precisión debe estar entre 1 y 100.",
    "匹配精度必须介于 1 和 100 之间。",
    "सटीकता 1 से 100 के बीच होनी चाहिए।",
);
pub const SCREEN_COMMAND: Translation = Translation::new(
    "Unknown screen command.",
    "Неизвестная экранная команда.",
    "Comando de pantalla desconocido.",
    "未知屏幕命令。",
    "स्क्रीन कमांड पहचानी नहीं गई।",
);
pub const TOO_MANY_MATCHES: Translation = Translation::new(
    "Too many matches.",
    "Слишком много совпадений.",
    "Hay demasiadas coincidencias.",
    "匹配项过多。",
    "बहुत ज़्यादा मिलान मिले।",
);
pub const EXPECTED_BMP: Translation = Translation::new(
    "Expected a BMP image.",
    "Ожидалось изображение BMP.",
    "Se esperaba una imagen BMP.",
    "需要 BMP 图像。",
    "BMP इमेज अपेक्षित थी।",
);
pub const BMP_FORMAT: Translation = Translation::new(
    "An uncompressed 24-bit or 32-bit BMP is required.",
    "Нужен несжатый BMP 24 или 32 бита.",
    "Se necesita un BMP sin comprimir de 24 o 32 bits.",
    "需要未压缩的 24 位或 32 位 BMP。",
    "बिना कंप्रेशन वाली 24-बिट या 32-बिट BMP चाहिए।",
);
pub const BMP_HEIGHT: Translation = Translation::new(
    "Invalid BMP height.",
    "Некорректная высота BMP.",
    "Altura de BMP no válida.",
    "BMP 高度无效。",
    "BMP की ऊँचाई अमान्य है।",
);
pub const BMP_TRUNCATED: Translation = Translation::new(
    "The BMP is truncated.",
    "BMP обрезан.",
    "El BMP está incompleto.",
    "BMP 文件不完整。",
    "BMP अधूरी है।",
);
pub const GDI_BUFFER: Translation = Translation::new(
    "Invalid GDI buffer size.",
    "Недопустимый размер буфера GDI.",
    "Tamaño de búfer GDI no válido.",
    "GDI 缓冲区大小无效。",
    "GDI बफ़र का आकार अमान्य है।",
);
pub const JPEG_SAVE: Translation = Translation::new(
    "Saving JPEG: GDI+ {value}",
    "Сохранение JPEG: GDI+ {value}",
    "Al guardar el JPEG: GDI+ {value}",
    "保存 JPEG：GDI+ {value}",
    "JPEG सहेजते समय: GDI+ {value}",
);
pub const EXPECTED_URL: Translation = Translation::new(
    "Expected an HTTP or HTTPS URL.",
    "Ожидается URL с HTTP или HTTPS.",
    "Se esperaba una URL con HTTP o HTTPS.",
    "需要 HTTP 或 HTTPS URL。",
    "HTTP या HTTPS URL अपेक्षित था।",
);
pub const HTTP_SCHEMES: Translation = Translation::new(
    "Supported protocols are HTTP and HTTPS.",
    "Доступны HTTP и HTTPS.",
    "Los protocolos compatibles son HTTP y HTTPS.",
    "支持的协议为 HTTP 和 HTTPS。",
    "HTTP और HTTPS प्रोटोकॉल समर्थित हैं।",
);
pub const INVALID_URL: Translation = Translation::new(
    "Invalid URL.",
    "Неверный URL.",
    "URL no válida.",
    "URL 无效。",
    "URL अमान्य है।",
);
pub const INVALID_IPV6: Translation = Translation::new(
    "Invalid IPv6 address.",
    "Неверный адрес IPv6.",
    "Dirección IPv6 no válida.",
    "IPv6 地址无效。",
    "IPv6 पता अमान्य है।",
);
pub const INVALID_PORT: Translation = Translation::new(
    "Invalid port.",
    "Неверный порт.",
    "Puerto no válido.",
    "端口无效。",
    "पोर्ट अमान्य है।",
);
pub const INVALID_HTTP_HEADER: Translation = Translation::new(
    "Invalid HTTP header.",
    "Неверный HTTP-заголовок.",
    "Encabezado HTTP no válido.",
    "HTTP 标头无效。",
    "HTTP हेडर अमान्य है।",
);
pub const HTTP_STATUS: Translation = Translation::new(
    "HTTP status code",
    "Код HTTP",
    "Código de estado HTTP",
    "HTTP 状态码",
    "HTTP स्थिति कोड",
);
pub const HTTP_SIZE: Translation = Translation::new(
    "The HTTP response exceeds 1 MiB.",
    "Ответ HTTP превышает 1 МиБ.",
    "La respuesta HTTP supera 1 MiB.",
    "HTTP 响应超过 1 MiB。",
    "HTTP रिस्पॉन्स का आकार 1 MiB से अधिक है।",
);
pub const CONTROL_CLOSED: Translation = Translation::new(
    "The Windows control has closed.",
    "Элемент Windows закрыт.",
    "El control de Windows se ha cerrado.",
    "Windows 控件已关闭。",
    "Windows कंट्रोल बंद हो गया है।",
);
pub const CONTROL_OTHER_THREAD: Translation = Translation::new(
    "The control belongs to another script runner thread.",
    "Элемент находится в другом потоке исполнителя.",
    "El control pertenece a otro hilo del ejecutor de scripts.",
    "控件属于脚本执行器的其他线程。",
    "कंट्रोल स्क्रिप्ट रनर के किसी दूसरे थ्रेड में है।",
);
pub const CONTROL_TIMEOUT: Translation = Translation::new(
    "The Windows control was unavailable or did not respond within 250 ms.",
    "Элемент Windows недоступен или не ответил за 250 мс.",
    "El control de Windows no estaba disponible o no respondió en 250 ms.",
    "Windows 控件不可用，或未在 250 毫秒内响应。",
    "Windows कंट्रोल उपलब्ध नहीं था या उसने 250 मि.से. में जवाब नहीं दिया।",
);
pub const CONTROL_TEXT_RANGE: Translation = Translation::new(
    "The control’s text length is outside the CMS range.",
    "Длина текста элемента вне допустимого диапазона CMS.",
    "La longitud del texto del control está fuera del rango de CMS.",
    "控件文本长度超出 CMS 允许范围。",
    "कंट्रोल के टेक्स्ट की लंबाई CMS की सीमा से बाहर है।",
);
pub const CONTROL_TEXT_INVALID: Translation = Translation::new(
    "The control returned an invalid text length.",
    "Элемент вернул неверную длину текста.",
    "El control devolvió una longitud de texto no válida.",
    "控件返回的文本长度无效。",
    "कंट्रोल ने टेक्स्ट की अमान्य लंबाई लौटाई।",
);
pub const CONTROL_TEXT_LIMIT: Translation = Translation::new(
    "The control’s text exceeds the CMS limit.",
    "Длина текста элемента превышает предел CMS.",
    "El texto del control supera el límite de CMS.",
    "控件文本长度超过 CMS 上限。",
    "कंट्रोल का टेक्स्ट CMS की सीमा से अधिक है।",
);
pub const CONTROL_TEXT_CHANGED: Translation = Translation::new(
    "The control’s text changed while it was being read.",
    "Текст элемента изменился во время чтения.",
    "El texto del control cambió durante la lectura.",
    "控件文本在读取时发生了变化。",
    "पढ़ते समय कंट्रोल का टेक्स्ट बदल गया।",
);
pub const CONTROL_TEXT_NUL: Translation = Translation::new(
    "Windows control text cannot contain a null character.",
    "Текст элемента Windows не может содержать нулевой символ.",
    "El texto del control de Windows no puede contener un carácter nulo.",
    "Windows 控件文本不能包含空字符。",
    "Windows कंट्रोल के टेक्स्ट में नल वर्ण नहीं हो सकता।",
);
pub const CONTROL_TEXT_REJECTED: Translation = Translation::new(
    "The Windows control rejected the text change.",
    "Элемент Windows отклонил изменение текста.",
    "El control de Windows rechazó el cambio de texto.",
    "Windows 控件拒绝了文本更改。",
    "Windows कंट्रोल ने टेक्स्ट का बदलाव स्वीकार नहीं किया।",
);
