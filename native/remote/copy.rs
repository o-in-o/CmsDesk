use crate::localization::Translation;

pub(super) const SERVER: Translation =
    Translation::new("Server", "Сервер", "Servidor", "服务器", "सर्वर");
pub(super) const PORT: Translation = Translation::new("Port", "Порт", "Puerto", "端口", "पोर्ट");
pub(super) const USER: Translation = Translation::new(
    "User name",
    "Имя пользователя",
    "Usuario",
    "用户名",
    "उपयोगकर्ता नाम",
);
pub(super) const FIT: Translation = Translation::new(
    "Fit desktop to window",
    "Вписать рабочий стол в окно",
    "Ajustar escritorio a la ventana",
    "将桌面缩放至窗口",
    "डेस्कटॉप को विंडो में फ़िट करें",
);
pub(super) const SAVE: Translation = Translation::new(
    "Save settings",
    "Сохранить настройки",
    "Guardar ajustes",
    "保存设置",
    "सेटिंग सहेजें",
);
pub(super) const DETACH: Translation = Translation::new(
    "Open in separate window",
    "Открыть в отдельном окне",
    "Abrir en otra ventana",
    "在独立窗口中打开",
    "अलग विंडो में खोलें",
);
pub(super) const ATTACH: Translation = Translation::new(
    "Return to tab",
    "Вернуть во вкладку",
    "Volver a la pestaña",
    "返回选项卡",
    "टैब पर वापस जाएँ",
);
pub(super) const FULLSCREEN: Translation = Translation::new(
    "Full screen",
    "На весь экран",
    "Pantalla completa",
    "全屏",
    "पूर्ण स्क्रीन",
);
pub(super) const FULLSCREEN_FAILED: Translation = Translation::new(
    "Could not open full screen ({value}).",
    "Не удалось развернуть сеанс на весь экран ({value}).",
    "No se pudo abrir la pantalla completa ({value}).",
    "无法进入全屏（{value}）。",
    "पूर्ण स्क्रीन नहीं खोल सके ({value})।",
);
pub(super) const CONNECT: Translation =
    Translation::new("Connect", "Подключиться", "Conectar", "连接", "कनेक्ट करें");
pub(super) const DISCONNECT: Translation = Translation::new(
    "Disconnect",
    "Отключиться",
    "Desconectar",
    "断开",
    "डिस्कनेक्ट करें",
);
pub(super) const CANCEL: Translation = Translation::new(
    "Cancel connection",
    "Отменить подключение",
    "Cancelar conexión",
    "取消连接",
    "कनेक्शन रद्द करें",
);
pub(super) const IDLE: Translation = Translation::new(
    "Enter the address of an RDP server to connect.",
    "Укажите адрес RDP-сервера, чтобы подключиться.",
    "Indica la dirección de un servidor RDP para conectarte.",
    "输入 RDP 服务器地址以连接。",
    "कनेक्ट करने के लिए RDP सर्वर का पता डालें।",
);
pub(super) const CONNECTING: Translation = Translation::new(
    "Connecting…",
    "Подключение…",
    "Conectando…",
    "正在连接…",
    "कनेक्ट हो रहा है…",
);
pub(super) const CONNECTED: Translation = Translation::new(
    "Connected",
    "Подключено",
    "Conectado",
    "已连接",
    "कनेक्ट हो गया",
);
pub(super) const DISCONNECTED: Translation = Translation::new(
    "Disconnected",
    "Сеанс отключён",
    "Desconectado",
    "连接已断开",
    "कनेक्शन बंद है",
);
pub(super) const FAILED: Translation = Translation::new(
    "RDP connection failed ({value}).",
    "Ошибка подключения RDP ({value}).",
    "Error de conexión RDP ({value}).",
    "RDP 连接失败（{value}）。",
    "RDP कनेक्शन विफल ({value})।",
);
pub(super) const SEND_FAILED: Translation = Translation::new(
    "Could not send the key ({value}).",
    "Не удалось отправить клавишу ({value}).",
    "No se pudo enviar la tecla ({value}).",
    "无法发送按键（{value}）。",
    "कुंजी भेजी नहीं जा सकी ({value})।",
);
pub(super) const FIT_FAILED: Translation = Translation::new(
    "Could not change desktop scaling ({value}).",
    "Не удалось изменить масштаб рабочего стола ({value}).",
    "No se pudo cambiar la escala del escritorio ({value}).",
    "无法更改桌面缩放（{value}）。",
    "डेस्कटॉप का स्केल बदला नहीं जा सका ({value})।",
);
pub(super) const RESIZE_FAILED: Translation = Translation::new(
    "The session could not change resolution. Reconnect at the desired window size.",
    "Не удалось изменить разрешение сеанса. Установите нужный размер окна и подключитесь заново.",
    "No se pudo cambiar la resolución de la sesión. Ajusta la ventana y vuelve a conectarte.",
    "无法更改会话分辨率。请调整窗口大小后重新连接。",
    "सेशन का रिज़ॉल्यूशन नहीं बदल सका। विंडो का आकार तय करके दोबारा कनेक्ट करें।",
);
pub(super) const SAVED: Translation = Translation::new(
    "RDP settings saved.",
    "Настройки RDP сохранены.",
    "Ajustes de RDP guardados.",
    "RDP 设置已保存。",
    "RDP सेटिंग सहेजी गईं।",
);
pub(super) const SAVE_FAILED: Translation = Translation::new(
    "Could not save RDP settings ({value}).",
    "Не удалось сохранить настройки RDP ({value}).",
    "No se pudieron guardar los ajustes de RDP ({value}).",
    "无法保存 RDP 设置（{value}）。",
    "RDP सेटिंग सहेजी नहीं जा सकीं ({value})।",
);
pub(super) const INVALID_SERVER: Translation = Translation::new(
    "Enter a host name or IP address. Use the Port field for the port.",
    "Введите имя хоста или IP-адрес. Порт укажите в отдельном поле.",
    "Introduce un nombre de host o una dirección IP. Usa el campo Puerto para el puerto.",
    "请输入主机名或 IP 地址。请在端口栏填写端口。",
    "होस्ट नाम या IP पता डालें। पोर्ट के लिए अलग फ़ील्ड है।",
);
pub(super) const INVALID_PORT: Translation = Translation::new(
    "Enter a port from 1 to 65535.",
    "Укажите порт от 1 до 65535.",
    "Introduce un puerto entre 1 y 65535.",
    "请输入 1 到 65535 之间的端口。",
    "1 से 65535 तक का पोर्ट डालें।",
);
