use crate::draw::*;
use std::f32::consts::FRAC_PI_2;
use std::sync::OnceLock;
#[derive(Clone, Copy)]
pub struct LevelSpec {
    pub start: (i32, i32),
    pub exit: (i32, i32),
    pub gems: [(i32, i32); 5],
    pub pads: [(i32, i32); 4],
    pub checkpoints: [(i32, i32); 4],
}
const SPECS: [LevelSpec; 2] = [
    LevelSpec {
        start: (2, 20),
        exit: (40, 6),
        gems: [(5, 19), (16, 21), (18, 11), (25, 7), (39, 8)],
        pads: [(6, 21), (19, 18), (27, 7), (38, 6)],
        checkpoints: [(2, 20), (16, 20), (20, 7), (38, 6)],
    },
    LevelSpec {
        start: (2, 14),
        exit: (42, 14),
        gems: [(7, 16), (18, 15), (21, 12), (30, 12), (41, 15)],
        pads: [(6, 16), (19, 16), (31, 16), (40, 16)],
        checkpoints: [(2, 14), (18, 14), (31, 14), (40, 14)],
    },
];
thread_local! {static ACTIVE:std::cell::Cell<usize>=const {std::cell::Cell::new(0)};}
pub fn set_level(n: usize) {
    ACTIVE.with(|v| v.set(n.min(1)));
}
pub fn level_index() -> usize {
    ACTIVE.with(|v| v.get())
}
pub fn spec() -> LevelSpec {
    SPECS[level_index()]
}
pub const MORROW: (i32, i32) = (9, 13);
pub const MORSEL: (i32, i32) = (5, 14);
const WIDTH: usize = 44;
const HEIGHT: usize = 26;
fn level_one() -> &'static [i8; WIDTH * HEIGHT] {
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
fn level_two() -> &'static [i8; WIDTH * HEIGHT] {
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
        rect(1, 11, 10, 17, 0);
        rect(11, 14, 15, 14, 0);
        rect(16, 11, 22, 17, 4);
        rect(23, 14, 28, 14, 4);
        rect(29, 10, 34, 18, 6);
        rect(35, 14, 38, 14, 6);
        rect(39, 11, 42, 17, 6);
        a[14 * WIDTH + 25] = -1;
        a[14 * WIDTH + 36] = -1;
        for (x, z) in [
            (1, 11),
            (1, 17),
            (10, 11),
            (10, 17),
            (16, 11),
            (22, 17),
            (29, 10),
            (34, 18),
            (42, 11),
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
    let h = (if level_index() == 0 {
        level_one()
    } else {
        level_two()
    })[z as usize * WIDTH + x as usize];
    if h < 0 {
        None
    } else {
        Some(h as f32)
    }
}
pub fn district(x: i32, z: i32) -> &'static str {
    if level_index() == 1 {
        return if x >= 39 {
            "SILENT BEACON"
        } else if x >= 29 {
            "UPPER SPINE"
        } else if x >= 23 {
            "BROKEN SPAN"
        } else if x >= 16 {
            "TALL WALL COURT"
        } else if x >= 11 {
            "MORROW PASSAGE"
        } else {
            "ECHO TERRACE"
        };
    }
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
/// Walls are climbed automatically. Balance is required for a one-cell gap.
pub fn traverse(pos: (i32, i32), dir: (i32, i32), balance: bool, energy: f32) -> Option<Traverse> {
    let (x, z) = pos;
    let (dx, dz) = dir;
    if dx.abs() + dz.abs() != 1 {
        return None;
    }
    let h = tile(x, z)?;
    if level_index() == 1 && (x + dx, z + dz) == MORROW {
        return None;
    }
    let next = tile(x + dx, z + dz);
    let (distance, nh, cost) = match next {
        Some(nh) if (nh - h).abs() <= 1. => (1, nh, 0.),
        Some(nh) if nh - h > 1. => (1, nh, 0.),
        None if balance => {
            if level_index() == 1 && (x + 2 * dx, z + 2 * dz) == MORROW {
                return None;
            }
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
/// Surge rolls three adjacent, level cells. It cannot cross gaps or walls.
pub fn surge(pos: (i32, i32), dir: (i32, i32), energy: f32) -> Option<Traverse> {
    let (dx, dz) = dir;
    if dx.abs() + dz.abs() != 1 || energy < 0.45 {
        return None;
    }
    let h = tile(pos.0, pos.1)?;
    for n in 1..=3 {
        if (level_index() == 1 && (pos.0 + dx * n, pos.1 + dz * n) == MORROW)
            || tile(pos.0 + dx * n, pos.1 + dz * n)? != h
        {
            return None;
        }
    }
    Some(Traverse {
        dx,
        dz,
        distance: 3,
        dh: 0.,
        cost: 0.45,
    })
}
pub fn wall_direction(pos: (i32, i32)) -> Option<&'static str> {
    let h = tile(pos.0, pos.1)?;
    for (dx, dz, key) in [
        (1, 0, "D / RIGHT"),
        (-1, 0, "A / LEFT"),
        (0, -1, "W / UP"),
        (0, 1, "S / DOWN"),
    ] {
        if tile(pos.0 + dx, pos.1 + dz).map_or(false, |n| n - h > 1.) {
            return Some(key);
        }
    }
    None
}
pub fn can_lean(pos: (i32, i32), dir: (i32, i32)) -> bool {
    let (x, z) = pos;
    let (dx, dz) = dir;
    match (tile(x, z), tile(x + dx, z + dz)) {
        (Some(_), None) => true,
        (Some(_), Some(_)) => false,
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
fn cube_vertices(x: f32, z: f32, h: f32, roll: Option<(i32, i32, f32)>) -> [V; 8] {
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
    vs
}
// Convex hull in the horizontal plane, used for the light projection.
fn hull(mut p: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    p.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    p.dedup_by(|a, b| (a.0 - b.0).abs() < 0.0001 && (a.1 - b.1).abs() < 0.0001);
    if p.len() < 3 {
        return p;
    }
    let cross = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| {
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    };
    let mut out: Vec<(f32, f32)> = Vec::new();
    for &v in &p {
        while out.len() >= 2 && cross(out[out.len() - 2], out[out.len() - 1], v) <= 0. {
            out.pop();
        }
        out.push(v);
    }
    let lower = out.len();
    for &v in p.iter().rev().skip(1) {
        while out.len() > lower && cross(out[out.len() - 2], out[out.len() - 1], v) <= 0. {
            out.pop();
        }
        out.push(v);
    }
    out.pop();
    out
}
fn clip(mut p: Vec<(f32, f32)>, axis: usize, bound: f32, greater: bool) -> Vec<(f32, f32)> {
    if p.is_empty() {
        return p;
    }
    let coord = |v: (f32, f32)| if axis == 0 { v.0 } else { v.1 };
    let inside = |v| {
        if greater {
            coord(v) >= bound
        } else {
            coord(v) <= bound
        }
    };
    let mut result = Vec::new();
    let mut a = *p.last().unwrap();
    for b in p.drain(..) {
        if inside(a) != inside(b) {
            let t = (bound - coord(a)) / (coord(b) - coord(a));
            result.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
        if inside(b) {
            result.push(b);
        }
        a = b;
    }
    result
}
fn scaled_vertices(x: f32, z: f32, h: f32, roll: Option<(i32, i32, f32)>, size: f32) -> [V; 8] {
    let mut vs = cube_vertices(x, z, h, roll);
    let cx = vs.iter().map(|v| v.x).sum::<f32>() / 8.;
    let cz = vs.iter().map(|v| v.z).sum::<f32>() / 8.;
    let bottom = vs.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
    for v in &mut vs {
        v.x = cx + (v.x - cx) * size;
        v.z = cz + (v.z - cz) * size;
        v.y = bottom + (v.y - bottom) * size;
    }
    vs
}
pub fn visual_center(x: f32, z: f32, h: f32, roll: Option<(i32, i32, f32)>) -> (f32, f32, f32) {
    let vs = cube_vertices(x, z, h, roll);
    (
        vs.iter().map(|v| v.x).sum::<f32>() / 8.,
        vs.iter().map(|v| v.z).sum::<f32>() / 8.,
        vs.iter().map(|v| v.y).sum::<f32>() / 8. - 0.5,
    )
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
    /// An independent kinetic sculpture for the title screen.
    pub fn showcase(&self, c: &mut Canvas, t: f32) {
        let v = V::new;
        self.poly(
            c,
            &[
                v(0., 0., 4.),
                v(4., 0., 4.),
                v(4., -0.8, 4.),
                v(0., -0.8, 4.),
            ],
            0x214052,
            Some(0x102838),
        );
        self.poly(
            c,
            &[
                v(4., 0., 0.),
                v(4., 0., 4.),
                v(4., -0.8, 4.),
                v(4., -0.8, 0.),
            ],
            0x315367,
            Some(0x102838),
        );
        self.line(c, v(0., -0.56, 4.), v(4., -0.56, 4.), AQUA);
        self.line(c, v(4., -0.56, 0.), v(4., -0.56, 4.), 0x397d82);
        for sum in 0..=6 {
            for x in 0..4 {
                let z = sum - x;
                if !(0..4).contains(&z) {
                    continue;
                }
                let (x, z) = (x as f32, z as f32);
                self.top(c, x, z, 0., 0., 0x385c67, Some(0x193b48));
                self.top(
                    c,
                    x,
                    z,
                    0.015,
                    0.045,
                    if (x as i32 + z as i32) % 2 == 0 {
                        0x83b4ae
                    } else {
                        0x75a5a4
                    },
                    None,
                );
                self.line(
                    c,
                    v(x + 0.12, 0.025, z + 0.12),
                    v(x + 0.88, 0.025, z + 0.12),
                    0xb2d4c4,
                );
            }
        }
        let path = [
            (0, 0),
            (1, 0),
            (2, 0),
            (3, 0),
            (3, 1),
            (3, 2),
            (3, 3),
            (2, 3),
            (1, 3),
            (0, 3),
            (0, 2),
            (0, 1),
        ];
        let phase = t / 0.75;
        let n = phase.floor() as usize % path.len();
        let p = phase.fract();
        let (x, z) = path[n];
        let (nx, nz) = path[(n + 1) % path.len()];
        let roll = Some((nx - x, nz - z, p));
        let vs = cube_vertices(x as f32 + 0.5, z as f32 + 0.5, 0.03, roll);
        let mut shadow = hull(
            vs.iter()
                .map(|q| (q.x + q.y * 0.22, q.z + q.y * 0.30))
                .collect(),
        );
        for (axis, bound, greater) in [(0, 0., true), (0, 4., false), (1, 0., true), (1, 4., false)]
        {
            shadow = clip(shadow, axis, bound, greater);
        }
        let pts: Vec<_> = shadow
            .iter()
            .map(|&(x, z)| self.p(v(x, 0.035, z)))
            .collect();
        c.poly_alpha(&pts, 0x10232f, 0.45);
        self.cube(c, x as f32 + 0.5, z as f32 + 0.5, 0.03, roll, 1.);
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
        size: f32,
        crack: Option<((i32, i32), (i32, i32))>,
        talked: bool,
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
        for (i, &(x, z)) in spec().gems.iter().enumerate() {
            if !collected[i] && (!preview || x <= 8 && z >= 16) {
                self.gem(c, x as f32 + 0.5, z as f32 + 0.5, t + i as f32);
            }
        }
        let (gx, gz) = (spec().exit.0 as f32, spec().exit.1 as f32);
        if !preview {
            let eh = tile(spec().exit.0, spec().exit.1).unwrap_or(3.);
            self.top(c, gx, gz, eh + 0.035, 0.06, 0x126f6e, Some(AQUA));
            self.top(c, gx, gz, eh + 0.045, 0.26, 0x55dfcd, Some(0xbaffdf));
            for &(px, pz) in &spec().pads {
                if let Some(h) = tile(px, pz) {
                    self.top(
                        c,
                        px as f32,
                        pz as f32,
                        h + 0.03,
                        0.12,
                        0x236b70,
                        Some(AQUA),
                    );
                    self.top(c, px as f32, pz as f32, h + 0.04, 0.32, 0x66daca, None);
                }
            }
            // Amber chevrons identify the wall and the three broken spans.
            let marks = if level_index() == 0 {
                [(10., 20.), (18., 14.), (33., 6.), (18., 10.)]
            } else {
                [(15., 14.), (24., 14.), (28., 14.), (35., 14.)]
            };
            for (mx, mz) in marks {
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
        if level_index() == 1 {
            self.morrow(c, t, talked);
            if size >= 0.999 {
                self.solid(
                    c,
                    MORSEL.0 as f32 + 0.5,
                    0.02,
                    MORSEL.1 as f32 + 0.5,
                    0.42,
                    0x63daca,
                );
            }
        }
        if let Some(((cx, cz), (dx, dz))) = crack {
            if let Some(h) = tile(cx, cz) {
                let x = cx as f32 + 0.5 + dx as f32 * 0.26;
                let z = cz as f32 + 0.5 + dz as f32 * 0.26;
                let y = h + 0.035;
                for (a, b) in [
                    ((0., 0.), (0.13, 0.12)),
                    ((0.13, 0.12), (0.08, 0.30)),
                    ((0., 0.), (-0.20, 0.10)),
                    ((-0.20, 0.10), (-0.30, 0.04)),
                    ((0., 0.), (0.10, -0.23)),
                ] {
                    self.line(
                        c,
                        V::new(x + a.0, y, z + a.1),
                        V::new(x + b.0, y, z + b.1),
                        0x233d48,
                    );
                }
            }
        }
        let (x, z, h) = pos;
        if level_index() == 1 && size < 0.999 && size > 0.651 {
            let phase = (1. - size) / 0.35;
            for i in 0..6 {
                let a = phase * 8. + i as f32 * std::f32::consts::TAU / 6.;
                self.solid(
                    c,
                    x + a.cos() * 0.55 * (1. - phase),
                    h + 0.2 + phase * 0.9,
                    z + a.sin() * 0.55 * (1. - phase),
                    0.07 * (1. - phase),
                    AQUA,
                );
            }
        }
        let vs = scaled_vertices(x, z, h, roll, size);
        self.shadow(c, &vs, preview);
        if balancing {
            if let Some(ground) = tile(x.floor() as i32, z.floor() as i32) {
                if (ground - h).abs() < 0.05 {
                    let ix = x.floor();
                    let iz = z.floor();
                    let y = ground + 0.04;
                    let pts = [
                        V::new(ix + 0.08, y, iz + 0.08),
                        V::new(ix + 0.92, y, iz + 0.08),
                        V::new(ix + 0.92, y, iz + 0.92),
                        V::new(ix + 0.08, y, iz + 0.92),
                    ]
                    .map(|v| self.p(v));
                    c.outline(&pts, AQUA);
                }
            }
        }
        self.cube(c, x, z, h, roll, size);
        // Higher foreground shelves can occlude the moving block.
        for &(tx, tz, th) in &cells {
            if th > h + 0.25 && tx as f32 + tz as f32 + 1. > x + z + 0.4 {
                self.block(c, tx as f32, tz as f32, th);
            }
        }
    }
    fn solid(&self, c: &mut Canvas, x: f32, y: f32, z: f32, size: f32, col: Color) {
        let r = size * 0.5;
        let a = x - r;
        let b = x + r;
        let d = z - r;
        let e = z + r;
        let top = y + size;
        self.poly(
            c,
            &[
                V::new(a, top, e),
                V::new(b, top, e),
                V::new(b, y, e),
                V::new(a, y, e),
            ],
            shade(col, 0.72),
            Some(shade(col, 0.5)),
        );
        self.poly(
            c,
            &[
                V::new(b, top, d),
                V::new(b, top, e),
                V::new(b, y, e),
                V::new(b, y, d),
            ],
            shade(col, 0.88),
            Some(shade(col, 0.5)),
        );
        self.poly(
            c,
            &[
                V::new(a, top, d),
                V::new(b, top, d),
                V::new(b, top, e),
                V::new(a, top, e),
            ],
            col,
            Some(shade(col, 0.6)),
        );
    }
    fn morrow(&self, c: &mut Canvas, t: f32, talked: bool) {
        let x = MORROW.0 as f32 + 0.5;
        let z = MORROW.1 as f32 + 0.5;
        let h = tile(MORROW.0, MORROW.1).unwrap_or(0.);
        self.solid(c, x, h + 0.02, z, 0.92, 0xbca3d5);
        let front = z + 0.462;
        for ex in [x - 0.21, x + 0.13] {
            self.poly(
                c,
                &[
                    V::new(ex, h + 0.58, front),
                    V::new(ex + 0.08, h + 0.58, front),
                    V::new(ex + 0.08, h + 0.70, front),
                    V::new(ex, h + 0.70, front),
                ],
                0x302640,
                None,
            );
        }
        self.line(
            c,
            V::new(x - 0.13, h + 0.39, front),
            V::new(x, h + 0.34, front),
            0x302640,
        );
        self.line(
            c,
            V::new(x, h + 0.34, front),
            V::new(x + 0.14, h + 0.42, front),
            0x302640,
        );
        if !talked {
            let p = self.p(V::new(x, h + 1.35 + (t * 2.).sin() * 0.06, z));
            c.rect(p.0 as i32 - 9, p.1 as i32 - 10, 18, 18, 0x4c3b63);
            c.text("?", p.0 as i32 - 3, p.1 as i32 - 9, 1, WHITE);
        }
    }
    fn shadow(&self, c: &mut Canvas, vs: &[V; 8], preview: bool) {
        let minx = vs.iter().map(|v| v.x).fold(f32::INFINITY, f32::min).floor() as i32 - 1;
        let maxx = vs
            .iter()
            .map(|v| v.x)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil() as i32
            + 1;
        let minz = vs.iter().map(|v| v.z).fold(f32::INFINITY, f32::min).floor() as i32 - 1;
        let maxz = vs
            .iter()
            .map(|v| v.z)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil() as i32
            + 1;
        for z in minz..=maxz {
            for x in minx..=maxx {
                let Some(h) = tile(x, z) else { continue };
                if preview && (x > 8 || z < 16) {
                    continue;
                }
                if vs.iter().all(|v| v.y < h + 0.01) {
                    continue;
                }
                let projected = hull(
                    vs.iter()
                        .map(|v| {
                            let d = (v.y - h).max(0.);
                            (v.x + 0.22 * d, v.z + 0.30 * d)
                        })
                        .collect(),
                );
                let mut poly = projected;
                for (axis, bound, greater) in [
                    (0, x as f32, true),
                    (0, x as f32 + 1., false),
                    (1, z as f32, true),
                    (1, z as f32 + 1., false),
                ] {
                    poly = clip(poly, axis, bound, greater);
                }
                let pts: Vec<_> = poly
                    .iter()
                    .map(|&(u, v)| self.p(V::new(u, h + 0.026, v)))
                    .collect();
                c.poly_alpha(&pts, 0x10232f, 0.38);
            }
        }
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
    fn cube(
        &self,
        c: &mut Canvas,
        x: f32,
        z: f32,
        h: f32,
        roll: Option<(i32, i32, f32)>,
        size: f32,
    ) {
        let vs = scaled_vertices(x, z, h, roll, size);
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
        for (_, ids, _col) in fs {
            let face = ids.map(|i| vs[i]);
            let center = V::new(
                face.iter().map(|v| v.x).sum::<f32>() / 4.,
                face.iter().map(|v| v.y).sum::<f32>() / 4.,
                face.iter().map(|v| v.z).sum::<f32>() / 4.,
            );
            let body = V::new(
                vs.iter().map(|v| v.x).sum::<f32>() / 8.,
                vs.iter().map(|v| v.y).sum::<f32>() / 8.,
                vs.iter().map(|v| v.z).sum::<f32>() / 8.,
            );
            let normal = (center.x - body.x, center.y - body.y, center.z - body.z);
            let light = (0.72 + 0.42 * (-0.40 * normal.0 + 0.85 * normal.1 + 0.34 * normal.2))
                .clamp(0.52, 1.15);
            let col = shade(0xffad59, light);
            self.poly(c, &face, col, Some(0x9e542e));
            let inset = face.map(|v| {
                V::new(
                    center.x + (v.x - center.x) * 0.76,
                    center.y + (v.y - center.y) * 0.76,
                    center.z + (v.z - center.z) * 0.76,
                )
            });
            // Recessed ceramic panel and a symmetric stamped diamond on every face.
            self.poly(c, &inset, shade(col, 0.94), Some(shade(col, 0.70)));
            self.line(c, inset[0], inset[1], shade(col, 1.24));
            let mid = |a: V, b: V| V::new((a.x + b.x) * 0.5, (a.y + b.y) * 0.5, (a.z + b.z) * 0.5);
            let diamond = [
                mid(inset[0], inset[1]),
                mid(inset[1], inset[2]),
                mid(inset[2], inset[3]),
                mid(inset[3], inset[0]),
            ]
            .map(|v| {
                V::new(
                    center.x + (v.x - center.x) * 0.50,
                    center.y + (v.y - center.y) * 0.50,
                    center.z + (v.z - center.z) * 0.50,
                )
            });
            self.poly(c, &diamond, shade(col, 1.05), Some(shade(col, 0.78)));
            for v in inset {
                let p = self.p(V::new(
                    center.x + (v.x - center.x) * 0.82,
                    center.y + (v.y - center.y) * 0.82,
                    center.z + (v.z - center.z) * 0.82,
                ));
                c.rect(p.0 as i32, p.1 as i32, 2, 2, shade(col, 0.64));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roll_endpoints_match_grid_centers() {
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let a = visual_center(2.5, 20.5, 0., Some((dx, dz, 0.)));
            let b = visual_center(2.5, 20.5, 0., Some((dx, dz, 1.)));
            assert!((a.0 - 2.5).abs() < 0.0001 && (a.1 - 20.5).abs() < 0.0001);
            assert!((b.0 - 2.5 - dx as f32).abs() < 0.0001);
            assert!((b.1 - 20.5 - dz as f32).abs() < 0.0001 && b.2.abs() < 0.0001);
        }
    }
    #[test]
    fn shadow_polygon_stays_within_tile() {
        let vs = cube_vertices(2.5, 20.5, 0., Some((1, 0, 0.5)));
        let mut p = hull(
            vs.iter()
                .map(|v| (v.x + v.y * 0.22, v.z + v.y * 0.30))
                .collect(),
        );
        for (axis, bound, greater) in [
            (0, 2., true),
            (0, 3., false),
            (1, 20., true),
            (1, 21., false),
        ] {
            p = clip(p, axis, bound, greater);
        }
        assert!(p.len() >= 3);
        assert!(p
            .iter()
            .all(|&(x, z)| x >= 2. - 0.0001 && x <= 3.0001 && z >= 19.9999 && z <= 21.0001));
    }
}
