
use std::time::Instant;

use tinytri::*;

const W: usize = 800;
const H: usize = 600;
const WORLD_W: f32 = 2800.0;
const GROUND_Y: f32 = 520.0;

const VK_LEFT: u32 = 0x25;
const VK_UP: u32 = 0x26;
const VK_RIGHT: u32 = 0x27;
const VK_SPACE: u32 = 0x20;
const VK_A: u32 = 0x41;
const VK_D: u32 = 0x44;
const VK_R: u32 = 0x52;
const VK_W: u32 = 0x57;

#[derive(Clone, Copy)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    fn overlaps(&self, o: Rect) -> bool {
        self.x < o.x + o.w && self.x + self.w > o.x && self.y < o.y + o.h && self.y + self.h > o.y
    }
}

struct Coin {
    x: f32,
    y: f32,
    taken: bool,
    phase: f32,
}

struct Player {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    on_ground: bool,
    facing: i32,
    anim: f32,
}

impl Player {
    fn new() -> Self {
        Player { x: 60.0, y: 380.0, vx: 0.0, vy: 0.0, on_ground: false, facing: 1, anim: 0.0 }
    }

    fn rect(&self) -> Rect {
        Rect { x: self.x, y: self.y, w: 28.0, h: 40.0 }
    }
}

fn platforms() -> Vec<Rect> {
    vec![
        Rect { x: 0.0, y: 520.0, w: 900.0, h: 120.0 },
        Rect { x: 980.0, y: 520.0, w: 820.0, h: 120.0 },
        Rect { x: 1880.0, y: 520.0, w: 920.0, h: 120.0 },
        Rect { x: 300.0, y: 420.0, w: 140.0, h: 24.0 },
        Rect { x: 520.0, y: 330.0, w: 140.0, h: 24.0 },
        Rect { x: 760.0, y: 250.0, w: 130.0, h: 24.0 },
        Rect { x: 1040.0, y: 410.0, w: 160.0, h: 24.0 },
        Rect { x: 1300.0, y: 320.0, w: 140.0, h: 24.0 },
        Rect { x: 1530.0, y: 420.0, w: 140.0, h: 24.0 },
        Rect { x: 1960.0, y: 410.0, w: 160.0, h: 24.0 },
        Rect { x: 2220.0, y: 310.0, w: 140.0, h: 24.0 },
        Rect { x: 2450.0, y: 390.0, w: 140.0, h: 24.0 },
    ]
}

fn make_coins() -> Vec<Coin> {
    let spots: [(f32, f32); 14] = [
        (160.0, 456.0),
        (350.0, 356.0),
        (570.0, 266.0),
        (810.0, 186.0),
        (650.0, 456.0),
        (1100.0, 346.0),
        (1350.0, 256.0),
        (1580.0, 356.0),
        (1650.0, 456.0),
        (2020.0, 346.0),
        (2270.0, 246.0),
        (2500.0, 326.0),
        (2150.0, 456.0),
        (2650.0, 456.0),
    ];
    spots
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| Coin { x, y, taken: false, phase: i as f32 * 0.7 })
        .collect()
}

fn step_player(
    p: &mut Player,
    dt: f32,
    plats: &[Rect],
    left: bool,
    right: bool,
    jump_hit: bool,
    jump_held: bool,
) {
    let dir = (right as i32 - left as i32) as f32;
    let target = dir * 320.0;
    let accel = if p.on_ground { 3000.0 } else { 2000.0 };
    if p.vx < target {
        p.vx = (p.vx + accel * dt).min(target);
    } else if p.vx > target {
        p.vx = (p.vx - accel * dt).max(target);
    }
    if dir != 0.0 {
        p.facing = dir as i32;
    }

    if jump_hit && p.on_ground {
        p.vy = -840.0;
        p.on_ground = false;
    }
    if !jump_held && p.vy < -320.0 {
        p.vy = -320.0;
    }
    p.vy = (p.vy + 2200.0 * dt).min(1400.0);

    p.x += p.vx * dt;
    for r in plats {
        let pr = p.rect();
        if pr.overlaps(*r) {
            if p.vx > 0.0 {
                p.x = r.x - pr.w;
            } else if p.vx < 0.0 {
                p.x = r.x + r.w;
            }
            p.vx = 0.0;
        }
    }

    p.on_ground = false;
    p.y += p.vy * dt;
    for r in plats {
        let pr = p.rect();
        if pr.overlaps(*r) {
            if p.vy > 0.0 {
                p.y = r.y - pr.h;
                p.vy = 0.0;
                p.on_ground = true;
            } else if p.vy < 0.0 {
                p.y = r.y + r.h;
                p.vy = 0.0;
            }
        }
    }

    if p.x < 0.0 {
        p.x = 0.0;
        p.vx = 0.0;
    }
    let max_x = WORLD_W - p.rect().w;
    if p.x > max_x {
        p.x = max_x;
        p.vx = 0.0;
    }

    if p.on_ground && p.vx.abs() > 20.0 {
        p.anim += dt * 15.0;
    } else if p.on_ground {
        p.anim = 0.0;
    }
}

fn make_sun() -> Sprite {
    let size = 140usize;
    let c = size as f32 / 2.0;
    Sprite::from_fn(size, size, |x, y| {
        let dx = x as f32 + 0.5 - c;
        let dy = y as f32 + 0.5 - c;
        let d = (dx * dx + dy * dy).sqrt();
        if d < 38.0 {
            let edge = ((38.0 - d) / 4.0).clamp(0.0, 1.0);
            rgba(255, 236, 170, (255.0 * edge) as u8)
        } else if d < 66.0 {
            let t = (66.0 - d) / 28.0;
            rgba(255, 210, 130, (t * t * 90.0) as u8)
        } else {
            0
        }
    })
}

fn make_cloud(seed: f32) -> Sprite {
    let blobs: [(f32, f32, f32); 4] = [
        (45.0 + seed * 4.0, 38.0, 20.0),
        (72.0, 30.0 + seed * 2.0, 25.0),
        (102.0, 38.0, 18.0),
        (75.0, 42.0, 20.0),
    ];
    Sprite::from_fn(150, 66, |x, y| {
        let px = x as f32 + 0.5;
        let py = y as f32 + 0.5;
        for &(cx, cy, r) in &blobs {
            let dx = px - cx;
            let dy = py - cy;
            let d = (dx * dx + dy * dy).sqrt();
            if d < r {
                let a = ((r - d) / 3.0).clamp(0.0, 1.0) * 0.85;
                return rgba(255, 255, 255, (a * 255.0) as u8);
            }
        }
        0
    })
}

fn make_coin_frames() -> Vec<Sprite> {
    let widths = [1.0f32, 0.72, 0.38, 0.72];
    widths
        .iter()
        .map(|&wf| {
            Sprite::from_fn(20, 20, |x, y| {
                let dx = x as f32 + 0.5 - 10.0;
                let dy = y as f32 + 0.5 - 10.0;
                let rx = 8.0 * wf;
                let ry = 8.0;
                let e = (dx / rx).powi(2) + (dy / ry).powi(2);
                if e > 1.0 {
                    return 0;
                }
                let hx = 2.6 * wf.max(0.5);
                let hd = ((dx + hx) / hx).powi(2) + ((dy + 3.0) / 3.0).powi(2);
                if hd <= 1.0 {
                    rgba(255, 244, 170, 255)
                } else if e > 0.7 {
                    rgba(196, 124, 22, 255)
                } else {
                    rgba(255, 200, 52, 255)
                }
            })
        })
        .collect()
}

fn draw_hills(
    fb: &mut Framebuffer,
    cam_x: f32,
    base_y: f32,
    spacing: f32,
    radius: f32,
    speed: f32,
    color: u32,
) {
    let shift = cam_x * speed;
    let i0 = ((shift - radius) / spacing).floor() as i32 - 1;
    let i1 = ((shift + W as f32 + radius) / spacing).ceil() as i32 + 1;
    for i in i0..=i1 {
        let cx = i as f32 * spacing - shift;
        let r = radius * (0.82 + 0.18 * (i as f32 * 1.7 + 0.5).sin());
        fb.fill_circle(cx, base_y, r, color);
    }
}

fn draw_flag(fb: &mut Framebuffer, cam_x: f32) {
    let fx = (2700.0 - cam_x).round() as i32;
    let top = 380i32;
    fb.fill_rect(fx, top, 5, 140, rgb(224, 228, 236));
    fb.fill_rect(fx + 3, top, 2, 140, rgb(160, 166, 180));
    fb.fill_circle(fx as f32 + 2.5, top as f32, 6.0, rgb(255, 214, 90));
    fb.fill_rect(fx + 5, top + 6, 48, 11, rgb(226, 64, 70));
    fb.fill_rect(fx + 5, top + 17, 48, 11, rgb(244, 244, 248));
    fb.fill_rect(fx + 5, top + 28, 48, 11, rgb(58, 108, 210));
}

fn draw_player(fb: &mut Framebuffer, p: &Player, cam_x: f32) {
    let px = (p.x - cam_x).round() as i32;
    let py = p.y.round() as i32;

    fb.fill_circle(px as f32 + 14.0, py as f32 + 41.0, 13.0, rgba(0, 0, 0, 70));

    let swing = if p.on_ground {
        if p.vx.abs() > 20.0 {
            p.anim.sin() * 4.0
        } else {
            0.0
        }
    } else {
        3.0
    } as i32;

    let leg = rgb(40, 52, 86);
    let boot = rgb(30, 30, 40);
    fb.fill_rect(px + 6 + swing, py + 28, 8, 12, leg);
    fb.fill_rect(px + 14 - swing, py + 28, 8, 12, leg);
    fb.fill_rect(px + 5 + swing, py + 36, 10, 4, boot);
    fb.fill_rect(px + 13 - swing, py + 36, 10, 4, boot);

    fb.fill_rect(px + 2, py + 12, 24, 18, rgb(238, 124, 54));
    fb.fill_rect(px + 2, py + 12, 24, 3, rgb(255, 160, 88));
    fb.fill_rect(px + 2, py + 26, 24, 4, rgb(186, 88, 36));
    fb.fill_rect(px + 5, py + 12, 18, 3, rgb(220, 60, 70));

    fb.fill_rect(px + 5, py + 1, 18, 13, rgb(245, 200, 160));
    fb.fill_rect(px + 4, py, 20, 5, rgb(96, 60, 38));
    let eye_x = if p.facing >= 0 { px + 16 } else { px + 7 };
    fb.fill_rect(eye_x, py + 6, 3, 4, rgb(28, 24, 32));
}

fn main() {
    let mut win = Window::new("tinytri - 2D platformer", WindowOptions::new(W, H));
    let mut fb = Framebuffer::new(W, H);
    let plats = platforms();
    let mut coins = make_coins();
    let total = coins.len();
    let mut player = Player::new();

    let sun = make_sun();
    let clouds = [make_cloud(0.0), make_cloud(1.0)];
    let cloud_pos: [(f32, f32, usize); 5] = [
        (40.0, 84.0, 0),
        (310.0, 130.0, 1),
        (640.0, 70.0, 0),
        (900.0, 150.0, 1),
        (1180.0, 100.0, 0),
    ];
    let coin_frames = make_coin_frames();

    let sky_top = rgb(52, 120, 214);
    let sky_bottom = rgb(178, 220, 250);
    let sky: Vec<u32> = (0..H)
        .map(|y| lerp_color(sky_top, sky_bottom, (y as f32 / GROUND_Y).min(1.0)))
        .collect();

    let frame_cap: usize = std::env::var("TINYTRI_FRAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(usize::MAX);
    let mut frame_no = 0usize;

    let mut cam_x = 0.0f32;
    let mut won = false;
    let mut visual_t = 0.0f32;
    let mut last = Instant::now();

    while win.pump() {
        let frame_start = Instant::now();
        let dt = (frame_start - last).as_secs_f32().clamp(0.0, 0.05);
        last = frame_start;
        visual_t += dt;

        let left = win.key_down(VK_LEFT) || win.key_down(VK_A);
        let right = win.key_down(VK_RIGHT) || win.key_down(VK_D);
        let jump_down = win.key_down(VK_SPACE) || win.key_down(VK_UP) || win.key_down(VK_W);
        let jump_hit = win.key_pressed(VK_SPACE) || win.key_pressed(VK_UP) || win.key_pressed(VK_W);

        if win.key_pressed(VK_R) {
            player = Player::new();
            for c in coins.iter_mut() {
                c.taken = false;
            }
            won = false;
        }

        if !won {
            step_player(&mut player, dt, &plats, left, right, jump_hit, jump_down);
            if player.y > H as f32 + 160.0 {
                player = Player::new();
            }
            let pr = player.rect();
            for c in coins.iter_mut() {
                if !c.taken {
                    let cr = Rect { x: c.x, y: c.y, w: 20.0, h: 20.0 };
                    if cr.overlaps(pr) {
                        c.taken = true;
                    }
                }
            }
            let flag = Rect { x: 2690.0, y: 380.0, w: 50.0, h: 140.0 };
            if flag.overlaps(pr) {
                won = true;
            }
        }
        let got = coins.iter().filter(|c| c.taken).count();

        let target_cam = (player.x + 14.0 - W as f32 * 0.5).clamp(0.0, WORLD_W - W as f32);
        cam_x += (target_cam - cam_x) * (dt * 7.0).min(1.0);

        for (y, c) in sky.iter().enumerate() {
            fb.fill_rect(0, y as i32, W as i32, 1, *c);
        }
        fb.blit(&sun, (600.0 - cam_x * 0.04).round() as i32 - 70, 40);
        for &(bx, by, ci) in &cloud_pos {
            fb.blit(&clouds[ci], (bx - cam_x * 0.18).round() as i32, by.round() as i32);
        }
        draw_hills(&mut fb, cam_x, GROUND_Y + 90.0, 300.0, 215.0, 0.2, rgb(126, 170, 208));
        draw_hills(&mut fb, cam_x, GROUND_Y + 70.0, 230.0, 150.0, 0.4, rgb(88, 144, 166));

        for (i, r) in plats.iter().enumerate() {
            let sx = (r.x - cam_x).round() as i32;
            let sy = r.y.round() as i32;
            let sw = r.w.round() as i32;
            let sh = r.h.round() as i32;
            if sx + sw < 0 || sx > W as i32 {
                continue;
            }
            let grass_h = if r.h > 30.0 { 14 } else { 8 };
            fb.fill_rect(sx, sy, sw, sh, rgb(128, 92, 62));
            fb.fill_rect(sx, sy + grass_h, sw, 3, rgb(96, 66, 44));
            let span = (sh - grass_h - 6).max(1);
            for k in 0..4i32 {
                let xo = (i as i32 * 97 + k * 211 + 40) % sw.max(1);
                let yo = grass_h + 8 + ((i as i32 * 57 + k * 83) % span);
                fb.fill_rect(sx + xo, sy + yo, 5, 3, rgb(110, 78, 52));
            }
            fb.fill_rect(sx, sy, sw, grass_h, rgb(84, 172, 86));
            fb.fill_rect(sx, sy, sw, 3, rgb(136, 214, 108));
        }

        draw_flag(&mut fb, cam_x);

        for c in &coins {
            if c.taken {
                continue;
            }
            let frame = ((visual_t * 9.0 + c.phase) as usize) % coin_frames.len();
            let bob = (visual_t * 4.0 + c.phase).sin() * 4.0;
            let sx = (c.x - cam_x).round() as i32;
            let sy = (c.y + bob).round() as i32;
            if sx > -24 && sx < W as i32 + 24 {
                fb.blit(&coin_frames[frame], sx, sy);
            }
        }

        draw_player(&mut fb, &player, cam_x);

        fb.fill_rect_blend(12, 12, 172, 40, rgba(8, 14, 28, 170));
        let hud = format!("COINS {}/{}", got, total);
        fb.draw_text(22, 22, 2, &hud, rgb(255, 226, 120));

        let hint = "A/D MOVE  SPACE JUMP  R RESTART";
        let hw = Framebuffer::text_width(hint, 1);
        fb.fill_rect_blend(W as i32 - hw - 20, 12, hw + 12, 24, rgba(8, 14, 28, 150));
        fb.draw_text(W as i32 - hw - 14, 19, 1, hint, rgb(228, 234, 246));

        if won {
            fb.fill_rect_blend(0, 0, W as i32, H as i32, rgba(6, 10, 22, 150));
            let title = "YOU WIN!";
            let tw = Framebuffer::text_width(title, 4);
            fb.draw_text((W as i32 - tw) / 2 - 8, 220, 4, title, rgb(255, 214, 90));
            let sub = "PRESS R TO RESTART";
            let sw = Framebuffer::text_width(sub, 2);
            fb.draw_text((W as i32 - sw) / 2 - 4, 300, 2, sub, rgb(235, 240, 250));
            let score = format!("COINS {}/{}", got, total);
            let scw = Framebuffer::text_width(&score, 2);
            fb.draw_text((W as i32 - scw) / 2 - 4, 336, 2, &score, rgb(255, 226, 120));
        }

        win.present(&fb);
        frame_no += 1;
        if frame_no >= frame_cap {
            break;
        }
        wait_frame(frame_start, 60.0);
    }
}
