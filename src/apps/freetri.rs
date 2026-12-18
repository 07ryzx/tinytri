use crate::fb::Framebuffer;
use crate::window::{vk, WindowMode, WindowOptions};
use crate::Window;

pub const W: usize = 1280;
pub const H: usize = 720;
const WORLD_W: f32 = 3200.0;
const GROUND_Y: f32 = 560.0;
const SKY: u32 = 0xFFF4F2EC;
const INK: u32 = 0xFF1C1C1E;
const MUTED: u32 = 0xFF8A8A86;
const PLAYER_W: f32 = 26.0;
const PLAYER_H: f32 = 38.0;
const RUN_SPEED: f32 = 330.0;
const ACCEL_GROUND: f32 = 3000.0;
const ACCEL_AIR: f32 = 2300.0;
const AIR_DRAG: f32 = 1400.0;
const GRAVITY: f32 = 2200.0;
const JUMP_VEL: f32 = -780.0;
const COYOTE: f32 = 0.1;
const JUMP_BUFFER: f32 = 0.12;
const STEP: f32 = 1.0 / 120.0;

#[derive(Clone, Copy)]
struct Solid {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Solid {
    fn overlaps(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        x < self.x + self.w && x + w > self.x && y < self.y + self.h && y + h > self.y
    }
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub jump_pressed: bool,
}

struct Player {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    on_ground: bool,
    coyote: f32,
    jump_buffer: f32,
    facing: f32,
}

impl Player {
    fn new() -> Player {
        Player {
            x: 70.0,
            y: GROUND_Y - PLAYER_H,
            vx: 0.0,
            vy: 0.0,
            on_ground: true,
            coyote: COYOTE,
            jump_buffer: 0.0,
            facing: 1.0,
        }
    }
}

pub struct Game {
    pub fb: Framebuffer,
    player: Player,
    prev_pos: (f32, f32),
    alpha: f32,
    acc: f32,
    solids: Vec<Solid>,
    camera: f32,
}

impl Game {
    pub fn new(w: usize, h: usize) -> Game {
        let mut solids = Vec::new();
        let ground = [(0.0, 1010.0), (1180.0, 1900.0), (2090.0, 3200.0)];
        for (x0, x1) in ground {
            solids.push(Solid { x: x0, y: GROUND_Y, w: x1 - x0, h: 160.0 });
        }
        let slabs = [
            (300.0, 430.0, 160.0),
            (640.0, 340.0, 140.0),
            (1150.0, 420.0, 180.0),
            (1500.0, 330.0, 150.0),
            (1760.0, 250.0, 150.0),
            (2200.0, 420.0, 200.0),
            (2600.0, 330.0, 160.0),
        ];
        for (x, y, w) in slabs {
            solids.push(Solid { x, y, w, h: 18.0 });
        }
        Game {
            fb: Framebuffer::new(w, h),
            player: Player::new(),
            prev_pos: (70.0, GROUND_Y - PLAYER_H),
            alpha: 0.0,
            acc: 0.0,
            solids,
            camera: 0.0,
        }
    }

    pub fn restart(&mut self) {
        self.player = Player::new();
        self.prev_pos = (self.player.x, self.player.y);
        self.alpha = 0.0;
        self.acc = 0.0;
        self.camera = 0.0;
    }

    fn advance(&mut self, dt: f32, input: Input) {
        let dt = dt.clamp(0.0, 0.1);
        if input.jump_pressed {
            self.player.jump_buffer = JUMP_BUFFER;
        }
        self.prev_pos = (self.player.x, self.player.y);
        self.acc += dt;
        let mut steps = 0usize;
        let mut press = input.jump_pressed;
        while self.acc >= STEP && steps < 12 {
            let sub = Input { jump_pressed: press, ..input };
            press = false;
            self.step(STEP, sub);
            self.acc -= STEP;
            steps += 1;
            if self.player.y > H as f32 + 220.0 {
                self.restart();
                return;
            }
        }
        if steps == 12 {
            self.acc = 0.0;
        }
        self.alpha = (self.acc / STEP).clamp(0.0, 1.0);
        let target = (self.player.x + PLAYER_W * 0.5 - W as f32 * 0.5).clamp(0.0, WORLD_W - W as f32);
        self.camera += (target - self.camera) * (1.0 - (-14.0 * dt).exp());
    }

    fn step(&mut self, dt: f32, input: Input) {
        let p = &mut self.player;
        let dir = (input.right as i32 - input.left as i32) as f32;
        if dir != 0.0 {
            let accel = if p.on_ground { ACCEL_GROUND } else { ACCEL_AIR };
            p.vx += dir * accel * dt;
            p.facing = dir;
            if p.vx.abs() > RUN_SPEED {
                p.vx = p.vx.signum() * RUN_SPEED;
            }
        } else if p.on_ground {
            p.vx = 0.0;
        } else {
            let drag = AIR_DRAG * dt;
            p.vx = if p.vx.abs() <= drag { 0.0 } else { p.vx - p.vx.signum() * drag };
        }

        if input.jump_pressed {
            p.jump_buffer = JUMP_BUFFER;
        }
        p.jump_buffer = (p.jump_buffer - dt).max(0.0);
        p.coyote = if p.on_ground { COYOTE } else { (p.coyote - dt).max(0.0) };
        if p.jump_buffer > 0.0 && p.coyote > 0.0 {
            p.vy = JUMP_VEL;
            p.on_ground = false;
            p.coyote = 0.0;
            p.jump_buffer = 0.0;
        }
        if !input.jump && p.vy < -260.0 {
            p.vy += GRAVITY * 1.8 * dt;
        }
        p.vy = (p.vy + GRAVITY * dt).min(1400.0);

        let dx = p.vx * dt;
        p.x += dx;
        for s in &self.solids {
            if s.overlaps(p.x, p.y, PLAYER_W, PLAYER_H) {
                if dx > 0.0 {
                    p.x = s.x - PLAYER_W;
                } else if dx < 0.0 {
                    p.x = s.x + s.w;
                }
                p.vx = 0.0;
            }
        }
        p.x = p.x.clamp(0.0, WORLD_W - PLAYER_W);

        let dy = p.vy * dt;
        p.y += dy;
        let was_ground = p.on_ground;
        p.on_ground = false;
        for s in &self.solids {
            if s.overlaps(p.x, p.y, PLAYER_W, PLAYER_H) {
                if dy > 0.0 {
                    p.y = s.y - PLAYER_H;
                    p.on_ground = true;
                } else if dy < 0.0 {
                    p.y = s.y + s.h;
                }
                p.vy = 0.0;
            }
        }
        if was_ground && !p.on_ground && p.vy >= 0.0 {
            if self.solids.iter().any(|s| {
                (p.x + PLAYER_W > s.x) && (p.x < s.x + s.w) && ((p.y + PLAYER_H) - s.y).abs() < 0.75
            }) {
                p.on_ground = true;
            }
        }
    }

    pub fn frame(&mut self, win: &mut Window, dt: f32) -> bool {
        if !win.pump() {
            return false;
        }
        if win.key_pressed(vk::R) {
            self.restart();
        }
        let input = Input {
            left: win.key_down(vk::A) || win.key_down(vk::LEFT),
            right: win.key_down(vk::D) || win.key_down(vk::RIGHT),
            jump: win.key_down(vk::SPACE) || win.key_down(vk::W) || win.key_down(vk::UP),
            jump_pressed: win.key_pressed(vk::SPACE) || win.key_pressed(vk::W) || win.key_pressed(vk::UP),
        };
        self.advance(dt, input);
        self.render();
        true
    }

    fn render(&mut self) {
        let fb = &mut self.fb;
        fb.clear(SKY);
        let sx = fb.w as f32 / W as f32;
        let sy = fb.h as f32 / H as f32;
        let cam = self.camera;

        for s in &self.solids {
            let x = ((s.x - cam) * sx).round() as i32;
            let y = (s.y * sy).round() as i32;
            let sw = (s.w * sx).round() as i32;
            let sh = (s.h * sy).round() as i32;
            if x + sw < 0 || x > fb.w as i32 {
                continue;
            }
            fb.fill_rect(x, y, sw, sh, INK);
        }

        let a = self.alpha;
        let rx = self.prev_pos.0 + (self.player.x - self.prev_pos.0) * a;
        let ry = self.prev_pos.1 + (self.player.y - self.prev_pos.1) * a;
        let px = ((rx - cam) * sx).round() as i32;
        let py = (ry * sy).round() as i32;
        let pw = (PLAYER_W * sx).round() as i32;
        let ph = (PLAYER_H * sy).round() as i32;
        fb.fill_rect(px, py, pw, ph, INK);
        let eye_x = if self.player.facing >= 0.0 { px + pw - 8 } else { px + 4 };
        fb.fill_rect(eye_x, py + 9, 4, 4, SKY);

        fb.draw_text(24, 20, 2, "freetri", INK);
        let hint = "a d / arrows  space jump  r reset";
        let hw = Framebuffer::text_width(hint, 1);
        fb.draw_text(fb.w as i32 - hw - 24, 26, 1, hint, MUTED);
    }
}

pub fn window_options() -> WindowOptions {
    WindowOptions {
        width: W,
        height: H,
        mode: WindowMode::Windowed,
        resizable: true,
        maximized: false,
        always_on_top: false,
        present: crate::window::PresentMode::Auto,
    }
}

pub fn run() {
    let mut win = Window::new("freetri", window_options());
    let mut game = Game::new(W, H);
    let mut last = std::time::Instant::now();
    let cap: usize = std::env::var("TINYTRI_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX);
    let mut frames = 0usize;
    loop {
        let start = std::time::Instant::now();
        let dt = (start - last).as_secs_f32().min(0.05);
        last = start;
        if !game.frame(&mut win, dt) {
            break;
        }
        win.present(&game.fb);
        frames += 1;
        if frames >= cap {
            break;
        }
        crate::window::wait_frame(start, 60.0);
    }
}

#[cfg(target_arch = "wasm32")]
pub mod web {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static APP: RefCell<Option<(Window, Game)>> = const { RefCell::new(None) };
    }

    #[no_mangle]
    pub extern "C" fn tt_freetri_frame(dt_ms: f32) -> i32 {
        APP.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                let win = Window::new("freetri", window_options());
                *slot = Some((win, Game::new(W, H)));
            }
            let (win, game) = slot.as_mut().unwrap();
            let dt = (dt_ms * 0.001).clamp(0.0, 0.05);
            if !game.frame(win, dt) {
                return 0;
            }
            win.present(&game.fb);
            1
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_lands_and_stays_on_ground() {
        let mut g = Game::new(W, H);
        for _ in 0..300 {
            g.step(STEP, Input::default());
        }
        assert!(g.player.on_ground, "player should land");
        assert!((g.player.y - (GROUND_Y - PLAYER_H)).abs() < 2.0, "y {}", g.player.y);
    }

    #[test]
    fn jump_lifts_off_ground() {
        let mut g = Game::new(W, H);
        for _ in 0..120 {
            g.step(STEP, Input::default());
        }
        let start = g.player.y;
        let input = Input { jump: true, jump_pressed: true, ..Input::default() };
        g.step(STEP, input);
        assert!(g.player.vy < 0.0, "vy {}", g.player.vy);
        for _ in 0..20 {
            g.step(STEP, Input { jump: true, ..Input::default() });
        }
        assert!(g.player.y < start - 20.0, "player should rise");
    }

    #[test]
    fn grounded_at_sixty_hz_frames() {
        let mut g = Game::new(W, H);
        for _ in 0..60 {
            g.advance(1.0 / 60.0, Input::default());
        }
        assert!(g.player.on_ground, "must still be grounded after multi-step frames");
        let start_y = g.player.y;
        g.advance(1.0 / 60.0, Input { jump: true, jump_pressed: true, ..Input::default() });
        for _ in 0..10 {
            g.advance(1.0 / 60.0, Input { jump: true, ..Input::default() });
        }
        assert!(g.player.y < start_y - 30.0, "jump must lift at 60hz, y {}", g.player.y);
    }

    #[test]
    fn release_stops_without_sliding() {
        let mut g = Game::new(W, H);
        for _ in 0..30 {
            g.advance(1.0 / 60.0, Input::default());
        }
        for _ in 0..20 {
            g.advance(1.0 / 60.0, Input { right: true, ..Input::default() });
        }
        let release_x = g.player.x;
        for _ in 0..30 {
            g.advance(1.0 / 60.0, Input::default());
        }
        let drift = g.player.x - release_x;
        assert!(drift < 24.0, "drift after release {drift}");
        assert_eq!(g.player.vx, 0.0, "friction must stop the player");
    }
}
