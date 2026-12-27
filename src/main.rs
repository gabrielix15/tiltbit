mod audio;
mod draw;
mod font;
mod sdl;
mod world;
use audio::Audio;
use draw::*;
use std::ffi::CStr;
use std::ptr::null;
use std::time::{Duration, Instant};
use world::*;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Loading,
    Menu,
    Game,
    Pause,
    Victory,
    Map,
    Levels,
    Dialogue,
}
struct Game {
    screen: Screen,
    selected: usize,
    pos: (i32, i32),
    gems: [bool; 5],
    moves: u32,
    roll: Option<(Traverse, f32)>,
    held: Option<(i32, i32)>,
    facing: (i32, i32),
    repeat: f32,
    notice: f32,
    hint: &'static str,
    balancing: bool,
    energy: f32,
    camera: (f32, f32, f32),
    checkpoint: (i32, i32),
    fall: Option<((i32, i32), f32, f32)>,
    crack: Option<((i32, i32), (i32, i32), f32)>,
    small: f32,
    eaten: bool,
    dialogue: usize,
    dialogue_time: f32,
    talked: bool,
}
impl Game {
    fn new() -> Self {
        Self {
            screen: Screen::Loading,
            selected: 0,
            pos: spec().start,
            gems: [false; 5],
            moves: 0,
            roll: None,
            held: None,
            facing: (1, 0),
            repeat: 0.,
            notice: 0.,
            hint: "",
            balancing: false,
            energy: 1.,
            camera: (spec().start.0 as f32 + 2.7, spec().start.1 as f32 - 1.3, 0.),
            checkpoint: spec().start,
            fall: None,
            crack: None,
            small: 1.,
            eaten: false,
            dialogue: 0,
            dialogue_time: 0.,
            talked: false,
        }
    }
    fn reset(&mut self) {
        *self = Self::new();
        self.screen = Screen::Game;
    }
    fn message(&mut self, s: &'static str) {
        self.hint = s;
        self.notice = 1.6;
    }
    fn step(&mut self, dx: i32, dz: i32, a: &mut Audio) {
        if self.roll.is_some() || self.fall.is_some() {
            return;
        }
        self.facing = (dx, dz);
        if (self.pos.0 + dx, self.pos.1 + dz) == spec().exit && self.gems.iter().any(|g| !*g) {
            self.message("COLLECT ALL SHARDS TO EXIT");
            return;
        }
        if let Some(m) = traverse(self.pos, (dx, dz), self.balancing, self.energy) {
            self.energy = (self.energy - m.cost).max(0.);
            self.roll = Some((m, 0.));
            self.moves += 1;
            a.cue(if m.cost > 0. { 4 } else { 1 });
        } else {
            let h = tile(self.pos.0, self.pos.1).unwrap();
            let next = tile(self.pos.0 + dx, self.pos.1 + dz);
            if next.map_or(true, |n| h - n > 1.) {
                self.fall = Some(((dx, dz), 0., tile(self.pos.0, self.pos.1).unwrap_or(0.)));
                self.crack = Some((self.pos, (dx, dz), 4.));
                self.held = None;
                self.balancing = false;
                a.cue(6);
                return;
            }
            let wall = next.map_or(false, |n| n - h > 1.);
            self.message(if self.balancing && self.energy < 0.38 {
                "BALANCE LOW - RELEASE SHIFT"
            } else if wall {
                "HOLD MOVE KEY TO CLIMB"
            } else if can_lean(self.pos, (dx, dz)) {
                "HOLD SHIFT TO CROSS A GAP"
            } else {
                "PATH BLOCKED"
            });
        }
    }
    fn update(&mut self, dt: f32, a: &mut Audio) {
        self.notice = (self.notice - dt).max(0.);
        if let Some((p, d, t)) = self.crack {
            self.crack = if t > dt { Some((p, d, t - dt)) } else { None };
        }
        if self.screen == Screen::Dialogue {
            self.dialogue_time = (self.dialogue_time + dt).min(1.);
            return;
        }
        if self.screen != Screen::Game {
            return;
        }
        self.dialogue_time = (self.dialogue_time - dt * 3.).max(0.);
        if self.eaten {
            self.small = (self.small - dt * 0.52).max(0.65);
        }
        if let Some((dir, p, origin)) = self.fall {
            let p = p + dt / 0.85;
            if p >= 1. {
                self.pos = self.checkpoint;
                self.fall = None;
                self.roll = None;
                self.held = None;
                self.camera = (
                    self.pos.0 as f32 + 2.7,
                    self.pos.1 as f32 - 1.3,
                    tile(self.pos.0, self.pos.1).unwrap_or(0.),
                );
                self.message("RETURNED TO CHECKPOINT");
                a.cue(0);
            } else {
                self.fall = Some((dir, p, origin));
                let ((x, z, h), _) = self.pose();
                let k = 1. - (-dt * 5.).exp();
                self.camera.0 += (x + 2.2 - self.camera.0) * k;
                self.camera.1 += (z - 2.2 - self.camera.1) * k;
                self.camera.2 += (h - self.camera.2) * k;
            }
            return;
        }
        if let Some((m, p)) = self.roll {
            // Keep the movement key held while climbing. Releasing it drops the block.
            if m.dh > 1. && self.held != Some((m.dx, m.dz)) && p < 0.72 {
                self.roll = None;
                let u = (p / 0.62).min(1.);
                let y = tile(self.pos.0, self.pos.1).unwrap_or(0.) + m.dh * u * u * (3. - 2. * u);
                self.fall = Some(((-m.dx, -m.dz), 0., y));
                self.crack = Some((self.pos, (m.dx, m.dz), 4.));
                self.held = None;
                a.cue(6);
                return;
            }
            let duration = if m.dh > 0. {
                0.24 + m.dh * 0.17
            } else if m.distance == 3 {
                0.54
            } else {
                0.23
            };
            let p = p + dt / duration;
            if p >= 1. {
                self.pos.0 += m.dx * m.distance;
                self.pos.1 += m.dz * m.distance;
                self.roll = None;
                for n in (0..m.distance).rev() {
                    let p = (self.pos.0 - m.dx * n, self.pos.1 - m.dz * n);
                    if spec().checkpoints.contains(&p) {
                        self.checkpoint = p;
                    }
                }
                let ate = self.pos == MORSEL
                    || (m.distance == 3
                        && (1..=3)
                            .any(|n| (self.pos.0 - m.dx * n, self.pos.1 - m.dz * n) == MORSEL));
                if level_index() == 1 && ate && !self.eaten {
                    self.eaten = true;
                    a.cue(7);
                }
                for (i, &g) in spec().gems.iter().enumerate() {
                    let passed = self.pos == g
                        || (m.distance == 3
                            && (1..=3)
                                .any(|n| (self.pos.0 - m.dx * n, self.pos.1 - m.dz * n) == g));
                    if passed && !self.gems[i] {
                        self.gems[i] = true;
                        a.cue(4);
                    }
                }
                if self.pos == spec().exit && self.gems.iter().all(|g| *g) {
                    self.screen = Screen::Victory;
                    self.held = None;
                    self.selected = 0;
                    a.cue(3);
                }
            } else {
                self.roll = Some((m, p));
            }
        }
        self.repeat -= dt;
        if self.roll.is_none() && self.repeat <= 0. {
            if let Some((dx, dz)) = self.held {
                self.step(dx, dz, a);
                self.repeat = 0.24;
            }
        }
        if spec().pads.contains(&self.pos) && self.roll.is_none() {
            self.energy = (self.energy + dt * 0.65).min(1.);
        }
        let leaning = self.balancing && self.roll.is_none() && can_lean(self.pos, self.facing);
        if leaning {
            self.energy = (self.energy - dt * 0.055).max(0.);
        } else if !self.balancing {
            self.energy = (self.energy + dt * 0.20).min(1.);
        }
        let ((x, z, h), rot) = self.pose();
        let (x, z, h) = visual_center(x, z, h, rot);
        let k = 1. - (-dt * 5.).exp();
        self.camera.0 += (x + 0.5 + self.facing.0 as f32 * 1.7 - self.camera.0) * k;
        self.camera.1 += (z + 0.5 + self.facing.1 as f32 * 1.7 - self.camera.1) * k;
        self.camera.2 += (h - self.camera.2) * k;
    }
    fn pose(&self) -> ((f32, f32, f32), Option<(i32, i32, f32)>) {
        let (x, z) = (self.pos.0, self.pos.1);
        let h = tile(x, z).unwrap_or(0.);
        let (x, z) = (x as f32 + 0.5, z as f32 + 0.5);
        if let Some(((dx, dz), p, origin)) = self.fall {
            let drift = 0.65 * p;
            let drop = ((p - 0.22) / 0.78).max(0.).powi(2) * 8.;
            return (
                (x + dx as f32 * drift, z + dz as f32 * drift, origin - drop),
                Some((dx, dz, (p * 2.).min(1.))),
            );
        }
        if let Some((m, p)) = self.roll {
            if m.dh > 0. {
                // Keep the block upright. Lift beside the wall before moving onto the lip.
                let lift = (p / 0.62).min(1.);
                let ease = lift * lift * (3. - 2. * lift);
                let r = ((p - 0.62) / 0.38).clamp(0., 1.);
                let slide = r * r * (3. - 2. * r);
                return (
                    (
                        x + m.dx as f32 * slide,
                        z + m.dz as f32 * slide,
                        h + m.dh * ease,
                    ),
                    None,
                );
            }
            if m.dh < 0. {
                let r = (p / 0.55).min(1.);
                let fall = ((p - 0.55) / 0.45).max(0.);
                return ((x, z, h + m.dh * fall * fall), Some((m.dx, m.dz, r)));
            }
            if m.distance == 3 {
                let n = (p * 3.).floor().min(2.);
                return (
                    (x + m.dx as f32 * n, z + m.dz as f32 * n, h),
                    Some((m.dx, m.dz, (p * 3.).fract())),
                );
            }
            let extra = (m.distance - 1) as f32 * p;
            let lift = if m.distance == 2 {
                (std::f32::consts::PI * p).sin() * 0.55
            } else {
                0.
            };
            return (
                (x + m.dx as f32 * extra, z + m.dz as f32 * extra, h + lift),
                Some((m.dx, m.dz, p)),
            );
        }
        let lean = if self.balancing && self.energy > 0. && can_lean(self.pos, self.facing) {
            Some((self.facing.0, self.facing.1, 0.5))
        } else {
            None
        };
        ((x, z, h), lean)
    }
    fn activate(&mut self, a: &mut Audio) -> bool {
        match self.screen {
            Screen::Menu => match self.selected {
                0 => {
                    self.screen = Screen::Levels;
                    self.selected = level_index();
                    a.cue(0);
                }
                1 => {
                    a.enabled = !a.enabled;
                    a.cue(0);
                }
                _ => return false,
            },
            Screen::Levels => match self.selected {
                0 | 1 => {
                    set_level(self.selected);
                    self.reset();
                    a.cue(0);
                }
                _ => {
                    self.screen = Screen::Menu;
                    self.selected = 0;
                    a.cue(0);
                }
            },
            Screen::Pause => match self.selected {
                0 => {
                    self.screen = Screen::Game;
                    a.cue(0);
                }
                1 => {
                    self.reset();
                    a.cue(0);
                }
                _ => {
                    self.screen = Screen::Menu;
                    self.selected = 0;
                    a.cue(0);
                }
            },
            Screen::Victory => {
                if self.selected == 0 {
                    self.reset();
                    a.cue(0);
                } else {
                    self.screen = Screen::Menu;
                    self.selected = 0;
                    a.cue(0);
                }
            }
            _ => (),
        }
        true
    }
    fn count(&self) -> usize {
        match self.screen {
            Screen::Menu | Screen::Pause | Screen::Levels => 3,
            Screen::Victory => 2,
            _ => 0,
        }
    }
    fn key(&mut self, key: i32, down: bool, a: &mut Audio) -> bool {
        let dir = match key {
            97 | 1073741904 => Some((-1, 0)),
            100 | 1073741903 => Some((1, 0)),
            119 | 1073741906 => Some((0, -1)),
            115 | 1073741905 => Some((0, 1)),
            _ => None,
        };
        if key == 1073742049 || key == 1073742053 {
            self.balancing = down && self.screen == Screen::Game;
            if down {
                self.repeat = 0.;
            }
            return true;
        }
        if !down {
            if dir.is_some() && self.held == dir {
                self.held = None;
            }
            return true;
        }
        if self.screen == Screen::Game {
            if let Some((dx, dz)) = dir {
                self.held = Some((dx, dz));
                self.facing = (dx, dz);
                self.repeat = 0.24;
                self.step(dx, dz, a);
            } else if key == 121
                && self.roll.is_none()
                && self.fall.is_none()
                && level_index() == 1
                && (self.pos.0 - MORROW.0).abs() + (self.pos.1 - MORROW.1).abs() <= 3
            {
                self.screen = Screen::Dialogue;
                self.dialogue = 0;
                self.dialogue_time = 0.;
                self.held = None;
                self.balancing = false;
                a.cue(0);
            } else if key == 32 {
                if self.roll.is_none() {
                    if let Some(m) = surge(self.pos, self.facing, self.energy) {
                        if (1..=3)
                            .any(|n| (self.pos.0 + m.dx * n, self.pos.1 + m.dz * n) == spec().exit)
                            && self.gems.iter().any(|g| !*g)
                        {
                            self.message("COLLECT ALL SHARDS TO EXIT");
                        } else {
                            self.energy -= m.cost;
                            self.roll = Some((m, 0.));
                            self.moves += 1;
                            a.cue(5);
                        }
                    } else {
                        self.message("SURGE NEEDS 3 FLAT TILES AND CHARGE");
                    }
                }
            } else if key == 9 {
                self.screen = Screen::Map;
                self.held = None;
                self.balancing = false;
                a.cue(0);
            } else if key == 27 {
                self.screen = Screen::Pause;
                self.selected = 0;
                self.held = None;
                self.balancing = false;
                a.cue(0);
            } else if key == 114 {
                self.reset();
                a.cue(0);
            } else if key == 109 {
                a.enabled = !a.enabled;
                a.cue(0);
            }
        } else if self.screen == Screen::Dialogue {
            if key == 13 || key == 32 || key == 121 {
                self.dialogue += 1;
                if self.dialogue >= DIALOGUE.len() {
                    self.talked = true;
                    self.screen = Screen::Game;
                }
                a.cue(0);
            } else if key == 27 {
                self.screen = Screen::Game;
                a.cue(0);
            }
        } else if self.screen == Screen::Levels && key == 27 {
            self.screen = Screen::Menu;
            self.selected = 0;
            a.cue(0);
        } else if self.screen == Screen::Map && (key == 9 || key == 27) {
            self.screen = Screen::Game;
            a.cue(0);
        } else if self.count() > 0 {
            let n = self.count();
            match key {
                119 | 1073741906 => {
                    self.selected = (self.selected + n - 1) % n;
                    a.cue(0);
                }
                115 | 1073741905 => {
                    self.selected = (self.selected + 1) % n;
                    a.cue(0);
                }
                13 | 32 => return self.activate(a),
                27 if self.screen == Screen::Pause => {
                    self.screen = Screen::Game;
                    a.cue(0);
                }
                27 if self.screen == Screen::Victory => {
                    self.screen = Screen::Menu;
                    self.selected = 0;
                }
                109 => {
                    a.enabled = !a.enabled;
                    a.cue(0);
                }
                _ => (),
            }
        }
        true
    }
}
const DIALOGUE: [(&str, &str, &str, &str); 5] = [
    ("YOU", "?", "Who are you?", ""),
    (
        "MORROW",
        ":)",
        "Morrow. I keep watch over this passage.",
        "It has been quiet for a long time.",
    ),
    (
        "MORROW",
        "?",
        "You are smaller than the old travelers.",
        "Or perhaps the walls have grown.",
    ),
    ("YOU", ":|", "Can I climb them?", ""),
    (
        "MORROW",
        ":)",
        "Hold the move key into a wall to climb.",
        "Keep moving. A small block cannot cling forever.",
    ),
];
fn portrait(c: &mut Canvas, face: &str, speaker: &str, zoom: f32) {
    let y = (35. + (1. - zoom) * 65.) as i32;
    c.rect(62, y, 330, 330, 0x17333e);
    c.rect(62, y, 330, 2, AQUA);
    let p = |x: f32, y: f32| (x, y);
    let yy = y as f32;
    c.poly(
        &[
            p(104., yy + 94.),
            p(251., yy + 56.),
            p(350., yy + 105.),
            p(204., yy + 148.),
        ],
        if speaker == "YOU" { 0xffce78 } else { 0xbb9bcc },
    );
    c.poly(
        &[
            p(104., yy + 94.),
            p(204., yy + 148.),
            p(204., yy + 268.),
            p(104., yy + 215.),
        ],
        if speaker == "YOU" { 0xb66e39 } else { 0x725884 },
    );
    c.poly(
        &[
            p(204., yy + 148.),
            p(350., yy + 105.),
            p(350., yy + 224.),
            p(204., yy + 268.),
        ],
        if speaker == "YOU" { 0xe49a50 } else { 0x9878ad },
    );
    let eye = if face == "?" { 8 } else { 5 };
    c.rect(237, (yy + 161.) as i32, eye, 12, 0x241d37);
    c.rect(300, (yy + 143.) as i32, eye, 12, 0x241d37);
    if face == ":)" {
        c.line(p(244., yy + 195.), p(266., yy + 203.), 0x312542);
        c.line(p(266., yy + 203.), p(295., yy + 185.), 0x312542);
    } else if face == "?" {
        c.rect(263, (yy + 188.) as i32, 12, 12, 0x312542);
    } else {
        c.line(p(245., yy + 197.), p(294., yy + 182.), 0x312542);
    }
    c.text(
        if speaker == "YOU" {
            "FACE / YOU"
        } else {
            "FACE / MORROW"
        },
        83,
        y + 292,
        1,
        MUTED,
    );
}
fn button(c: &mut Canvas, label: &str, x: i32, y: i32, w: i32, active: bool) {
    c.rect(x, y, w, 42, if active { 0x173b43 } else { 0x132732 });
    c.rect(x, y, 3, 42, if active { AQUA } else { 0x34505a });
    c.text(label, x + 18, y + 14, 2, if active { WHITE } else { MUTED });
}
fn draw(c: &mut Canvas, g: &Game, t: f32, a: &Audio) {
    c.bg(t);
    // Fine coordinate lines establish the game's visual grid.
    for i in 0..15 {
        let x = i * 80;
        c.line((x as f32, 0.), (x as f32, 600.), 0x142632);
    }
    for i in 0..9 {
        let y = i * 75;
        c.line((0., y as f32), (960., y as f32), 0x142632);
    }
    match g.screen {
        Screen::Loading => {
            c.text("TILTBIT", 312, 234, 7, WHITE);
            c.text("INITIALIZING WORLD", 354, 310, 2, AQUA);
            c.rect(330, 348, 300, 3, 0x28444c);
            c.rect(330, 348, (300. * (t / 1.35).min(1.)) as i32, 3, AQUA);
        }
        Screen::Menu => {
            c.orbits(690., 273., t);
            View::new(690., 285., 53., 2., 2.).showcase(c, t);
            c.text("KINETIC STUDY / 01", 565, 435, 2, MUTED);
            c.rect(565, 465, 250, 1, 0x34505a);
            c.rect(36, 55, 26, 3, AQUA);
            c.text("FIELD STUDIES / 01", 36, 76, 2, AQUA);
            c.logo(34, 105, WHITE);
            c.text("A ROLLING BLOCK PUZZLE", 37, 177, 2, MUTED);
            let labels = [
                "LEVEL SELECT",
                if a.enabled { "SOUND ON" } else { "SOUND OFF" },
                "QUIT",
            ];
            for (i, label) in labels.iter().enumerate() {
                button(c, label, 36, 240 + i as i32 * 52, 260, g.selected == i);
            }
            c.text("ENTER TO SELECT", 36, 430, 2, MUTED);
            c.rect(36, 547, 888, 1, 0x34505a);
            c.text("TILTBIT / 0.4.1", 36, 566, 2, MUTED);
            c.text("LINUX EDITION", 758, 566, 2, MUTED);
        }
        Screen::Levels => {
            c.rect(36, 55, 26, 3, AQUA);
            c.text("FIELD STUDIES / LEVELS", 36, 76, 2, AQUA);
            c.text("SELECT A ROUTE", 36, 120, 4, WHITE);
            for (i, label) in ["01 FIRST LIGHT", "02 ECHO TERRACE", "BACK"]
                .iter()
                .enumerate()
            {
                button(c, label, 36, 240 + i as i32 * 52, 300, g.selected == i);
            }
            c.text("ENTER TO SELECT / ESC BACK", 36, 430, 2, MUTED);
            c.orbits(690., 273., t);
            View::new(690., 285., 53., 2., 2.).showcase(c, t);
        }
        Screen::Map => {
            c.rect(108, 45, 744, 510, 0x10232e);
            c.rect(108, 45, 744, 3, AQUA);
            c.text(
                &format!("{:02} / ROUTE OVERVIEW", level_index() + 1),
                133,
                62,
                2,
                WHITE,
            );
            c.text("TAB TO RETURN", 660, 62, 2, MUTED);
            let (ox, oy, sz) = (150, 108, 15);
            for z in 0..26 {
                for x in 0..44 {
                    if let Some(h) = tile(x, z) {
                        let col = if h > 2. {
                            0x899fbe
                        } else if h > 0. {
                            0x76ad9e
                        } else {
                            0x719b9d
                        };
                        c.rect(ox + x * sz, oy + z * sz, sz - 1, sz - 1, col);
                    }
                }
            }
            for (i, &(x, z)) in spec().gems.iter().enumerate() {
                if !g.gems[i] {
                    c.rect(ox + x * sz + 4, oy + z * sz + 4, 7, 7, GOLD);
                }
            }
            c.rect(
                ox + spec().exit.0 * sz + 3,
                oy + spec().exit.1 * sz + 3,
                9,
                9,
                AQUA,
            );
            c.rect(ox + g.pos.0 * sz + 2, oy + g.pos.1 * sz + 2, 11, 11, WHITE);
            c.text("WHITE / YOU", 133, 515, 1, WHITE);
            c.text("AMBER / SHARDS", 290, 515, 1, GOLD);
            c.text("TEAL / EXIT", 500, 515, 1, AQUA);
        }
        _ => {
            let ((x, z, h), roll) = g.pose();
            let zoom = 1. - (1. - g.dialogue_time).powi(3);
            let scale = 47. + zoom * 75.;
            let ox = g.camera.0 * (1. - zoom) + (MORROW.0 as f32 + 0.5) * zoom;
            let oz = g.camera.1 * (1. - zoom) + (MORROW.1 as f32 + 0.5) * zoom;
            let view = View::new(480., 290. + g.camera.2 * 47. * (1. - zoom), scale, ox, oz);
            view.scene(
                c,
                g.gems,
                false,
                (x, z, h),
                roll,
                t,
                g.balancing,
                g.small,
                g.crack.map(|v| (v.0, v.1)),
                g.talked,
            );
            c.rect(0, 0, 960, 58, INK);
            c.rect(25, 17, 3, 22, AQUA);
            c.text(
                &format!("{:02} / {}", level_index() + 1, district(g.pos.0, g.pos.1)),
                38,
                19,
                2,
                WHITE,
            );
            let count = g.gems.iter().filter(|v| **v).count();
            c.text(&format!("SHARDS {}/5", count), 594, 19, 2, GOLD);
            c.text(&format!("MOVES {}", g.moves), 788, 19, 2, WHITE);
            c.rect(0, 542, 960, 58, INK);
            c.rect(0, 542, 960, 1, 0x34505a);
            c.text("WASD MOVE", 25, 548, 2, MUTED);
            c.text(
                "SHIFT BALANCE",
                178,
                548,
                2,
                if g.balancing { AQUA } else { WHITE },
            );
            c.text("SPACE SURGE", 383, 548, 2, WHITE);
            c.text("TAB MAP", 570, 548, 2, MUTED);
            c.text("ESC PAUSE", 716, 548, 2, MUTED);
            c.text("CHARGE", 25, 580, 1, MUTED);
            c.rect(100, 582, 240, 5, 0x243b45);
            c.rect(
                100,
                582,
                (240. * g.energy) as i32,
                5,
                if g.energy < 0.38 { GOLD } else { AQUA },
            );
            for i in 1..5 {
                c.rect(100 + i * 48, 582, 2, 5, INK);
            }
            c.text("R RESET / M SOUND / F11 FULLSCREEN", 550, 580, 1, MUTED);
            if g.screen == Screen::Game && g.notice > 0. {
                c.rect(235, 486, 490, 38, 0x173b43);
                c.text(g.hint, 252, 496, 2, AQUA);
            } else if g.screen == Screen::Game
                && g.roll.is_none()
                && g.fall.is_none()
                && wall_direction(g.pos).is_some()
            {
                let key = wall_direction(g.pos).unwrap();
                c.rect(270, 486, 420, 38, 0x173b43);
                c.text(&format!("HOLD {} TO CLIMB WALL", key), 287, 496, 2, AQUA);
            } else if g.screen == Screen::Game && g.pos == spec().start && g.moves == 0 {
                c.rect(205, 486, 550, 38, 0x173b43);
                c.text("MOVE WITH WASD / SHIFT AT GAPS", 222, 496, 2, AQUA);
            }
            if g.screen == Screen::Game
                && level_index() == 1
                && (g.pos.0 - MORROW.0).abs() + (g.pos.1 - MORROW.1).abs() <= 3
            {
                c.rect(310, 70, 340, 32, 0x263346);
                c.text("Y / TALK TO MORROW", 326, 76, 2, WHITE);
            }
            if g.screen == Screen::Dialogue {
                let (speaker, face, line1, line2) = DIALOGUE[g.dialogue.min(DIALOGUE.len() - 1)];
                portrait(c, face, speaker, zoom);
                c.rect(54, 408, 852, 151, 0x10232e);
                c.rect(54, 408, 852, 3, AQUA);
                c.rect(75, 389, 160, 29, 0x31535c);
                c.text(speaker, 86, 392, 2, WHITE);
                c.text(line1, 80, 440, 2, WHITE);
                c.text(line2, 80, 469, 2, WHITE);
                c.text("ENTER / NEXT", 728, 523, 1, AQUA);
                c.text("ESC / CLOSE", 80, 523, 1, MUTED);
            }
            if g.fall.is_some() {
                let p = g.fall.unwrap().1;
                if p > 0.72 {
                    c.veil(INK, ((p - 0.72) / 0.28).min(1.));
                }
            }
            if g.screen == Screen::Pause || g.screen == Screen::Victory {
                c.rect(300, 165, 360, 260, 0x10232e);
                c.rect(300, 165, 360, 3, AQUA);
                c.text(
                    if g.screen == Screen::Pause {
                        "PAUSED"
                    } else {
                        "LEVEL CLEAR"
                    },
                    324,
                    190,
                    3,
                    WHITE,
                );
                let labels: &[&str] = if g.screen == Screen::Pause {
                    &["RESUME", "RESTART", "MAIN MENU"]
                } else {
                    &["REPLAY", "MAIN MENU"]
                };
                for (i, label) in labels.iter().enumerate() {
                    button(c, label, 324, 235 + i as i32 * 53, 312, g.selected == i);
                }
            }
        }
    }
}
fn error() -> String {
    unsafe {
        CStr::from_ptr(sdl::SDL_GetError())
            .to_string_lossy()
            .into_owned()
    }
}
fn run() -> Result<(), String> {
    unsafe {
        if sdl::SDL_Init(0x20 | 0x10 | 0x4000) != 0 {
            return Err(error());
        }
        let window = sdl::SDL_CreateWindow(
            b"Tiltbit\0".as_ptr().cast(),
            0x2fff0000,
            0x2fff0000,
            1280,
            800,
            0x24,
        );
        if window.is_null() {
            sdl::SDL_Quit();
            return Err(error());
        }
        let mut renderer = sdl::SDL_CreateRenderer(window, -1, 0x6);
        if renderer.is_null() {
            renderer = sdl::SDL_CreateRenderer(window, -1, 1);
        }
        if renderer.is_null() {
            sdl::SDL_DestroyWindow(window);
            sdl::SDL_Quit();
            return Err(error());
        }
        sdl::SDL_RenderSetLogicalSize(renderer, W as i32, H as i32);
        let texture = sdl::SDL_CreateTexture(renderer, 0x16362004, 1, RW as i32, RH as i32);
        if texture.is_null() {
            sdl::SDL_DestroyRenderer(renderer);
            sdl::SDL_DestroyWindow(window);
            sdl::SDL_Quit();
            return Err(error());
        }
        let mut canvas = Canvas::new();
        let mut game = Game::new();
        let mut audio = Audio::new();
        let capture = std::env::var("TILTBIT_CAPTURE").ok();
        if let Some(ref target) = capture {
            if target != "menu" {
                if target != "game" {
                    set_level(1);
                }
                game.reset();
                match target.as_str() {
                    "level2" => (),
                    "dialogue" => {
                        game.pos = (8, 14);
                        game.screen = Screen::Dialogue;
                        game.dialogue = 1;
                        game.dialogue_time = 1.;
                    }
                    "climb" => {
                        game.pos = (15, 14);
                        game.balancing = true;
                        game.roll = Some((
                            Traverse {
                                dx: 1,
                                dz: 0,
                                distance: 1,
                                dh: 4.,
                                cost: 0.,
                            },
                            0.5,
                        ));
                    }
                    "shrink" => {
                        game.pos = MORSEL;
                        game.eaten = true;
                        game.small = 0.82;
                    }
                    "fall" => {
                        game.fall = Some(((1, 0), 0.55, 0.));
                    }
                    _ => (),
                }
                game.camera = (
                    game.pos.0 as f32 + 2.7,
                    game.pos.1 as f32 - 1.3,
                    tile(game.pos.0, game.pos.1).unwrap_or(0.),
                );
            }
        }
        let start = Instant::now();
        let mut prev = start;
        let mut running = true;
        let mut focused = false;
        let mut fullscreen = false;
        while running {
            let now = Instant::now();
            let dt = (now - prev).as_secs_f32().min(0.05);
            prev = now;
            let t = (now - start).as_secs_f32();
            let mut ev = sdl::Event { bytes: [0; 56] };
            while sdl::SDL_PollEvent(&mut ev) != 0 {
                let kind = u32::from_ne_bytes(ev.bytes[0..4].try_into().unwrap());
                match kind {
                    0x100 => running = false,
                    0x300
                        if ev.bytes[13] == 0
                            && i32::from_ne_bytes(ev.bytes[20..24].try_into().unwrap())
                                == 1073741892 =>
                    {
                        let next = !fullscreen;
                        if sdl::SDL_SetWindowFullscreen(window, if next { 0x1001 } else { 0 }) == 0
                        {
                            fullscreen = next;
                        }
                    }
                    0x300 | 0x301 => {
                        if ev.bytes[13] == 0 {
                            let key = i32::from_ne_bytes(ev.bytes[20..24].try_into().unwrap());
                            running = running && game.key(key, kind == 0x300, &mut audio);
                        }
                    }
                    0x200 if ev.bytes[12] == 12 => {
                        focused = true;
                    }
                    0x200 if ev.bytes[12] == 13 && focused && capture.is_none() => {
                        focused = false;
                        game.held = None;
                        game.balancing = false;
                        if game.screen == Screen::Game {
                            game.screen = Screen::Pause;
                            game.selected = 0;
                        }
                    }
                    0x401 if ev.bytes[16] == 1 && game.count() > 0 => {
                        let x = i32::from_ne_bytes(ev.bytes[20..24].try_into().unwrap());
                        let y = i32::from_ne_bytes(ev.bytes[24..28].try_into().unwrap());
                        let (bx, by, bw, spacing) =
                            if game.screen == Screen::Menu || game.screen == Screen::Levels {
                                (36, 240, 300, 52)
                            } else {
                                (324, 235, 312, 53)
                            };
                        for i in 0..game.count() {
                            let yy = by + i as i32 * spacing;
                            if x >= bx && x < bx + bw && y >= yy && y < yy + 42 {
                                game.selected = i;
                                running = game.activate(&mut audio);
                                break;
                            }
                        }
                    }
                    _ => (),
                }
            }
            if game.screen == Screen::Loading && t >= 1.35 {
                game.screen = Screen::Menu;
                audio.cue(0);
            }
            game.update(dt, &mut audio);
            audio.pump(game.screen == Screen::Game);
            draw(&mut canvas, &game, t, &audio);
            if let Some(ref target) = capture {
                if (target == "menu" && game.screen == Screen::Menu) || target != "menu" {
                    let mut data = format!("P6\n{} {}\n255\n", RW, RH).into_bytes();
                    for &p in &canvas.pixels {
                        data.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, p as u8]);
                    }
                    if let Ok(path) = std::env::var("TILTBIT_CAPTURE_PATH") {
                        let _ = std::fs::write(path, data);
                    }
                    running = false;
                }
            }
            sdl::SDL_UpdateTexture(
                texture,
                null(),
                canvas.pixels.as_ptr().cast(),
                (RW * 4) as i32,
            );
            sdl::SDL_RenderClear(renderer);
            sdl::SDL_RenderCopy(renderer, texture, null(), null());
            sdl::SDL_RenderPresent(renderer);
            let elapsed = now.elapsed();
            if elapsed < Duration::from_millis(16) {
                std::thread::sleep(Duration::from_millis(16) - elapsed);
            }
        }
        drop(audio);
        sdl::SDL_DestroyTexture(texture);
        sdl::SDL_DestroyRenderer(renderer);
        sdl::SDL_DestroyWindow(window);
        sdl::SDL_Quit();
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("Tiltbit could not start: {e}");
        std::process::exit(1);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn level_is_connected_with_balance() {
        let mut seen = std::collections::HashSet::new();
        let mut q = std::collections::VecDeque::from([spec().start]);
        while let Some((x, z)) = q.pop_front() {
            if !seen.insert((x, z)) {
                continue;
            }
            for dir in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(m) = traverse((x, z), dir, true, 1.) {
                    let p = (x + m.dx * m.distance, z + m.dz * m.distance);
                    if !seen.contains(&p) {
                        q.push_back(p);
                    }
                }
            }
        }
        assert!(seen.contains(&spec().exit));
        for gem in spec().gems {
            assert!(seen.contains(&gem), "{gem:?} unreachable");
        }
    }
    #[test]
    fn falling_returns_to_the_last_hidden_checkpoint() {
        set_level(0);
        let mut a = Audio::new();
        let mut g = Game::new();
        g.reset();
        g.pos = (15, 20);
        g.step(1, 0, &mut a);
        for _ in 0..10 {
            g.update(0.05, &mut a);
        }
        assert_eq!(g.checkpoint, (16, 20));
        g.pos = (10, 20);
        g.step(1, 0, &mut a);
        assert!(g.fall.is_some());
        assert!(g.crack.is_some());
        for _ in 0..20 {
            g.update(0.05, &mut a);
        }
        assert_eq!(g.pos, (16, 20));
        assert!(g.fall.is_none());
    }
    #[test]
    fn second_level_route_and_tall_walls() {
        set_level(1);
        assert_eq!(traverse((15, 14), (1, 0), false, 1.).unwrap().dh, 4.);
        assert_eq!(traverse((15, 14), (1, 0), true, 0.).unwrap().dh, 4.);
        assert!(traverse((8, 13), (1, 0), true, 1.).is_none());
        let mut seen = std::collections::HashSet::new();
        let mut q = std::collections::VecDeque::from([spec().start]);
        while let Some((x, z)) = q.pop_front() {
            if !seen.insert((x, z)) {
                continue;
            }
            for dir in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(m) = traverse((x, z), dir, true, 1.) {
                    let p = (x + m.dx * m.distance, z + m.dz * m.distance);
                    if !seen.contains(&p) {
                        q.push_back(p);
                    }
                }
            }
        }
        assert!(seen.contains(&spec().exit));
        for g in spec().gems {
            assert!(seen.contains(&g));
        }
        set_level(0);
    }
    #[test]
    fn ascent_lifts_before_crossing_the_wall() {
        set_level(1);
        let mut g = Game::new();
        g.pos = (15, 14);
        g.roll = Some((
            Traverse {
                dx: 1,
                dz: 0,
                distance: 1,
                dh: 4.,
                cost: 0.,
            },
            0.5,
        ));
        let ((x, _, h), rot) = g.pose();
        assert_eq!(x, 15.5);
        assert!(h > 0. && h < 4.);
        assert!(rot.is_none());
        g.roll = Some((
            Traverse {
                dx: 1,
                dz: 0,
                distance: 1,
                dh: 4.,
                cost: 0.,
            },
            0.8,
        ));
        assert_eq!(g.pose().0 .2, 4.);
        set_level(0);
    }
    #[test]
    fn gaps_require_charge_and_walls_auto_climb() {
        assert!(traverse((10, 20), (1, 0), false, 1.).is_none());
        assert_eq!(traverse((10, 20), (1, 0), true, 1.).unwrap().distance, 2);
        assert_eq!(traverse((18, 10), (0, -1), false, 1.).unwrap().dh, 2.);
        assert_eq!(traverse((18, 10), (0, -1), true, 1.).unwrap().dh, 2.);
        assert!(traverse((18, 10), (0, -1), true, 0.1).is_some());
        assert!(surge((8, 20), (1, 0), 1.).is_none());
        assert_eq!(surge(spec().start, (1, 0), 1.).unwrap().distance, 3);
        assert!(surge(spec().start, (1, 0), 0.2).is_none());
    }
}
