pub const W: usize = 960;
pub const H: usize = 600;
pub const SS: usize = 2;
pub const RW: usize = W * SS;
pub const RH: usize = H * SS;
pub type Color = u32;
pub const INK: Color = 0x09131f;
pub const WHITE: Color = 0xe6f4f3;
pub const MUTED: Color = 0x829eaa;
pub const AQUA: Color = 0x54e2d0;
pub const GOLD: Color = 0xffbd66;
pub fn rgb(r: u32, g: u32, b: u32) -> Color {
    (r << 16) | (g << 8) | b
}
pub fn shade(c: Color, k: f32) -> Color {
    rgb(
        (((c >> 16) & 255) as f32 * k).clamp(0., 255.) as u32,
        (((c >> 8) & 255) as f32 * k).clamp(0., 255.) as u32,
        ((c & 255) as f32 * k).clamp(0., 255.) as u32,
    )
}
pub struct Canvas {
    pub pixels: Vec<u32>,
    background: Vec<u32>,
}
impl Canvas {
    pub fn new() -> Self {
        Self {
            pixels: vec![0; RW * RH],
            background: Vec::new(),
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Color) {
        let k = SS as i32;
        let x0 = (x * k).clamp(0, RW as i32) as usize;
        let x1 = ((x + w) * k).clamp(0, RW as i32) as usize;
        if x1 <= x0 {
            return;
        }
        for yy in (y * k).max(0)..((y + h) * k).min(RH as i32) {
            self.pixels[yy as usize * RW + x0..yy as usize * RW + x1].fill(c);
        }
    }

    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), c: Color) {
        let (mut x, mut y) = (
            (a.0 * SS as f32).round() as i32,
            (a.1 * SS as f32).round() as i32,
        );
        let (tx, ty) = (
            (b.0 * SS as f32).round() as i32,
            (b.1 * SS as f32).round() as i32,
        );
        let dx = (tx - x).abs();
        let sx = if x < tx { 1 } else { -1 };
        let dy = -(ty - y).abs();
        let sy = if y < ty { 1 } else { -1 };
        let mut e = dx + dy;
        loop {
            if x >= 0 && y >= 0 && x < RW as i32 && y < RH as i32 {
                self.pixels[y as usize * RW + x as usize] = c;
            }
            if x == tx && y == ty {
                break;
            }
            let e2 = 2 * e;
            if e2 >= dy {
                e += dy;
                x += sx;
            }
            if e2 <= dx {
                e += dx;
                y += sy;
            }
        }
    }
    pub fn poly(&mut self, p: &[(f32, f32)], c: Color) {
        if p.len() < 3 {
            return;
        }
        let p: Vec<_> = p
            .iter()
            .map(|&(x, y)| (x * SS as f32, y * SS as f32))
            .collect();
        let min = p.iter().map(|q| q.1 as i32).min().unwrap().max(0);
        let max = p
            .iter()
            .map(|q| q.1 as i32)
            .max()
            .unwrap()
            .min(RH as i32 - 1);
        for y in min..=max {
            let fy = y as f32 + 0.5;
            let mut xs = [0.0f32; 12];
            let mut n = 0;
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                if (a.1 <= fy && b.1 > fy) || (b.1 <= fy && a.1 > fy) {
                    xs[n] = a.0 + (fy - a.1) * (b.0 - a.0) / (b.1 - a.1);
                    n += 1;
                }
            }
            if n >= 2 {
                let l = xs[..n]
                    .iter()
                    .copied()
                    .fold(f32::INFINITY, f32::min)
                    .ceil()
                    .max(0.) as usize;
                let r = (xs[..n]
                    .iter()
                    .copied()
                    .fold(f32::NEG_INFINITY, f32::max)
                    .floor() as i32
                    + 1)
                .clamp(0, RW as i32) as usize;
                if r > l && l < RW {
                    let col = shade(
                        c,
                        1.08 - 0.16 * (y - min) as f32 / (max - min).max(1) as f32,
                    );
                    self.pixels[y as usize * RW + l..y as usize * RW + r].fill(col);
                }
            }
        }
    }

    pub fn outline(&mut self, p: &[(f32, f32)], c: Color) {
        for i in 0..p.len() {
            self.line(p[i], p[(i + 1) % p.len()], c);
        }
    }
    fn blend_pixel(&mut self, x: i32, y: i32, c: Color, a: f32) {
        if x < 0 || y < 0 || x >= RW as i32 || y >= RH as i32 || a <= 0. {
            return;
        }
        let p = &mut self.pixels[y as usize * RW + x as usize];
        let mix = |shift: u32| -> u32 {
            let old = ((*p >> shift) & 255) as f32;
            let new = ((c >> shift) & 255) as f32;
            (old + (new - old) * a.clamp(0., 1.)) as u32
        };
        *p = rgb(mix(16), mix(8), mix(0));
    }
    pub fn blend(&mut self, x: i32, y: i32, c: Color, a: f32) {
        for j in 0..SS as i32 {
            for i in 0..SS as i32 {
                self.blend_pixel(x * SS as i32 + i, y * SS as i32 + j, c, a);
            }
        }
    }
    pub fn poly_alpha(&mut self, pts: &[(f32, f32)], col: Color, alpha: f32) {
        if pts.len() < 3 {
            return;
        }
        let p: Vec<_> = pts
            .iter()
            .map(|&(x, y)| (x * SS as f32, y * SS as f32))
            .collect();
        let lo = p.iter().map(|q| q.1 as i32).min().unwrap().max(0);
        let hi = p
            .iter()
            .map(|q| q.1 as i32)
            .max()
            .unwrap()
            .min(RH as i32 - 1);
        for y in lo..=hi {
            let fy = y as f32 + 0.5;
            let mut left = f32::INFINITY;
            let mut right = f32::NEG_INFINITY;
            for i in 0..p.len() {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                if (a.1 <= fy && b.1 > fy) || (b.1 <= fy && a.1 > fy) {
                    let x = a.0 + (fy - a.1) * (b.0 - a.0) / (b.1 - a.1);
                    left = left.min(x);
                    right = right.max(x);
                }
            }
            if left.is_finite() {
                for x in (left.ceil() as i32).max(0)..=(right.floor() as i32).min(RW as i32 - 1) {
                    self.blend_pixel(x, y, col, alpha);
                }
            }
        }
    }
    pub fn veil(&mut self, col: Color, alpha: f32) {
        for p in &mut self.pixels {
            let mix = |shift: u32| -> u32 {
                let a = ((*p >> shift) & 255) as f32;
                let b = ((col >> shift) & 255) as f32;
                (a + (b - a) * alpha.clamp(0., 1.)) as u32
            };
            *p = rgb(mix(16), mix(8), mix(0));
        }
    }
    /// Soft elliptical light or shadow in screen space.
    pub fn glow(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, col: Color, alpha: f32) {
        if rx <= 0. || ry <= 0. {
            return;
        }
        let x0 = (cx - rx).floor().max(0.) as i32;
        let x1 = (cx + rx).ceil().min(W as f32 - 1.) as i32;
        let y0 = (cy - ry).floor().max(0.) as i32;
        let y1 = (cy + ry).ceil().min(H as f32 - 1.) as i32;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = ((x as f32 - cx) / rx).powi(2) + ((y as f32 - cy) / ry).powi(2);
                if d < 1. {
                    self.blend(x, y, col, alpha * (1. - d).powi(2));
                }
            }
        }
    }
    fn mask(
        &mut self,
        data: &[u8],
        sw: usize,
        sh: usize,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        c: Color,
    ) {
        let val = |u: usize, v: usize| -> f32 { data[v * sw + u] as f32 / 15. };
        for yy in 0..h * SS as i32 {
            for xx in 0..w * SS as i32 {
                let u = ((xx as f32 + 0.5) * sw as f32 / (w * SS as i32) as f32 - 0.5)
                    .clamp(0., (sw - 1) as f32);
                let v = ((yy as f32 + 0.5) * sh as f32 / (h * SS as i32) as f32 - 0.5)
                    .clamp(0., (sh - 1) as f32);
                let (i, j) = (u as usize, v as usize);
                let (fu, fv) = (u - i as f32, v - j as f32);
                let (i1, j1) = ((i + 1).min(sw - 1), (j + 1).min(sh - 1));
                let a = (val(i, j) * (1. - fu) + val(i1, j) * fu) * (1. - fv)
                    + (val(i, j1) * (1. - fu) + val(i1, j1) * fu) * fv;
                self.blend_pixel(x * SS as i32 + xx, y * SS as i32 + yy, c, a);
            }
        }
    }
    pub fn text(&mut self, s: &str, x: i32, y: i32, scale: i32, c: Color) {
        let mut xx = x;
        for ch in s.to_uppercase().chars() {
            if (' '..='Z').contains(&ch) {
                self.mask(
                    crate::font::glyph(ch as usize - 32),
                    48,
                    72,
                    xx,
                    y,
                    scale * 6,
                    scale * 9,
                    c,
                );
            }
            xx += 6 * scale;
        }
    }
    pub fn logo(&mut self, x: i32, y: i32, c: Color) {
        self.mask(crate::font::logo(), 640, 144, x, y, 320, 72, c);
    }
    pub fn orbits(&mut self, cx: f32, cy: f32, t: f32) {
        use std::f32::consts::TAU;
        for ring in 0..3 {
            let rx = 145. + ring as f32 * 32.;
            let ry = 110. + ring as f32 * 24.;
            for i in 0..120 {
                if (i + ring * 3) % 11 == 0 {
                    continue;
                }
                let a = TAU * i as f32 / 120.;
                let b = TAU * (i + 1) as f32 / 120.;
                self.line(
                    (cx + rx * a.cos(), cy + ry * a.sin()),
                    (cx + rx * b.cos(), cy + ry * b.sin()),
                    0x23434b,
                );
            }
        }
        let a = t * 0.25;
        self.rect(
            (cx + 209. * a.cos()) as i32,
            (cy + 158. * a.sin()) as i32,
            4,
            4,
            AQUA,
        );
    }
    pub fn bg(&mut self, t: f32) {
        if self.background.is_empty() {
            self.background = vec![0; RW * RH];
            for y in 0..RH {
                let f = y as f32 / RH as f32;
                for x in 0..RW {
                    let dx = (x as f32 / RW as f32 - 0.72) / 0.42;
                    let dy = (y as f32 / RH as f32 - 0.46) / 0.50;
                    let glow = (1. - dx * dx - dy * dy).max(0.);
                    self.background[y * RW + x] = rgb(
                        (9. + 8. * f + 3. * glow) as u32,
                        (19. + 17. * f + 10. * glow) as u32,
                        (31. + 18. * f + 9. * glow) as u32,
                    );
                }
            }
        }
        self.pixels.copy_from_slice(&self.background);
        for i in 0..85 {
            let x = ((i * 173 + 31) % W) as f32;
            let y = ((i * 97 + 53) % H) as f32;
            let k = 0.65 + 0.25 * (t * 0.8 + i as f32).sin();
            self.rect(
                x as i32,
                y as i32,
                if i % 9 == 0 { 2 } else { 1 },
                1,
                shade(MUTED, k),
            );
        }
    }
}
