
use crate::font::glyph_rows;

#[inline(always)]
pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    0xFF00_0000 | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

#[inline(always)]
pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> u32 {
    ((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

#[inline(always)]
pub fn blend(dst: u32, src: u32) -> u32 {
    let a = src >> 24;
    if a == 255 {
        return src | 0xFF00_0000;
    }
    if a == 0 {
        return dst;
    }
    blend_raw(dst, src)
}

#[inline(always)]
fn blend_raw(dst: u32, src: u32) -> u32 {
    let a = src >> 24;
    let inv = 256 - a;
    let rb = (((src & 0x00FF00FF) * a + (dst & 0x00FF00FF) * inv) >> 8) & 0x00FF00FF;
    let g = (((src & 0x0000FF00) * a + (dst & 0x0000FF00) * inv) >> 8) & 0x0000FF00;
    0xFF00_0000 | rb | g
}

pub fn lerp_color(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |_c: u32, shift: u32| -> u32 {
        let ca = (a >> shift) & 0xFF;
        let cb = (b >> shift) & 0xFF;
        (ca as f32 + (cb as f32 - ca as f32) * t).round().clamp(0.0, 255.0) as u32
    };
    0xFF00_0000 | (ch(16, 16) << 16) | (ch(8, 8) << 8) | ch(0, 0)
}

#[derive(Clone)]
pub struct Sprite {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
}

impl Sprite {
    pub fn new(w: usize, h: usize) -> Self {
        Sprite { w, h, px: vec![0; w * h] }
    }

    pub fn from_fn(w: usize, h: usize, f: impl Fn(usize, usize) -> u32) -> Self {
        let mut px = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                px.push(f(x, y));
            }
        }
        Sprite { w, h, px }
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, c: u32) {
        if x < self.w && y < self.h {
            self.px[y * self.w + x] = c;
        }
    }

    pub fn fill_rect(&mut self, x: usize, y: usize, w: usize, h: usize, c: u32) {
        for yy in y..(y + h).min(self.h) {
            for xx in x..(x + w).min(self.w) {
                self.px[yy * self.w + xx] = c;
            }
        }
    }

    pub fn from_rgba(w: usize, h: usize, bytes: &[u8]) -> Sprite {
        let mut px = Vec::with_capacity(w * h);
        for i in 0..w * h {
            let o = i * 4;
            if o + 3 < bytes.len() {
                px.push(((bytes[o + 3] as u32) << 24)
                    | ((bytes[o] as u32) << 16)
                    | ((bytes[o + 1] as u32) << 8)
                    | bytes[o + 2] as u32);
            } else {
                px.push(0);
            }
        }
        Sprite { w, h, px }
    }

    pub fn load_ppm(path: &str) -> Result<Sprite, String> {
        let data = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        Sprite::from_ppm(&data)
    }

    pub fn from_ppm(data: &[u8]) -> Result<Sprite, String> {
        let mut i = 0usize;
        let magic = ppm_token(data, &mut i).ok_or("ppm: empty")?;
        let binary = match magic {
            b"P3" => false,
            b"P6" => true,
            _ => return Err("ppm: expected P3 or P6".into()),
        };
        let parse = |b: &[u8]| -> Result<u32, String> {
            std::str::from_utf8(b)
                .ok()
                .and_then(|s| s.parse::<u32>().ok())
                .ok_or_else(|| "ppm: bad number".to_string())
        };
        let w = parse(ppm_token(data, &mut i).ok_or("ppm: missing width")?)? as usize;
        let h = parse(ppm_token(data, &mut i).ok_or("ppm: missing height")?)? as usize;
        let maxval = parse(ppm_token(data, &mut i).ok_or("ppm: missing maxval")?)?;
        if w == 0 || h == 0 || maxval == 0 || maxval > 65535 || w.saturating_mul(h) > 16_777_216 {
            return Err("ppm: dimensions or maxval out of range".into());
        }
        let mut px = Vec::with_capacity(w * h);
        if binary {
            if i < data.len() && data[i] == b'\r' {
                i += 1;
            }
            if i < data.len() && data[i] == b'\n' {
                i += 1;
            }
            let bytes_per = if maxval > 255 { 2 } else { 1 };
            if data.len() < i + w * h * 3 * bytes_per {
                return Err("ppm: truncated raster".into());
            }
            let scale = |v: u32| -> u32 { ((v * 255 + maxval / 2) / maxval).min(255) };
            for _ in 0..w * h {
                let mut c = [0u32; 3];
                for ch in c.iter_mut() {
                    let v = if bytes_per == 2 {
                        ((data[i] as u32) << 8) | data[i + 1] as u32
                    } else {
                        data[i] as u32
                    };
                    i += bytes_per;
                    *ch = scale(v);
                }
                px.push(0xFF00_0000 | (c[0] << 16) | (c[1] << 8) | c[2]);
            }
        } else {
            let scale = |v: u32| -> u32 { ((v.min(maxval) * 255 + maxval / 2) / maxval).min(255) };
            for _ in 0..w * h {
                let mut c = [0u32; 3];
                for ch in c.iter_mut() {
                    let t = ppm_token(data, &mut i).ok_or("ppm: truncated raster")?;
                    *ch = scale(parse(t)?);
                }
                px.push(0xFF00_0000 | (c[0] << 16) | (c[1] << 8) | c[2]);
            }
        }
        Ok(Sprite { w, h, px })
    }

    pub fn flip_x(&self) -> Sprite {
        let mut out = Sprite::new(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                out.px[y * self.w + x] = self.px[y * self.w + (self.w - 1 - x)];
            }
        }
        out
    }

    #[inline]
    pub fn sample(&self, u: f32, v: f32) -> u32 {
        if self.w == 0 || self.h == 0 {
            return 0xFFFF_FFFF;
        }
        let w = self.w as f32;
        let h = self.h as f32;
        let fx = (u * w).floor();
        let fy = (v * h).floor();
        if !fx.is_finite() || !fy.is_finite() {
            return 0xFFFF_FFFF;
        }
        let x = (fx as i64).rem_euclid(self.w as i64) as usize;
        let y = (fy as i64).rem_euclid(self.h as i64) as usize;
        self.px[y * self.w + x]
    }
}

fn ppm_token<'a>(data: &'a [u8], i: &mut usize) -> Option<&'a [u8]> {
    loop {
        while *i < data.len() && data[*i].is_ascii_whitespace() {
            *i += 1;
        }
        if *i < data.len() && data[*i] == b'#' {
            while *i < data.len() && data[*i] != b'\n' {
                *i += 1;
            }
        } else {
            break;
        }
    }
    if *i >= data.len() {
        return None;
    }
    let start = *i;
    while *i < data.len() && !data[*i].is_ascii_whitespace() {
        *i += 1;
    }
    Some(&data[start..*i])
}

pub struct Framebuffer {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
}

impl Framebuffer {
    pub fn new(w: usize, h: usize) -> Self {
        Framebuffer { w, h, px: vec![0; w * h] }
    }

    #[inline]
    pub fn clear(&mut self, color: u32) {
        self.px.fill(color);
    }

    #[inline]
    pub fn set_px(&mut self, x: i32, y: i32, color: u32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize] = color | 0xFF00_0000;
        }
    }

    #[inline]
    pub fn blend_px(&mut self, x: i32, y: i32, color: u32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let idx = y as usize * self.w + x as usize;
            self.px[idx] = blend(self.px[idx], color);
        }
    }

    #[inline]
    pub fn get_px(&self, x: i32, y: i32) -> u32 {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.px[y as usize * self.w + x as usize]
        } else {
            0
        }
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = x.saturating_add(w).min(self.w as i32);
        let y1 = y.saturating_add(h).min(self.h as i32);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        let c = color | 0xFF00_0000;
        for yy in y0..y1 {
            let row = yy as usize * self.w;
            self.px[row + x0 as usize..row + x1 as usize].fill(c);
        }
    }

    pub fn fill_rect_blend(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let a = color >> 24;
        if a == 0 {
            return;
        }
        if a == 255 {
            self.fill_rect(x, y, w, h, color);
            return;
        }
        let x0 = x.max(0);
        let y0 = y.max(0);
        let x1 = x.saturating_add(w).min(self.w as i32);
        let y1 = y.saturating_add(h).min(self.h as i32);
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for yy in y0..y1 {
            let row = yy as usize * self.w;
            for xx in x0..x1 {
                let idx = row + xx as usize;
                self.px[idx] = blend_raw(self.px[idx], color);
            }
        }
    }

    pub fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, color: u32) {
        if r <= 0.0 {
            return;
        }
        let a = color >> 24;
        if a == 0 {
            return;
        }
        let y0 = (cy - r).floor() as i32;
        let y1 = (cy + r).ceil() as i32;
        for yy in y0..=y1 {
            let dy = yy as f32 + 0.5 - cy;
            let rem = r * r - dy * dy;
            if rem < 0.0 {
                continue;
            }
            let dx = rem.sqrt();
            let xa = ((cx - dx - 0.5).ceil()) as i32;
            let xb = ((cx + dx - 0.5).floor()) as i32;
            if xa <= xb {
                if a == 255 {
                    self.fill_rect(xa, yy, xb - xa + 1, 1, color);
                } else {
                    self.fill_rect_blend(xa, yy, xb - xa + 1, 1, color);
                }
            }
        }
    }

    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: u32) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut x = x0;
        let mut y = y0;
        loop {
            self.set_px(x, y, color);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    pub fn blit(&mut self, spr: &Sprite, x: i32, y: i32) {
        let sx0 = (-x).max(0);
        let sy0 = (-y).max(0);
        let sx1 = (self.w as i32 - x).min(spr.w as i32);
        let sy1 = (self.h as i32 - y).min(spr.h as i32);
        if sx0 >= sx1 || sy0 >= sy1 {
            return;
        }
        for sy in sy0..sy1 {
            let dy = (y + sy) as usize;
            let dst_row = dy * self.w + (x + sx0) as usize;
            let src_row = sy as usize * spr.w;
            for sx in sx0..sx1 {
                let c = spr.px[src_row + sx as usize];
                let a = c >> 24;
                if a == 0 {
                    continue;
                }
                let dst = &mut self.px[dst_row + (sx - sx0) as usize];
                *dst = if a == 255 { c | 0xFF00_0000 } else { blend_raw(*dst, c) };
            }
        }
    }

    pub fn draw_text(&mut self, x: i32, y: i32, scale: i32, text: &str, color: u32) {
        let scale = scale.max(1);
        let a = color >> 24;
        if a == 0 {
            return;
        }
        let mut cx = x;
        let mut cy = y;
        for ch in text.chars() {
            if ch == '\n' {
                cx = x;
                cy += 8 * scale;
                continue;
            }
            let rows = glyph_rows(ch);
            for (row, bits) in rows.iter().enumerate() {
                for col in 0..5 {
                    if bits & (1 << (4 - col)) != 0 {
                        let px = cx + col * scale;
                        let py = cy + row as i32 * scale;
                        if a == 255 {
                            self.fill_rect(px, py, scale, scale, color);
                        } else {
                            self.fill_rect_blend(px, py, scale, scale, color);
                        }
                    }
                }
            }
            cx += 6 * scale;
        }
    }

    pub fn text_width(text: &str, scale: i32) -> i32 {
        text.chars().count() as i32 * 6 * scale.max(1)
    }

    pub fn draw_text_font(&mut self, font: &crate::font::Font, x: i32, y: i32, scale: i32, text: &str, color: u32) {
        let scale = scale.max(1);
        let a = color >> 24;
        if a == 0 || font.width == 0 || font.height == 0 {
            return;
        }
        let adv = (font.width as i32 + 1) * scale;
        let line_h = (font.height as i32 + 1) * scale;
        let mut cx = x;
        let mut cy = y;
        for ch in text.chars() {
            if ch == '\n' {
                cx = x;
                cy += line_h;
                continue;
            }
            if let Some(rows) = font.glyph(ch) {
                for (row, bits) in rows.iter().enumerate() {
                    for col in 0..font.width {
                        if (bits >> (font.width - 1 - col)) & 1 != 0 {
                            let px = cx + col as i32 * scale;
                            let py = cy + row as i32 * scale;
                            if a == 255 {
                                self.fill_rect(px, py, scale, scale, color);
                            } else {
                                self.fill_rect_blend(px, py, scale, scale, color);
                            }
                        }
                    }
                }
            }
            cx += adv;
        }
    }

    pub fn thick_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, width: i32, color: u32) {
        let w = width.max(1);
        let hw = w / 2;
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut x = x0;
        let mut y = y0;
        loop {
            self.fill_rect(x - hw, y - hw, w, w, color);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    pub fn stroke_circle(&mut self, cx: i32, cy: i32, r: i32, color: u32) {
        if r <= 0 {
            self.set_px(cx, cy, color);
            return;
        }
        let mut x = r;
        let mut y = 0;
        let mut err = 1 - r;
        while x >= y {
            for &(px, py) in &[
                (cx + x, cy + y),
                (cx + y, cy + x),
                (cx - y, cy + x),
                (cx - x, cy + y),
                (cx - x, cy - y),
                (cx - y, cy - x),
                (cx + y, cy - x),
                (cx + x, cy - y),
            ] {
                self.set_px(px, py, color);
            }
            y += 1;
            if err < 0 {
                err += 2 * y + 1;
            } else {
                x -= 1;
                err += 2 * (y - x) + 1;
            }
        }
    }

    pub fn fill_circle_aa(&mut self, cx: f32, cy: f32, r: f32, color: u32) {
        if r <= 0.0 || (color >> 24) == 0 {
            return;
        }
        let x0 = (cx - r - 1.0).floor().max(0.0) as i32;
        let x1 = (cx + r + 1.0).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (cy - r - 1.0).floor().max(0.0) as i32;
        let y1 = (cy + r + 1.0).ceil().min(self.h as f32 - 1.0) as i32;
        if x0 > x1 || y0 > y1 {
            return;
        }
        let a0 = (color >> 24) as f32;
        let rgb_part = color & 0x00FF_FFFF;
        for yy in y0..=y1 {
            let dy = yy as f32 + 0.5 - cy;
            let row = yy as usize * self.w;
            for xx in x0..=x1 {
                let dx = xx as f32 + 0.5 - cx;
                let d = (dx * dx + dy * dy).sqrt();
                let cov = (r - d + 0.5).clamp(0.0, 1.0);
                if cov <= 0.0 {
                    continue;
                }
                let a = (a0 * cov).round().clamp(0.0, 255.0) as u32;
                if a == 0 {
                    continue;
                }
                let c = (a << 24) | rgb_part;
                let dst = &mut self.px[row + xx as usize];
                *dst = if a == 255 { c } else { blend_raw(*dst, c) };
            }
        }
    }

    pub fn fill_ellipse_blend(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, color: u32) {
        if rx <= 0.0 || ry <= 0.0 || (color >> 24) == 0 {
            return;
        }
        let x0 = (cx - rx - 1.0).floor().max(0.0) as i32;
        let x1 = (cx + rx + 1.0).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (cy - ry - 1.0).floor().max(0.0) as i32;
        let y1 = (cy + ry + 1.0).ceil().min(self.h as f32 - 1.0) as i32;
        if x0 > x1 || y0 > y1 {
            return;
        }
        let a0 = (color >> 24) as f32;
        let rgb_part = color & 0x00FF_FFFF;
        let min_r = rx.min(ry);
        for yy in y0..=y1 {
            let ny = (yy as f32 + 0.5 - cy) / ry;
            let row = yy as usize * self.w;
            for xx in x0..=x1 {
                let nx = (xx as f32 + 0.5 - cx) / rx;
                let d = (nx * nx + ny * ny).sqrt();
                let cov = ((1.0 - d) * min_r + 0.5).clamp(0.0, 1.0);
                if cov <= 0.0 {
                    continue;
                }
                let a = (a0 * cov).round().clamp(0.0, 255.0) as u32;
                if a == 0 {
                    continue;
                }
                let c = (a << 24) | rgb_part;
                let dst = &mut self.px[row + xx as usize];
                *dst = if a == 255 { c } else { blend_raw(*dst, c) };
            }
        }
    }

    pub fn fill_triangle(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, x2: f32, y2: f32, color: u32) {
        let c = color | 0xFF00_0000;
        let area = (x1 - x0) * (y2 - y0) - (y1 - y0) * (x2 - x0);
        if !area.is_finite() || area.abs() < 1e-6 {
            return;
        }
        let min_x = x0.min(x1).min(x2).floor().max(0.0).min(self.w as f32);
        let max_x = x0.max(x1).max(x2).ceil().max(0.0).min(self.w as f32);
        let min_y = y0.min(y1).min(y2).floor().max(0.0).min(self.h as f32);
        let max_y = y0.max(y1).max(y2).ceil().max(0.0).min(self.h as f32);
        if min_x >= max_x || min_y >= max_y {
            return;
        }
        let sign = if area > 0.0 { 1.0 } else { -1.0 };
        let edge = |ax: f32, ay: f32, bx: f32, by: f32, px: f32, py: f32| -> f32 {
            ((bx - ax) * (py - ay) - (by - ay) * (px - ax)) * sign
        };
        let iy0 = min_y as i32;
        let iy1 = max_y as i32;
        let ix0 = min_x as i32;
        let ix1 = max_x as i32;
        let w = self.w;
        for py in iy0..iy1 {
            let fy = py as f32 + 0.5;
            for px in ix0..ix1 {
                let fx = px as f32 + 0.5;
                if edge(x0, y0, x1, y1, fx, fy) >= 0.0
                    && edge(x1, y1, x2, y2, fx, fy) >= 0.0
                    && edge(x2, y2, x0, y0, fx, fy) >= 0.0
                {
                    self.px[py as usize * w + px as usize] = c;
                }
            }
        }
    }
}
