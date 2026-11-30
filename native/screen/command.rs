use super::Frame;
use crate::{
    language::{MAX_ARRAY, Result, Value, flag},
    localization::text,
    vm::{Argument, Control, Effect},
    win,
};
use std::{fs, path::Path};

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

impl Frame {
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
                return Err(text::COLOR_MODE.get().into());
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
                    return Err(text::STOPPED.get().into());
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
                return Err(text::PIXEL_BOUNDS.get().into());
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
                _ => return Err(text::SCREENSHOT_FORMAT.get().into()),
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
                    return Err(text::SCREENSHOT_NAME.get().into());
                }
                let dir = directory.join("screens");
                fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                for i in 0u32.. {
                    if control.stopped() {
                        return Err(text::STOPPED.get().into());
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
            return Err(text::MATCH_ACCURACY.get().into());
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
                return Err(text::STOPPED.get().into());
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
                        needle.as_ref().ok_or(text::SCREEN_COMMAND.get())?,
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
                        return Err(text::TOO_MANY_MATCHES.get().into());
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
}
