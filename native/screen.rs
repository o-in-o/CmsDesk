use crate::{
    language::Result,
    localization::text,
    vm::Argument,
    win::{Handle, Rect},
};

pub struct Frame {
    area: Rect,
    pixels: Vec<u32>,
}
const MAX_PIXELS: usize = 32 * 1024 * 1024;
fn dimensions(area: Rect) -> Result<(usize, usize)> {
    let w = area.width();
    let h = area.height();
    if w <= 0 || h <= 0 || (i64::from(w) * i64::from(h)) > MAX_PIXELS as i64 {
        return Err(text::SCREENSHOT_SIZE.get().into());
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
            return Err(text::SCREENSHOT_BOUNDS.get().into());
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
}

mod bmp;
mod capture;
mod command;
use capture::capture_pixels;
