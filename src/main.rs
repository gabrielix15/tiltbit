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
}
struct Game {
    screen: Screen,
    selected: usize,
    pos: (i32, i32),
    gems: [bool; 3],
    moves: u32,
    roll: Option<(i32, i32, f32, f32)>,
    held: Option<(i32, i32)>,
    repeat: f32,
    notice: f32,
}
impl Game {
    fn new() -> Self {
        Self {
            screen: Screen::Loading,
            selected: 0,
            pos: (1, 6),
            gems: [false; 3],
            moves: 0,
            roll: None,
            held: None,
            repeat: 0.,
            notice: 0.,
        }
    }
    fn reset(&mut self) {
        self.pos = (1, 6);
        self.gems = [false; 3];
        self.moves = 0;
        self.roll = None;
        self.held = None;
        self.notice = 0.;
        self.screen = Screen::Game;
        self.selected = 0;
    }
    fn step(&mut self, dx: i32, dz: i32, a: &mut Audio) {
        if self.roll.is_some() {
            return;
        }
        let (x, z) = (self.pos.0 + dx, self.pos.1 + dz);
        let h = tile(self.pos.0, self.pos.1).unwrap();
        if let Some(nh) = tile(x, z) {
            if (nh - h).abs() > 1.01 {
                return;
            }
            if (x, z) == (10, 1) && self.gems.iter().any(|g| !*g) {
                self.notice = 2.;
                a.cue(2);
                return;
            }
            self.roll = Some((dx, dz, 0., nh - h));
            self.moves += 1;
            a.cue(1);
        } else {
            self.notice = 1.;
            a.cue(2);
        }
    }
    fn update(&mut self, dt: f32, a: &mut Audio) {
        self.notice = (self.notice - dt).max(0.);
        if self.screen != Screen::Game {
            return;
        }
        if let Some((dx, dz, p, dh)) = self.roll {
            let p = p + dt / 0.18;
            if p >= 1. {
                self.pos.0 += dx;
                self.pos.1 += dz;
                self.roll = None;
                for (i, &g) in GEMS.iter().enumerate() {
                    if self.pos == g && !self.gems[i] {
                        self.gems[i] = true;
                        a.cue(4);
                    }
                }
                if self.pos == (10, 1) && self.gems.iter().all(|g| *g) {
                    self.screen = Screen::Victory;
                    self.held = None;
                    self.selected = 0;
                    a.cue(3);
                }
            } else {
                self.roll = Some((dx, dz, p, dh));
            }
        }
        self.repeat -= dt;
        if self.roll.is_none() && self.repeat <= 0. {
            if let Some((dx, dz)) = self.held {
                self.step(dx, dz, a);
                self.repeat = 0.19;
            }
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
        if !down {
            if dir.is_some() && self.held == dir {
                self.held = None;
            }
            return true;
        }
        if self.screen == Screen::Game {
            if let Some((dx, dz)) = dir {
                self.held = Some((dx, dz));
                self.repeat = 0.18;
                self.step(dx, dz, a);
            } else if key == 27 {
                self.screen = Screen::Pause;
                self.selected = 0;
                self.held = None;
                a.cue(0);
            } else if key == 114 {
                self.reset();
                a.cue(0);
            } else if key == 109 {
                a.enabled = !a.enabled;
                a.cue(0);
            }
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
            View::new(690., 280. + (t * 1.5).sin() * 3., 36.).scene(
                c,
                [false; 3],
                (2.5, 6.5, 0.),
                None,
                t,
            );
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
            c.text("TILTBIT / 0.1", 36, 566, 2, MUTED);
            c.text("LINUX EDITION", 758, 566, 2, MUTED);
        }
        _ => {
            let (dx, dz, p, dh) = g.roll.unwrap_or((0, 0, 0., 0.));
            let (x, z) = (g.pos.0, g.pos.1);
            let h = tile(x, z).unwrap_or(0.);
            let roll = if g.roll.is_some() {
                Some((dx, dz, p))
            } else {
                None
            };
            View::new(480., 290., 51.).scene(
                c,
                g.gems,
                (x as f32 + 0.5, z as f32 + 0.5, h + dh * p),
                roll,
                t,
            );
            c.rect(0, 0, 960, 57, INK);
            c.rect(25, 17, 3, 22, AQUA);
            c.text("01 / FIRST LIGHT", 38, 20, 2, WHITE);
            let count = g.gems.iter().filter(|v| **v).count();
            c.text(&format!("SHARDS {}/3", count), 526, 20, 2, GOLD);
            c.text(&format!("MOVES {}", g.moves), 750, 20, 2, WHITE);
            c.rect(0, 548, 960, 52, INK);
            c.text("WASD / ARROWS MOVE", 25, 566, 2, MUTED);
            c.text("R RESET", 354, 566, 2, MUTED);
            c.text("ESC PAUSE", 530, 566, 2, MUTED);
            c.text("M SOUND", 748, 566, 2, MUTED);
            if g.notice > 0. {
                let msg = if g.pos.0 == 10 || g.gems.iter().any(|v| !*v) {
                    "COLLECT ALL SHARDS TO EXIT"
                } else {
                    "PATH BLOCKED"
                };
                c.rect(280, 493, 400, 32, 0x173b43);
                c.text(msg, 300, 503, 2, AQUA);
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
            W as i32,
            H as i32,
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
        let texture = sdl::SDL_CreateTexture(renderer, 0x16362004, 1, W as i32, H as i32);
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
                    0x300 | 0x301 => {
                        if ev.bytes[13] == 0 {
                            let key = i32::from_ne_bytes(ev.bytes[20..24].try_into().unwrap());
                            running = running && game.key(key, kind == 0x300, &mut audio);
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
                    let mut data = format!("P6\n{} {}\n255\n", W, H).into_bytes();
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
                (W * 4) as i32,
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
    fn level_is_connected() {
        let mut seen = std::collections::HashSet::new();
        let mut q = std::collections::VecDeque::from([(1, 6)]);
        while let Some((x, z)) = q.pop_front() {
            if !seen.insert((x, z)) {
                continue;
            }
            let h = tile(x, z).unwrap();
            for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                if let Some(nh) = tile(x + dx, z + dz) {
                    if (nh - h).abs() <= 1. && !seen.contains(&(x + dx, z + dz)) {
                        q.push_back((x + dx, z + dz));
                    }
                }
            }
        }
        assert!(seen.contains(&(10, 1)));
        for gem in GEMS {
            assert!(seen.contains(&gem));
        }
    }
}
