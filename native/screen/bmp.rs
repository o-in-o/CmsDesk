use super::{Frame, MAX_PIXELS, dimensions, rgb};
use crate::{language::Result, localization::text, win::Rect};
use std::{fs, path::Path};

impl Frame {
    pub fn load_bmp(path: &Path) -> Result<Self> {
        use std::io::Read;
        let mut b = Vec::new();
        fs::File::open(path)
            .and_then(|f| f.take((MAX_PIXELS * 4 + 4096) as u64).read_to_end(&mut b))
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if b.get(..2) != Some(b"BM") || b.len() < 54 {
            return Err(text::EXPECTED_BMP.get().into());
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
            return Err(text::BMP_FORMAT.get().into());
        }
        let area = Rect {
            right: w,
            bottom: h.checked_abs().ok_or(text::BMP_HEIGHT.get())?,
            ..Rect::default()
        };
        let (w, height) = dimensions(area)?;
        let px = (bits / 8) as usize;
        let stride = (w * px + 3) & !3;
        if start
            .checked_add(stride * height)
            .is_none_or(|end| end > b.len())
        {
            return Err(text::BMP_TRUNCATED.get().into());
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
