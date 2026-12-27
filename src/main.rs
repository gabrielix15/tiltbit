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
}
impl Game {
    fn new() -> Self {
        Self {
            screen: Screen::Loading,
            selected: 0,
            pos: START,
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
            camera: (START.0 as f32 + 2.7, START.1 as f32 - 1.3, 0.),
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
        if self.roll.is_some() {
            return;
        }
        self.facing = (dx, dz);
        if (self.pos.0 + dx, self.pos.1 + dz) == EXIT && self.gems.iter().any(|g| !*g) {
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
            let wall = tile(self.pos.0 + dx, self.pos.1 + dz).map_or(false, |n| n - h == 2.);
            self.message(if self.balancing && self.energy < 0.38 {
                "BALANCE LOW - RELEASE SHIFT"
            } else if wall {
                "HOLD SHIFT TO CLIMB"
            } else if can_lean(self.pos, (dx, dz)) {
                "HOLD SHIFT TO CROSS A GAP"
            } else {
                "PATH BLOCKED"
            });
        }
    }
    fn update(&mut self, dt: f32, a: &mut Audio) {
        self.notice = (self.notice - dt).max(0.);
        if self.screen != Screen::Game {
            return;
        }
        if let Some((m, p)) = self.roll {
            let p = p + dt / if m.distance == 3 { 0.54 } else { 0.23 };
            if p >= 1. {
                self.pos.0 += m.dx * m.distance;
                self.pos.1 += m.dz * m.distance;
                self.roll = None;
                for (i, &g) in GEMS.iter().enumerate() {
                    let passed = self.pos == g
                        || (m.distance == 3
                            && (1..=3)
                                .any(|n| (self.pos.0 - m.dx * n, self.pos.1 - m.dz * n) == g));
                    if passed && !self.gems[i] {
                        self.gems[i] = true;
                        a.cue(4);
                    }
                }
                if self.pos == EXIT && self.gems.iter().all(|g| *g) {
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
        if PADS.contains(&self.pos) && self.roll.is_none() {
            self.energy = (self.energy + dt * 0.65).min(1.);
        }
        let leaning = self.balancing && self.roll.is_none() && can_lean(self.pos, self.facing);
        if leaning {
            self.energy = (self.energy - dt * 0.055).max(0.);
        } else if !self.balancing {
            self.energy = (self.energy + dt * 0.20).min(1.);
        }
        let (x, z, h) = self.position();
        let rot = self.roll.map(|(m, p)| {
            if m.distance == 3 {
                (m.dx, m.dz, (p * 3.).fract())
            } else {
                (m.dx, m.dz, p)
            }
        });
        let (x, z, h) = visual_center(x, z, h, rot);
        let k = 1. - (-dt * 5.).exp();
        self.camera.0 += (x + 2.2 - self.camera.0) * k;
        self.camera.1 += (z - 2.2 - self.camera.1) * k;
        self.camera.2 += (h - self.camera.2) * k;
    }
    fn position(&self) -> (f32, f32, f32) {
        let (x, z) = (self.pos.0, self.pos.1);
        let h = tile(x, z).unwrap_or(0.);
        if let Some((m, p)) = self.roll {
            if m.distance == 3 {
                let completed = (p * 3.).floor().min(2.);
                return (
                    x as f32 + 0.5 + m.dx as f32 * completed,
                    z as f32 + 0.5 + m.dz as f32 * completed,
                    h,
                );
            }
            let extra = (m.distance - 1) as f32 * p;
            let lift = if m.cost > 0. {
                (std::f32::consts::PI * p).sin() * 0.55
            } else {
                0.
            };
            (
                x as f32 + 0.5 + m.dx as f32 * extra,
                z as f32 + 0.5 + m.dz as f32 * extra,
                h + m.dh * p + lift,
            )
        } else {
            (x as f32 + 0.5, z as f32 + 0.5, h)
        }
    }
    fn activate(&mut self, a: &mut Audio) -> bool {
        match self.screen {
            Screen::Menu => match self.selected {
                0 => {
                    self.reset();
                    a.cue(0);
                }
                1 => {
                    a.enabled = !a.enabled;
                    a.cue(0);
                }
                _ => return false,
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
            Screen::Menu | Screen::Pause => 3,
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
            } else if key == 32 {
                if self.roll.is_none() {
                    if let Some(m) = surge(self.pos, self.facing, self.energy) {
                        if (1..=3).any(|n| (self.pos.0 + m.dx * n, self.pos.1 + m.dz * n) == EXIT)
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
                "PLAY LEVEL 01",
                if a.enabled { "SOUND ON" } else { "SOUND OFF" },
                "QUIT",
            ];
            for (i, label) in labels.iter().enumerate() {
                button(c, label, 36, 240 + i as i32 * 52, 260, g.selected == i);
            }
            c.text("ENTER TO SELECT", 36, 430, 2, MUTED);
            c.rect(36, 547, 888, 1, 0x34505a);
            c.text("TILTBIT / 0.3", 36, 566, 2, MUTED);
            c.text("LINUX EDITION", 758, 566, 2, MUTED);
        }
        Screen::Map => {
            c.rect(108, 45, 744, 510, 0x10232e);
            c.rect(108, 45, 744, 3, AQUA);
            c.text("01 / ROUTE OVERVIEW", 133, 62, 2, WHITE);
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
            for (i, &(x, z)) in GEMS.iter().enumerate() {
                if !g.gems[i] {
                    c.rect(ox + x * sz + 4, oy + z * sz + 4, 7, 7, GOLD);
                }
            }
            c.rect(ox + EXIT.0 * sz + 3, oy + EXIT.1 * sz + 3, 9, 9, AQUA);
            c.rect(ox + g.pos.0 * sz + 2, oy + g.pos.1 * sz + 2, 11, 11, WHITE);
            c.text("WHITE / YOU", 133, 515, 1, WHITE);
            c.text("AMBER / SHARDS", 290, 515, 1, GOLD);
            c.text("TEAL / EXIT", 500, 515, 1, AQUA);
        }
        _ => {
            let (x, z, h) = g.position();
            let roll = if let Some((m, p)) = g.roll {
                Some((
                    m.dx,
                    m.dz,
                    if m.distance == 3 { (p * 3.).fract() } else { p },
                ))
            } else if g.balancing && g.energy > 0. && can_lean(g.pos, g.facing) {
                Some((g.facing.0, g.facing.1, 0.5))
            } else {
                None
            };
            let scale = 47.;
            View::new(
                480.,
                290. + g.camera.2 * scale,
                scale,
                g.camera.0,
                g.camera.1,
            )
            .scene(c, g.gems, false, (x, z, h), roll, t, g.balancing);
            c.rect(0, 0, 960, 58, INK);
            c.rect(25, 17, 3, 22, AQUA);
            c.text(
                &format!("01 / {}", district(g.pos.0, g.pos.1)),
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
            } else if g.screen == Screen::Game && g.pos == START && g.moves == 0 {
                c.rect(205, 486, 550, 38, 0x173b43);
                c.text("COLLECT SHARDS / HOLD SHIFT AT GAPS", 222, 496, 2, AQUA);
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
        if capture.as_deref() == Some("game") {
            game.reset();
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
                        let (bx, by, bw, spacing) = if game.screen == Screen::Menu {
                            (36, 240, 260, 52)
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
                if (target == "menu" && game.screen == Screen::Menu) || target == "game" {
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
        let mut q = std::collections::VecDeque::from([START]);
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
        assert!(seen.contains(&EXIT));
        for gem in GEMS {
            assert!(seen.contains(&gem), "{gem:?} unreachable");
        }
    }
    #[test]
    fn gaps_and_walls_require_charge() {
        assert!(traverse((10, 20), (1, 0), false, 1.).is_none());
        assert_eq!(traverse((10, 20), (1, 0), true, 1.).unwrap().distance, 2);
        assert!(traverse((18, 10), (0, -1), false, 1.).is_none());
        assert_eq!(traverse((18, 10), (0, -1), true, 1.).unwrap().dh, 2.);
        assert!(traverse((18, 10), (0, -1), true, 0.1).is_none());
        assert!(surge((8, 20), (1, 0), 1.).is_none());
        assert_eq!(surge(START, (1, 0), 1.).unwrap().distance, 3);
        assert!(surge(START, (1, 0), 0.2).is_none());
    }
}
