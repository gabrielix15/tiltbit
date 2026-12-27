use crate::draw::*;
use std::f32::consts::FRAC_PI_2;
pub const MAP: [&str; 8] = [
    "............",
    "......0011G.",
    "......01111.",
    "...00001111.",
    "...01110....",
    ".0001100....",
    ".S000.......",
    "............",
];
pub const GEMS: [(i32, i32); 3] = [(3, 6), (5, 4), (8, 1)];
pub fn tile(x: i32, z: i32) -> Option<f32> {
    if x < 0 || z < 0 || z >= 8 {
        return None;
    }
    match *MAP[z as usize].as_bytes().get(x as usize)? {
        b'0' | b'S' => Some(0.),
        b'1' | b'G' => Some(1.),
        _ => None,
    }
}
#[derive(Clone, Copy)]
struct V {
    x: f32,
    y: f32,
    z: f32,
}
impl V {
    fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}
pub struct View {
    cx: f32,
    cy: f32,
    s: f32,
}
impl View {
    pub fn new(cx: f32, cy: f32, s: f32) -> Self {
        Self { cx, cy, s }
    }
    fn p(&self, v: V) -> (f32, f32) {
        let x = v.x - 5.7;
        let z = v.z - 3.8;
        (
            self.cx + (x - z) * 0.8660254 * self.s,
            self.cy + ((x + z) * 0.43 - v.y) * self.s,
        )
    }
    fn poly(&self, c: &mut Canvas, vs: &[V], col: Color, edge: Option<Color>) {
        let pts: Vec<_> = vs.iter().map(|&v| self.p(v)).collect();
        c.poly(&pts, col);
        if let Some(e) = edge {
            c.outline(&pts, e);
        }
    }
    fn line(&self, c: &mut Canvas, a: V, b: V, col: Color) {
        c.line(self.p(a), self.p(b), col);
    }
    fn top(&self, c: &mut Canvas, x: f32, z: f32, y: f32, m: f32, col: Color, edge: Option<Color>) {
        self.poly(
            c,
            &[
                V::new(x + m, y, z + m),
                V::new(x + 1. - m, y, z + m),
                V::new(x + 1. - m, y, z + 1. - m),
                V::new(x + m, y, z + 1. - m),
            ],
            col,
            edge,
        );
    }
    fn block(&self, c: &mut Canvas, x: f32, z: f32, h: f32) {
        let (a, b) = (x + 1., z + 1.);
        let bottom = -0.85;
        self.poly(
            c,
            &[
                V::new(a, h, z),
                V::new(a, h, b),
                V::new(a, bottom, b),
                V::new(a, bottom, z),
            ],
            0x234052,
            Some(0x102838),
        );
        self.poly(
            c,
            &[
                V::new(x, h, b),
                V::new(a, h, b),
                V::new(a, bottom, b),
                V::new(x, bottom, b),
            ],
            0x193445,
            Some(0x102838),
        );
        self.line(c, V::new(x, -0.56, b), V::new(a, -0.56, b), 0x315265);
        self.line(c, V::new(a, -0.56, z), V::new(a, -0.56, b), 0x395b69);
        self.top(c, x, z, h, 0., 0x72959b, Some(0x264955));
        let color = if h > 0.5 {
            0xb6d5ca
        } else if (x as i32 + z as i32) % 2 == 0 {
            0x91b8b7
        } else {
            0x88afaf
        };
        self.top(c, x, z, h + 0.012, 0.055, color, None);
        self.line(
            c,
            V::new(x + 0.12, h + 0.018, z + 0.12),
            V::new(a - 0.12, h + 0.018, z + 0.12),
            0xb9d8d1,
        );
        // Small inset machining marks on each tile.
        for (u, v) in [(0.15, 0.15), (0.85, 0.85)] {
            let p = self.p(V::new(x + u, h + 0.02, z + v));
            c.rect(p.0 as i32, p.1 as i32, 2, 2, 0x537d82);
        }
    }
    pub fn scene(
        &self,
        c: &mut Canvas,
        collected: [bool; 3],
        pos: (f32, f32, f32),
        roll: Option<(i32, i32, f32)>,
        t: f32,
    ) {
        let mut cells = Vec::new();
        for z in 0..8 {
            for x in 0..12 {
                if let Some(h) = tile(x, z) {
                    cells.push((x, z, h));
                }
            }
        }
        cells.sort_by_key(|&(x, z, _)| (x + z, x));
        for &(x, z, h) in &cells {
            self.block(c, x as f32, z as f32, h);
        }
        for (i, &(x, z)) in GEMS.iter().enumerate() {
            if !collected[i] {
                self.gem(c, x as f32 + 0.5, z as f32 + 0.5, t + i as f32);
            }
        }
        let (gx, gz) = (10., 1.);
        self.top(c, gx, gz, 1.035, 0.09, 0x126f6e, Some(AQUA));
        self.top(c, gx, gz, 1.045, 0.25, 0x55dfcd, Some(0xbaffdf));
        let (x, z, h) = pos;
        self.top(c, x.floor(), z.floor(), h + 0.025, 0.13, 0x587f81, None);
        self.cube(c, x, z, h, roll);
    }
    fn gem(&self, c: &mut Canvas, x: f32, z: f32, t: f32) {
        let y = tile(x as i32, z as i32).unwrap_or(0.) + 0.42 + 0.09 * (t * 2.).sin();
        let top = V::new(x, y + 0.23, z);
        let bot = V::new(x, y - 0.22, z);
        let ring = [
            V::new(x - 0.18, y, z),
            V::new(x, y, z - 0.18),
            V::new(x + 0.18, y, z),
            V::new(x, y, z + 0.18),
        ];
        for i in 0..4 {
            self.poly(
                c,
                &[top, ring[i], ring[(i + 1) % 4]],
                [0xffdf8d, 0xffbd66, 0xe9884d, 0xffcc78][i],
                None,
            );
            self.poly(c, &[bot, ring[i], ring[(i + 1) % 4]], 0xce7845, None);
        }
    }
    fn cube(&self, c: &mut Canvas, x: f32, z: f32, h: f32, roll: Option<(i32, i32, f32)>) {
        let mut vs = [V::new(0., 0., 0.); 8];
        for i in 0..8 {
            let mut v = V::new(
                x + if i & 1 != 0 { 0.5 } else { -0.5 },
                h + if i & 2 != 0 { 1. } else { 0. },
                z + if i & 4 != 0 { 0.5 } else { -0.5 },
            );
            if let Some((dx, dz, p)) = roll {
                let (dx, dz) = (dx as f32, dz as f32);
                // Position passed in is the starting cell center during a roll.
                let pivot = V::new(x + dx * 0.5, h, z + dz * 0.5);
                let u = (v.x - pivot.x) * dx + (v.z - pivot.z) * dz;
                let yy = v.y - h;
                let a = p * FRAC_PI_2;
                let new_u = u * a.cos() + yy * a.sin();
                let new_y = -u * a.sin() + yy * a.cos();
                v.x += (new_u - u) * dx;
                v.z += (new_u - u) * dz;
                v.y = pivot.y + new_y;
            }
            vs[i] = v;
        }
        let faces = [
            ([0, 1, 3, 2], 0xe88642),
            ([4, 6, 7, 5], 0xffad59),
            ([0, 2, 6, 4], 0xe88943),
            ([1, 5, 7, 3], 0xf29848),
            ([0, 4, 5, 1], 0xcb6c38),
            ([2, 3, 7, 6], 0xffce78),
        ];
        let mut fs: Vec<_> = faces
            .iter()
            .map(|(ids, col)| {
                let depth = ids
                    .iter()
                    .map(|&i| vs[i].x + vs[i].z + vs[i].y * 0.86)
                    .sum::<f32>();
                (depth, *ids, *col)
            })
            .collect();
        fs.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, ids, col) in fs {
            let face = ids.map(|i| vs[i]);
            self.poly(c, &face, col, Some(0x9e542e));
            let center = V::new(
                face.iter().map(|v| v.x).sum::<f32>() / 4.,
                face.iter().map(|v| v.y).sum::<f32>() / 4.,
                face.iter().map(|v| v.z).sum::<f32>() / 4.,
            );
            let inset = face.map(|v| {
                V::new(
                    center.x + (v.x - center.x) * 0.76,
                    center.y + (v.y - center.y) * 0.76,
                    center.z + (v.z - center.z) * 0.76,
                )
            });
            let pts = inset.map(|v| self.p(v));
            c.outline(&pts, shade(col, 0.78));
            self.line(c, inset[0], inset[1], 0xffdd9b);
        }
    }
}
