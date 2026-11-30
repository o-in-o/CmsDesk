use crate::{http, language::Result, localization, vm::Control, win};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

pub const FILE_NAME: &str = "variation.cms";
const RELEASE: &str = "variation-v1";
const SHA256: &str = "EE073FB06B4E28FDC3F9F74582358760342E3D3F7551C71C4BE0D4B3613D6B28";
const MAX_BYTES: usize = 16 * 1024;

pub enum Status {
    Missing,
    Installed,
    Invalid,
}

fn path() -> Result<PathBuf> {
    let settings = localization::settings_dir().ok_or("LOCALAPPDATA")?;
    Ok(settings.join("modules").join(FILE_NAME))
}

pub fn status() -> Status {
    match path().and_then(|path| read(&path)) {
        Ok(Some(_)) => Status::Installed,
        Ok(None) => Status::Missing,
        Err(_) => Status::Invalid,
    }
}

pub fn load(name: &str) -> Result<(PathBuf, String)> {
    if !name.eq_ignore_ascii_case("variation") {
        return Err(text::UNKNOWN.with(name));
    }
    let path = path()?;
    let source = read(&path)?.ok_or_else(|| text::REQUIRED.get().to_owned())?;
    Ok((path, source))
}

fn read(path: &Path) -> Result<Option<String>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    let mut bytes = Vec::new();
    file.take((MAX_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    validate(&bytes).map(Some)
}

fn validate(bytes: &[u8]) -> Result<String> {
    let invalid = || text::INVALID.get().to_owned();
    if bytes.len() > MAX_BYTES {
        return Err(invalid());
    }
    let source = std::str::from_utf8(bytes)
        .map_err(|_| invalid())?
        .replace("\r\n", "\n");
    if win::sha256(source.as_bytes())? != SHA256 {
        return Err(invalid());
    }
    Ok(source)
}

fn install(source: &str) -> Result<()> {
    let path = path()?;
    let parent = path.parent().ok_or("LOCALAPPDATA")?;
    fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    win::save_file(&path, source.as_bytes())
}

pub fn install_local(path: &Path) -> Result<()> {
    let source = read(path)?.ok_or_else(|| text::FILE_MISSING.get().to_owned())?;
    install(&source)
}

pub fn download_url() -> Option<String> {
    release_url(option_env!("CMSDESK_MODULES_GITHUB_REPOSITORY")?)
}

fn release_url(repository: &str) -> Option<String> {
    let (owner, repo) = repository.split_once('/')?;
    let valid = |part: &str| {
        !matches!(part, "" | "." | "..")
            && part
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.'))
    };
    (valid(owner) && valid(repo)).then(|| {
        format!("https://github.com/{owner}/{repo}/releases/download/{RELEASE}/{FILE_NAME}")
    })
}

pub fn download(url: &str) -> Result<()> {
    let source = http::get(url, &[], &Control::default())?;
    install(&validate(source.as_bytes())?)
}

#[cfg(test)]
#[test]
fn variation_package_and_github_release() {
    let source = include_str!("../modules/variation/variation.cms").replace("\r\n", "\n");
    assert_eq!(
        validate(source.replace('\n', "\r\n").as_bytes()).unwrap(),
        source
    );
    assert!(validate(format!("{source}\nHALT").as_bytes()).is_err());
    assert!(validate(&[0; MAX_BYTES + 1]).is_err());
    assert_eq!(
        release_url("owner/CmsDesk").as_deref(),
        Some("https://github.com/owner/CmsDesk/releases/download/variation-v1/variation.cms")
    );
    assert_eq!(release_url("other/../here"), None);
    assert_eq!(release_url("owner/.."), None);
}

pub mod text {
    use crate::localization::Translation;

    pub const MENU: Translation =
        Translation::new("Modules…", "Модули…", "Módulos…", "模块…", "मॉड्यूल…");
    pub const TITLE: Translation =
        Translation::new("Modules", "Модули", "Módulos", "模块", "मॉड्यूल");
    pub const NOT_INSTALLED: Translation = Translation::new(
        "Variation v1 is available to install.",
        "Модуль «Вариативность» v1 доступен для установки.",
        "Variación v1 está disponible para instalar.",
        "可安装“可变流程”v1。",
        "विविधता v1 इंस्टॉल करने के लिए उपलब्ध है।",
    );
    pub const INSTALLED: Translation = Translation::new(
        "Variation v1 is installed.",
        "Модуль «Вариативность» v1 установлен.",
        "Variación v1 está instalado.",
        "已安装“可变流程”v1。",
        "विविधता v1 इंस्टॉल हो गया है।",
    );
    pub const INVALID: Translation = Translation::new(
        "The file does not match the Variation v1 package.",
        "Файл не соответствует пакету «Вариативность» v1.",
        "El archivo no coincide con el paquete Variación v1.",
        "文件与“可变流程”v1 软件包不符。",
        "फ़ाइल विविधता v1 पैकेज से मेल नहीं खाती।",
    );
    pub const NO_RELEASE: Translation = Translation::new(
        "GitHub downloads are unavailable in this build.",
        "В этой сборке не задан источник загрузки с GitHub.",
        "Las descargas de GitHub no están disponibles en esta compilación.",
        "此版本未配置 GitHub 下载。",
        "इस बिल्ड में GitHub डाउनलोड उपलब्ध नहीं है।",
    );
    pub const PICK: Translation = Translation::new(
        "Install from a file…",
        "Установить из файла…",
        "Instalar desde un archivo…",
        "从文件安装…",
        "फ़ाइल से इंस्टॉल करें…",
    );
    pub const DOWNLOAD: Translation = Translation::new(
        "Download from GitHub",
        "Скачать с GitHub",
        "Descargar de GitHub",
        "从 GitHub 下载",
        "GitHub से डाउनलोड करें",
    );
    pub const DOWNLOADING: Translation = Translation::new(
        "Downloading Variation v1…",
        "Загружается модуль «Вариативность» v1…",
        "Descargando Variación v1…",
        "正在下载“可变流程”v1…",
        "विविधता v1 डाउनलोड हो रहा है…",
    );
    pub const DOWNLOAD_ERROR: Translation = Translation::new(
        "Could not install Variation v1 from GitHub. {value}",
        "Не удалось установить модуль «Вариативность» v1 с GitHub. {value}",
        "No se pudo instalar Variación v1 desde GitHub. {value}",
        "无法从 GitHub 安装“可变流程”v1。{value}",
        "GitHub से विविधता v1 इंस्टॉल नहीं हो सका। {value}",
    );
    pub const REQUIRED: Translation = Translation::new(
        "Install Variation v1 from Settings → Modules.",
        "Установите модуль «Вариативность» v1 через «Настройки → Модули».",
        "Instala Variación v1 desde Configuración → Módulos.",
        "请在“设置 → 模块”中安装“可变流程”v1。",
        "सेटिंग्स → मॉड्यूल से विविधता v1 इंस्टॉल करें।",
    );
    pub const UNKNOWN: Translation = Translation::new(
        "Unknown module “{value}”.",
        "Неизвестный модуль «{value}».",
        "Módulo desconocido «{value}».",
        "未知模块“{value}”。",
        "अज्ञात मॉड्यूल “{value}”।",
    );
    pub const FILE_MISSING: Translation = Translation::new(
        "The module file could not be found.",
        "Файл модуля не найден.",
        "No se encontró el archivo del módulo.",
        "找不到模块文件。",
        "मॉड्यूल फ़ाइल नहीं मिली।",
    );
}
