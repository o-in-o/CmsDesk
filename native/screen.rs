use crate::{
    language::{MAX_ARRAY, Result, Value, flag},
    vm::{Argument, Control, Effect},
    win::{self, Handle, Rect},
};
use std::{fs, path::Path, ptr};

pub struct Frame {
    area: Rect,
    pixels: Vec<u32>,
}
const MAX_PIXELS: usize = 32 * 1024 * 1024;
fn dimensions(area: Rect) -> Result<(usize, usize)> {
    let w = area.width();
    let h = area.height();
    if w <= 0 || h <= 0 || (i64::from(w) * i64::from(h)) > MAX_PIXELS as i64 {
        return Err("Недопустимый размер снимка.".into());
    }
    Ok((w as usize, h as usize))
}
fn rgb(color: u32) -> u32 {
    (color >> 16) & 255 | color & 0xff00 | (color & 255) << 16
}
impl Frame {
    pub fn new(area: Rect) -> Result<Self> {
        let (w, h) = dimensions(area)?;
        Ok(Self {
            area,
            pixels: vec![0; w * h],
        })
    }
    pub fn area(&self) -> Rect {
        self.area
    }
    fn region(&self, args: &[Argument]) -> Result<Rect> {
        let integer = |i: usize| args[i].value()?.integer();
        let (x, y, x2, y2) = (integer(0)?, integer(1)?, integer(2)?, integer(3)?);
        if y < self.area.top
            || x < self.area.left
            || y2 >= self.area.bottom
            || x2 >= self.area.right
            || x2 < x
            || y2 < y
        {
            return Err("Область выходит за границы снимка.".into());
        }
        Ok(Rect {
            left: x,
            top: y,
            right: x2 + 1,
            bottom: y2 + 1,
        })
    }
    fn offset(&self, x: i32, y: i32) -> usize {
        (y - self.area.top) as usize * self.area.width() as usize + (x - self.area.left) as usize
    }
    pub fn capture(&mut self, hwnd: Handle, args: &[Argument]) -> Result<()> {
        let region = if args.is_empty() {
            self.area
        } else {
            self.region(args)?
        };
        if region == self.area {
            capture_pixels(hwnd, region, &mut self.pixels)?;
            self.pixels.iter_mut().for_each(|p| *p = rgb(*p));
            return Ok(());
        }
        let input = if hwnd == 0 { region } else { self.area };
        let (w, h) = dimensions(input)?;
        let mut pixels = vec![0; w * h];
        capture_pixels(hwnd, input, &mut pixels)?;
        for y in region.top..region.bottom {
            let src = (y - input.top) as usize * input.width() as usize
                + (region.left - input.left) as usize;
            let dst = self.offset(region.left, y);
            let n = region.width() as usize;
            for (delta, &p) in pixels[src..src + n].iter().enumerate() {
                self.pixels[dst + delta] = rgb(p);
            }
        }
        Ok(())
    }
    pub fn command(
        &mut self,
        name: &str,
        args: &[Argument],
        directory: &Path,
        control: &Control,
    ) -> Result<Effect> {
        let val = |i: usize| args[i].value();
        let get = |i| Ok::<_, String>(f64::from(val(i)?.integer()?));
        if name == "COLORMODE" {
            let mode = val(0)?.integer()?;
            if !(0..=8).contains(&mode) {
                return Err("Режим цвета должен быть от 0 до 8.".into());
            }
            if mode == 0 {
                return Ok(Effect::default());
            }
            let area = if args.len() == 1 {
                self.area
            } else {
                self.region(&args[1..])?
            };
            for y in area.top..area.bottom {
                if control.stopped() {
                    return Err("Остановлено.".into());
                }
                let i = self.offset(area.left, y);
                for p in &mut self.pixels[i..i + area.width() as usize] {
                    if mode <= 7 {
                        let channel = (0xffu32 << mode) & 255;
                        let mask = channel * 0x010101;
                        *p &= mask;
                    } else {
                        let l = (*p & 255) + (*p >> 8 & 255) + (*p >> 16 & 255);
                        *p = if l >= 384 { 0xffffff } else { 0 };
                    }
                }
            }
            return Ok(Effect::default());
        }
        if name == "PXL" {
            let (x, y) = (get(0)? as i32, get(1)? as i32);
            if x < self.area.left
                || x >= self.area.right
                || y < self.area.top
                || y >= self.area.bottom
            {
                return Err("Пиксель за пределами снимка.".into());
            }
            return Ok(Effect::value(Value::Number(f64::from(
                self.pixels[self.offset(x, y)],
            ))));
        }
        let scan = name.starts_with("SCAN");
        let start = usize::from(scan);
        let area = if name == "SCREENSHOT" {
            self.area
        } else {
            self.region(&args[start..])?
        };
        if name.starts_with("SCREENSHOT") {
            let arg = if name == "SCREENSHOT" { 0 } else { 4 };
            let prefix = if args.len() > arg {
                val(arg)?.to_string()
            } else {
                "shot".into()
            };
            let format = if args.len() > arg + 1 {
                val(arg + 1)?.integer()?
            } else {
                0
            };
            let bytes = self.bmp(area)?;
            let jpeg = match format {
                0 => false,
                1 => true,
                _ => return Err("Формат снимка должен быть 0 (BMP) или 1 (JPEG).".into()),
            };
            let save = |path: &Path| {
                if jpeg {
                    crate::image::save_jpeg(path, &bytes)
                } else {
                    win::save_file(path, &bytes)
                }
            };
            if name == "SCREENSHOTFIX" {
                save(&directory.join(prefix))?;
            } else {
                if prefix.contains(['\\', '/', ':', '*', '?', '<', '>', '|', '"']) {
                    return Err("Недопустимое имя снимка.".into());
                }
                let dir = directory.join("screens");
                fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                for i in 0u32.. {
                    if control.stopped() {
                        return Err("Остановлено.".into());
                    }
                    let path = dir.join(format!(
                        "{prefix}{i:04}.{}",
                        if jpeg { "jpg" } else { "bmp" }
                    ));
                    match fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(&path)
                    {
                        Ok(file) => {
                            drop(file);
                            if let Err(e) = save(&path) {
                                let _ = fs::remove_file(path);
                                return Err(e);
                            }
                            break;
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
                        Err(e) => return Err(e.to_string()),
                    }
                }
            }
            return Ok(Effect::default());
        }
        let color = if matches!(name, "SCANPXL" | "PXLCOUNT" | "PXLREPLACE") {
            val(start + 4)?.integer()?
        } else {
            0
        };
        let replacement = if name == "PXLREPLACE" {
            val(5)?.integer()? as u32 & 0xffffff
        } else {
            0
        };
        let needle = if matches!(name, "SCANPICTURE" | "IF_PICTURE_IN") {
            Some(Self::load_bmp(
                &directory.join(val(start + 4)?.to_string()),
            )?)
        } else {
            None
        };
        let bg = if needle.is_some() && args.len() > start + 5 {
            val(start + 5)?.integer()? as u32
        } else {
            u32::MAX
        };
        let percent = if needle.is_some() && args.len() > start + 6 {
            val(start + 6)?.integer()?
        } else {
            100
        };
        if !(1..=100).contains(&percent) {
            return Err("Точность должна быть от 1 до 100.".into());
        }
        let budget = needle.as_ref().map_or(0, |f| {
            f.pixels.iter().filter(|&&p| p != bg).count() * (100 - percent) as usize / 100
        });
        let colors = if name == "IF_PIXEL_IN" {
            args[4..]
                .iter()
                .map(|a| Ok(a.value()?.integer()? as u32))
                .collect::<Result<Vec<_>>>()?
        } else {
            vec![]
        };
        let mut hits = Vec::new();
        let mut result = 0u32;
        let mut crc = u32::MAX;
        let last_x = area.right - needle.as_ref().map_or(1, |f| f.area.width());
        let last_y = area.bottom - needle.as_ref().map_or(1, |f| f.area.height());
        for y in area.top..=last_y {
            if control.stopped() {
                return Err("Остановлено.".into());
            }
            for x in area.left..=last_x {
                let i = self.offset(x, y);
                let pixel = self.pixels[i];
                let hit = match name {
                    "PXLCOUNT" => {
                        result += u32::from(pixel == color as u32);
                        continue;
                    }
                    "PXLXOR" => {
                        result ^= pixel;
                        continue;
                    }
                    "PXLCRC" => {
                        for b in pixel.to_le_bytes().into_iter().take(3) {
                            crc = crc >> 8 ^ CRC_TABLE[((crc ^ u32::from(b)) & 255) as usize];
                        }
                        continue;
                    }
                    "PXLREPLACE" => {
                        if pixel == color as u32 || color == -1 {
                            self.pixels[i] = replacement;
                        }
                        continue;
                    }
                    "IF_PIXEL_IN" => colors.contains(&pixel),
                    "SCANPXL" => pixel == color as u32,
                    _ => self.matches(
                        x,
                        y,
                        needle.as_ref().ok_or("Неизвестная экранная команда.")?,
                        bg,
                        budget,
                        control,
                    ),
                };
                if hit {
                    if !scan {
                        return Ok(Effect {
                            value: flag(true),
                            matched: Some((x, y)),
                            ..Effect::default()
                        });
                    }
                    if hits.len() + 2 > MAX_ARRAY {
                        return Err("Слишком много совпадений.".into());
                    }
                    hits.push(Value::Number(f64::from(x)));
                    hits.push(Value::Number(f64::from(y)));
                }
            }
        }
        if scan {
            Ok(Effect {
                array: Some((args[0].slot()?, hits)),
                ..Effect::default()
            })
        } else {
            Ok(Effect::value(Value::Number(f64::from(
                if name == "PXLCRC" { !crc } else { result },
            ))))
        }
    }
    fn matches(
        &self,
        x: i32,
        y: i32,
        image: &Self,
        background: u32,
        mut budget: usize,
        control: &Control,
    ) -> bool {
        let w = image.area.width() as usize;
        for (dy, row) in image.pixels.chunks_exact(w).enumerate() {
            if dy % 16 == 0 && control.stopped() {
                return false;
            }
            let offset = self.offset(x, y + dy as i32);
            for (&want, &actual) in row.iter().zip(&self.pixels[offset..offset + w]) {
                if want != background && want != actual {
                    if budget == 0 {
                        return false;
                    }
                    budget -= 1;
                }
            }
        }
        true
    }
    pub fn load_bmp(path: &Path) -> Result<Self> {
        use std::io::Read;
        let mut b = Vec::new();
        fs::File::open(path)
            .and_then(|f| f.take((MAX_PIXELS * 4 + 4096) as u64).read_to_end(&mut b))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if b.get(..2) != Some(b"BM") || b.len() < 54 {
            return Err("Ожидалось изображение BMP.".into());
        }
        let word = |i| u16::from_le_bytes(b[i..i + 2].try_into().unwrap());
        let dword = |i| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
        let start = dword(10) as usize;
        let w = dword(18) as i32;
        let h = dword(22) as i32;
        let bits = word(28);
        if dword(14) < 40
            || start < 54
            || word(26) != 1
            || !matches!(bits, 24 | 32)
            || dword(30) != 0
        {
            return Err("Нужен несжатый BMP 24 или 32 бита.".into());
        }
        let area = Rect {
            right: w,
            bottom: h.checked_abs().ok_or("Некорректная высота BMP.")?,
            ..Rect::default()
        };
        let (w, height) = dimensions(area)?;
        let px = (bits / 8) as usize;
        let stride = (w * px + 3) & !3;
        if start
            .checked_add(stride * height)
            .is_none_or(|end| end > b.len())
        {
            return Err("BMP обрезан.".into());
        }
        let mut frame = Self::new(area)?;
        for y in 0..height {
            let row = if h < 0 { y } else { height - 1 - y };
            for x in 0..w {
                let i = start + row * stride + x * px;
                frame.pixels[y * w + x] =
                    u32::from(b[i + 2]) | u32::from(b[i + 1]) << 8 | u32::from(b[i]) << 16;
            }
        }
        Ok(frame)
    }
    pub fn bmp(&self, area: Rect) -> Result<Vec<u8>> {
        let (w, h) = dimensions(area)?;
        let stride = (w * 3 + 3) & !3;
        let len = stride * h;
        let mut b = vec![0; 54 + len];
        b[..2].copy_from_slice(b"BM");
        b[2..6].copy_from_slice(&((54 + len) as u32).to_le_bytes());
        b[10..14].copy_from_slice(&54u32.to_le_bytes());
        b[14..18].copy_from_slice(&40u32.to_le_bytes());
        b[18..22].copy_from_slice(&(w as u32).to_le_bytes());
        b[22..26].copy_from_slice(&(h as u32).to_le_bytes());
        b[26] = 1;
        b[28] = 24;
        b[34..38].copy_from_slice(&(len as u32).to_le_bytes());
        for y in 0..h {
            let offset = self.offset(area.left, area.bottom - 1 - y as i32);
            for (x, &p) in self.pixels[offset..offset + w].iter().enumerate() {
                let i = 54 + y * stride + x * 3;
                b[i..i + 3].copy_from_slice(&rgb(p).to_le_bytes()[..3]);
            }
        }
        Ok(b)
    }
}
const CRC_TABLE: [u32; 256] = {
    let mut t = [0; 256];
    let mut i = 0;
    while i < 256 {
        let mut c = i as u32;
        let mut j = 0;
        while j < 8 {
            c = if c & 1 != 0 {
                (c >> 1) ^ 0xedb88320
            } else {
                c >> 1
            };
            j += 1;
        }
        t[i] = c;
        i += 1;
    }
    t
};
struct Dc(Handle);
impl Drop for Dc {
    fn drop(&mut self) {
        unsafe {
            win::DeleteDC(self.0);
        }
    }
}
struct Display(Handle, Handle);
impl Drop for Display {
    fn drop(&mut self) {
        unsafe {
            win::ReleaseDC(self.0, self.1);
        }
    }
}
struct Bitmap(Handle);
impl Drop for Bitmap {
    fn drop(&mut self) {
        unsafe {
            win::DeleteObject(self.0);
        }
    }
}
fn capture_pixels(hwnd: Handle, area: Rect, pixels: &mut [u32]) -> Result<()> {
    let (w, h) = dimensions(area)?;
    if pixels.len() != w * h {
        return Err("Недопустимый размер буфера GDI.".into());
    }
    let display = Display(0, unsafe { win::GetDC(0) });
    win::require(display.1 != 0, "GetDC")?;
    let dc = Dc(unsafe { win::CreateCompatibleDC(display.1) });
    win::require(dc.0 != 0, "CreateCompatibleDC")?;
    let bmp = Bitmap(unsafe { win::CreateCompatibleBitmap(display.1, w as i32, h as i32) });
    win::require(bmp.0 != 0, "CreateCompatibleBitmap")?;
    let previous = unsafe { win::SelectObject(dc.0, bmp.0) };
    win::require(previous != 0 && previous != -1, "SelectObject")?;
    let ok = unsafe {
        let ok = if hwnd == 0 {
            win::BitBlt(
                dc.0, 0, 0, w as i32, h as i32, display.1, area.left, area.top, 0x40cc0020,
            )
        } else {
            win::PrintWindow(hwnd, dc.0, 1)
        };
        win::SelectObject(dc.0, previous);
        ok
    };
    win::require(ok != 0, if hwnd == 0 { "BitBlt" } else { "PrintWindow" })?;
    let mut info = win::BitmapInfo {
        size: 40,
        width: w as i32,
        height: -(h as i32),
        planes: 1,
        bits: 32,
        ..win::BitmapInfo::default()
    };
    let count = unsafe {
        win::GetDIBits(
            dc.0,
            bmp.0,
            0,
            h as u32,
            pixels.as_mut_ptr().cast(),
            ptr::addr_of_mut!(info),
            0,
        )
    };
    win::require(count == h as i32, "GetDIBits")?;
    Ok(())
}
