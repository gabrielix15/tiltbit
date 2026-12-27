use crate::draw::*;
use std::f32::consts::FRAC_PI_2;
use std::sync::OnceLock;
pub const START: (i32, i32) = (2, 20);
pub const EXIT: (i32, i32) = (40, 6);
pub const GEMS: [(i32, i32); 5] = [(5, 19), (16, 21), (18, 11), (25, 7), (39, 8)];
const WIDTH: usize = 44;
const HEIGHT: usize = 26;
fn level() -> &'static [i8; WIDTH * HEIGHT] {
    static LEVEL: OnceLock<[i8; WIDTH * HEIGHT]> = OnceLock::new();
    LEVEL.get_or_init(|| {
        let mut a = [-1; WIDTH * HEIGHT];
        let mut rect = |x0: usize, z0: usize, x1: usize, z1: usize, h: i8| {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    a[z * WIDTH + x] = h;
                }
            }
        };
        // Arrival terrace, broken causeway, and the lower court.
        rect(1, 17, 7, 23, 0);
        rect(8, 20, 13, 20, 0);
        rect(14, 16, 20, 23, 1);
        // A narrow passage leads to the two-step wall.
        rect(18, 10, 18, 15, 1);
        rect(16, 4, 22, 9, 3);
        rect(23, 5, 30, 9, 3);
        rect(31, 6, 36, 6, 3);
        rect(37, 3, 41, 10, 3);
        a[20 * WIDTH + 11] = -1;
        a[13 * WIDTH + 18] = -1;
        a[6 * WIDTH + 34] = -1;
        // Chamfer the corners of the broad platforms.
        for (x, z) in [
            (1, 17),
            (1, 23),
            (7, 17),
            (7, 23),
            (14, 16),
            (20, 23),
            (16, 4),
            (22, 4),
            (41, 3),
            (41, 10),
        ] {
            a[z * WIDTH + x] = -1;
        }
        a
    })
}
pub fn tile(x: i32, z: i32) -> Option<f32> {
    if x < 0 || z < 0 || x >= WIDTH as i32 || z >= HEIGHT as i32 {
        return None;
    }
    let h = level()[z as usize * WIDTH + x as usize];
    if h < 0 {
        None
    } else {
        Some(h as f32)
    }
}
pub fn district(x: i32, z: i32) -> &'static str {
    if x >= 37 {
        "BEACON TERRACE"
    } else if x >= 30 {
        "HIGH CAUSEWAY"
    } else if z <= 9 {
        "WALL COURT"
    } else if z <= 15 {
        "NARROW PASSAGE"
    } else if x >= 14 {
        "LOWER COURT"
    } else if x >= 8 {
        "BROKEN CAUSEWAY"
    } else {
        "ARRIVAL TERRACE"
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Traverse {
    pub dx: i32,
    pub dz: i32,
    pub distance: i32,
    pub dh: f32,
    pub cost: f32,
}
/// A balanced move can cross one missing cell or climb a two-unit wall.
pub fn traverse(pos: (i32, i32), dir: (i32, i32), balance: bool, energy: f32) -> Option<Traverse> {
    let (x, z) = pos;
    let (dx, dz) = dir;
    if dx.abs() + dz.abs() != 1 {
        return None;
    }
    let h = tile(x, z)?;
    let next = tile(x + dx, z + dz);
    let (distance, nh, cost) = match next {
        Some(nh) if (nh - h).abs() <= 1. => (1, nh, 0.),
        Some(nh) if balance && nh - h == 2. => (1, nh, 0.38),
        None if balance => {
            let nh = tile(x + 2 * dx, z + 2 * dz)?;
            if (nh - h).abs() > 1. {
                return None;
            }
            (2, nh, 0.32)
        }
        _ => return None,
    };
    if energy + 0.0001 < cost {
        return None;
    }
    Some(Traverse {
        dx,
        dz,
        distance,
        dh: nh - h,
        cost,
    })
}
pub fn can_lean(pos: (i32, i32), dir: (i32, i32)) -> bool {
    let (x, z) = pos;
    let (dx, dz) = dir;
    match (tile(x, z), tile(x + dx, z + dz)) {
        (Some(_), None) => true,
        (Some(h), Some(nh)) if nh - h == 2. => true,
        _ => false,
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
    ox: f32,
    oz: f32,
}
impl View {
    pub fn new(cx: f32, cy: f32, s: f32, ox: f32, oz: f32) -> Self {
        Self { cx, cy, s, ox, oz }
    }
    fn p(&self, v: V) -> (f32, f32) {
        let x = v.x - self.ox;
        let z = v.z - self.oz;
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
        let ix = x as i32;
        let iz = z as i32;
        let east = tile(ix + 1, iz);
        let south = tile(ix, iz + 1);
        // Only exposed faces are drawn. Tall courts continue down to the lower shelf.
        if east.map_or(true, |n| n < h) {
            let bottom = east.unwrap_or(h) - 0.85;
            self.poly(
                c,
                &[
                    V::new(a, h, z),
                    V::new(a, h, b),
                    V::new(a, bottom, b),
                    V::new(a, bottom, z),
                ],
                0x29495c,
                Some(0x152d3c),
            );
            self.line(
                c,
                V::new(a, bottom + 0.20, z),
                V::new(a, bottom + 0.20, b),
                0x466878,
            );
            self.line(
                c,
                V::new(a, h - 0.18, z + 0.12),
                V::new(a, h - 0.18, b - 0.12),
                0x527586,
            );
            for u in [0.23, 0.77] {
                self.line(
                    c,
                    V::new(a, h - 0.30, z + u),
                    V::new(a, (h - 0.62).max(bottom), z + u),
                    0x1b3646,
                );
            }
        }
        if south.map_or(true, |n| n < h) {
            let bottom = south.unwrap_or(h) - 0.85;
            self.poly(
                c,
                &[
                    V::new(x, h, b),
                    V::new(a, h, b),
                    V::new(a, bottom, b),
                    V::new(x, bottom, b),
                ],
                0x1d394c,
                Some(0x112938),
            );
            self.line(
                c,
                V::new(x, bottom + 0.20, b),
                V::new(a, bottom + 0.20, b),
                0x345768,
            );
            self.line(
                c,
                V::new(x + 0.12, h - 0.18, b),
                V::new(a - 0.12, h - 0.18, b),
                0x416473,
            );
            for u in [0.23, 0.77] {
                self.line(
                    c,
                    V::new(x + u, h - 0.30, b),
                    V::new(x + u, (h - 0.62).max(bottom), b),
                    0x142f40,
                );
            }
        }
        self.top(c, x, z, h, 0., 0x72959b, Some(0x264955));
        let color = if h > 2.5 {
            0x9caecb
        } else if h > 0.5 {
            0xa2c8bc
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
        collected: [bool; 5],
        preview: bool,
        pos: (f32, f32, f32),
        roll: Option<(i32, i32, f32)>,
        t: f32,
        balancing: bool,
    ) {
        let mut cells = Vec::new();
        for z in 0..HEIGHT as i32 {
            for x in 0..WIDTH as i32 {
                if preview && (x > 8 || z < 16) {
                    continue;
                }
                let (sx, sy) = self.p(V::new(x as f32, 0., z as f32));
                if sx < -200. || sx > W as f32 + 200. || sy < -200. || sy > H as f32 + 200. {
                    continue;
                }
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
            if !collected[i] && (!preview || x <= 8 && z >= 16) {
                self.gem(c, x as f32 + 0.5, z as f32 + 0.5, t + i as f32);
            }
        }
        let (gx, gz) = (EXIT.0 as f32, EXIT.1 as f32);
        if !preview {
            self.top(c, gx, gz, 3.035, 0.06, 0x126f6e, Some(AQUA));
            self.top(c, gx, gz, 3.045, 0.26, 0x55dfcd, Some(0xbaffdf));
            // Amber chevrons identify the wall and the three broken spans.
            for (mx, mz) in [(10., 20.), (18., 14.), (33., 6.), (18., 10.)] {
                if let Some(h) = tile(mx as i32, mz as i32) {
                    self.top(c, mx, mz, h + 0.026, 0.24, 0xc28b52, Some(0xffcf83));
                    self.line(
                        c,
                        V::new(mx + 0.32, h + 0.04, mz + 0.35),
                        V::new(mx + 0.68, h + 0.04, mz + 0.65),
                        GOLD,
                    );
                }
            }
        }
        let (x, z, h) = pos;
        let ground = tile(x.floor() as i32, z.floor() as i32).unwrap_or(h);
        let shadow = self.p(V::new(x + 0.12, ground + 0.035, z + 0.12));
        c.glow(
            shadow.0,
            shadow.1,
            self.s * 0.72,
            self.s * 0.32,
            0x102530,
            0.72,
        );
        if balancing {
            let p = self.p(V::new(x, ground + 0.05, z));
            c.glow(p.0, p.1, self.s * 0.9, self.s * 0.42, AQUA, 0.65);
        }
        self.cube(c, x, z, h, roll);
    }
    fn gem(&self, c: &mut Canvas, x: f32, z: f32, t: f32) {
        let y = tile(x as i32, z as i32).unwrap_or(0.) + 0.42 + 0.09 * (t * 2.).sin();
        let ground = tile(x as i32, z as i32).unwrap_or(0.);
        let p = self.p(V::new(x, ground + 0.035, z));
        c.glow(p.0, p.1, self.s * 0.65, self.s * 0.32, 0xffb35d, 0.40);
        let p = self.p(V::new(x, y, z));
        c.glow(p.0, p.1, self.s * 0.43, self.s * 0.43, 0xffb35d, 0.22);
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
