use crate::{language::Result, win};
use std::{
    fmt::Display,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(usize)]
pub enum Locale {
    #[default]
    English,
    Chinese,
    Hindi,
    Spanish,
    Russian,
}

#[cfg(not(test))]
static CURRENT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
#[cfg(test)]
thread_local! { static CURRENT: std::cell::Cell<Locale> = const { std::cell::Cell::new(Locale::English) }; }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_preference_defaults_to_english_and_round_trips() {
        let dir = std::env::temp_dir().join(format!("cmsdesk-language-{}", std::process::id()));
        let path = dir.join("interface-language.txt");
        assert_eq!(read_preference(&path), Locale::English);
        for locale in Locale::ALL.into_iter().chain([Locale::English]) {
            write_preference(&path, locale).unwrap();
            assert_eq!(read_preference(&path), locale);
        }
        for invalid in [
            b"unknown".as_slice(),
            b"\xff",
            b"ru                                ",
        ] {
            fs::write(&path, invalid).unwrap();
            assert_eq!(read_preference(&path), Locale::English);
        }
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}

impl Locale {
    pub const ALL: [Self; 5] = [
        Self::English,
        Self::Chinese,
        Self::Hindi,
        Self::Spanish,
        Self::Russian,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Russian => "ru",
            Self::Spanish => "es",
            Self::Chinese => "zh-Hans",
            Self::Hindi => "hi",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Russian => "Русский",
            Self::Spanish => "Español",
            Self::Chinese => "简体中文",
            Self::Hindi => "हिन्दी",
        }
    }

    pub fn from_code(code: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|locale| locale.code() == code)
            .unwrap_or_default()
    }
}

pub fn settings_dir() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("CmsDesk"))
}

pub fn preference_path() -> Option<PathBuf> {
    Some(settings_dir()?.join("interface-language.txt"))
}

pub fn preferred() -> Locale {
    preference_path().map_or(Locale::default(), |path| read_preference(&path))
}

fn read_preference(path: &Path) -> Locale {
    let mut code = String::new();
    if File::open(path)
        .and_then(|file| file.take(32).read_to_string(&mut code))
        .is_ok_and(|bytes| bytes < 32)
    {
        Locale::from_code(code.trim())
    } else {
        Locale::default()
    }
}

pub fn save_preference(path: Option<&Path>, locale: Locale) -> Result<()> {
    let path = path.ok_or_else(|| "LOCALAPPDATA".to_owned())?;
    if read_preference(path) == locale {
        return Ok(());
    }
    write_preference(path, locale)
}

fn write_preference(path: &Path, locale: Locale) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    }
    win::save_file(path, locale.code().as_bytes())
}

pub fn set_current(locale: Locale) {
    #[cfg(not(test))]
    CURRENT.store(locale as usize, std::sync::atomic::Ordering::Relaxed);
    #[cfg(test)]
    CURRENT.set(locale);
}

pub fn current() -> Locale {
    #[cfg(not(test))]
    return Locale::ALL[CURRENT.load(std::sync::atomic::Ordering::Relaxed)];
    #[cfg(test)]
    CURRENT.get()
}

#[derive(Clone, Copy)]
pub struct Translation {
    en: &'static str,
    ru: &'static str,
    es: &'static str,
    zh: &'static str,
    hi: &'static str,
}

impl Translation {
    pub const fn new(
        en: &'static str,
        ru: &'static str,
        es: &'static str,
        zh: &'static str,
        hi: &'static str,
    ) -> Self {
        Self { en, ru, es, zh, hi }
    }

    pub const fn invariant(text: &'static str) -> Self {
        Self::new(text, text, text, text, text)
    }

    pub fn get(self) -> &'static str {
        self.for_locale(current())
    }

    pub const fn for_locale(self, locale: Locale) -> &'static str {
        match locale {
            Locale::English => self.en,
            Locale::Russian => self.ru,
            Locale::Spanish => self.es,
            Locale::Chinese => self.zh,
            Locale::Hindi => self.hi,
        }
    }

    pub fn with(self, value: impl Display) -> String {
        self.get().replace("{value}", &value.to_string())
    }
}

pub mod text {
    use super::Translation;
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
    pub const FLOW_LABEL: Translation =
        Translation::new("Label", "Метка", "Etiqueta", "标签", "लेबल");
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
    pub const PAUSED: Translation =
        Translation::new("Paused", "Пауза", "En pausa", "已暂停", "रुका हुआ");
    pub const DEBUG: Translation = Translation::new("Debug", "Отладка", "Depurar", "调试", "डीबग");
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
    pub const WINDOWS: Translation =
        Translation::new("Windows", "Окна", "Ventanas", "窗口", "विंडो");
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
    pub const CLEAR: Translation =
        Translation::new("Clear", "Очистить", "Borrar", "清空", "साफ़ करें");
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
    pub const SCREEN: Translation =
        Translation::new("Screen", "Экран", "Pantalla", "屏幕", "स्क्रीन");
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
    pub const CANCEL: Translation =
        Translation::new("Cancel", "Отмена", "Cancelar", "取消", "रद्द करें");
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
    pub const WAIT_BLOCK: Translation =
        Translation::new("Delay", "Задержка", "Espera", "延时", "विलंब");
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
    pub const REPEAT: Translation =
        Translation::new("Repeat", "Повтор", "Repetir", "重复", "दोहराएँ");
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
    pub const JUMP_LABEL: Translation =
        Translation::new("label", "метка", "etiqueta", "标签", "लेबल");
    pub const LEGEND: Translation = Translation::new("Legend", "Легенда", "Leyenda", "图例", "संकेत");
    pub const COMMAND: Translation =
        Translation::new("Command", "Команда", "Comando", "命令", "कमांड");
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
        "Синтаксис проверен. Инструкций: {value}.",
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
}
