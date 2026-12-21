use crate::fb::{rgb, rgba, Framebuffer};
use crate::window::vk;
use crate::Window;

const WORLD: f32 = 2560.0;
const BLOCK: f32 = 320.0;
const ROAD: f32 = 96.0;

const ASPHALT: u32 = 0xFF2B2D33;
const LANE_YEL: u32 = 0xFFD9B44A;
const SIDEWALK: u32 = 0xFFD8D5CC;
const GRASS: u32 = 0xFF6B8E63;
const ROOF_A: u32 = 0xFFE6E2D8;
const ROOF_B: u32 = 0xFFCBC6BC;
const ROOF_RIM: u32 = 0xFF9C968A;
const INK: u32 = 0xFF141416;
const PAPER: u32 = 0xFFF7F5EF;
const RED: u32 = 0xFFC92A2A;
const BLUE: u32 = 0xFF2B6CB0;
const GOLD: u32 = 0xFFE09F3E;

#[derive(Clone, Copy)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    is_park: bool,
    color: u32,
}

#[derive(Clone, Copy)]
struct Car {
    x: f32,
    y: f32,
    ang: f32,
    spd: f32,
    color: u32,
    w: f32,
    h: f32,
    is_police: bool,
    ai_dir: f32,
    ai_horiz: bool,
    driver_is_player: bool,
}

#[derive(Clone, Copy)]
struct Ped {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    color: u32,
    timer: f32,
}

#[derive(Clone, Copy)]
struct Skid {
    x: f32,
    y: f32,
    life: f32,
}

#[derive(Clone, Copy)]
struct Cash {
    x: f32,
    y: f32,
    got: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TriMood {
    Calm,
    Cruising,
    Fast,
    Wanted,
    Hurt,
}

pub struct FreeLy {
    buildings: Vec<Rect>,
    cars: Vec<Car>,
    peds: Vec<Ped>,
    skids: Vec<Skid>,
    cash: Vec<Cash>,
    px: f32,
    py: f32,
    pang: f32,
    in_car: Option<usize>,
    cam_x: f32,
    cam_y: f32,
    wanted: f32,
    money: u32,
    hp: f32,
    hurt_t: f32,
    honk_t: f32,
    time: f32,
    rng: u32,
    status: &'static str,
}

impl FreeLy {
    pub fn new() -> Self {
        let mut g = FreeLy {
            buildings: Vec::new(),
            cars: Vec::new(),
            peds: Vec::new(),
            skids: Vec::new(),
            cash: Vec::new(),
            px: BLOCK * 1.5,
            py: ROAD * 0.5 + 16.0,
            pang: 0.0,
            in_car: None,
            cam_x: 0.0,
            cam_y: 0.0,
            wanted: 0.0,
            money: 0,
            hp: 100.0,
            hurt_t: 0.0,
            honk_t: 0.0,
            time: 0.0,
            rng: 0x51A7_2026,
            status: "free roam",
        };
        g.populate();
        g
    }

    fn rf(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x as f32) / (u32::MAX as f32)
    }

    fn populate(&mut self) {
        let n = (WORLD / BLOCK) as usize;
        for gy in 0..n {
            for gx in 0..n {
                let bx = gx as f32 * BLOCK + ROAD;
                let by = gy as f32 * BLOCK + ROAD;
                let bw = BLOCK - ROAD;
                let bh = BLOCK - ROAD;
                let pad = 26.0;
                let is_park = (gx + gy * 3) % 5 == 0;
                let color = if (gx + gy) % 2 == 0 { ROOF_A } else { ROOF_B };
                self.buildings.push(Rect {
                    x: bx + pad,
                    y: by + pad,
                    w: bw - pad * 2.0,
                    h: bh - pad * 2.0,
                    is_park,
                    color,
                });
                self.cash.push(Cash {
                    x: gx as f32 * BLOCK + ROAD * 0.5,
                    y: gy as f32 * BLOCK + ROAD * 0.5,
                    got: false,
                });
            }
        }

        // Parked starter car right near Tri
        self.cars.push(Car {
            x: BLOCK * 1.5 + 48.0,
            y: ROAD * 0.5,
            ang: 0.0,
            spd: 0.0,
            color: rgb(226, 178, 64),
            w: 44.0,
            h: 22.0,
            is_police: false,
            ai_dir: 0.0,
            ai_horiz: true,
            driver_is_player: false,
        });

        // Traffic & police patrol cars
        let car_cols = [
            rgb(235, 232, 224),
            rgb(72, 118, 168),
            rgb(88, 146, 108),
            rgb(198, 116, 62),
            rgb(112, 92, 152),
        ];
        for i in 0..14 {
            let horiz = i % 2 == 0;
            let lane = (i % 7) as f32 * BLOCK + ROAD * 0.5;
            let pos = 180.0 + self.rf() * (WORLD - 360.0);
            let is_police = i == 3 || i == 9;
            let spd = if is_police { 150.0 } else { 115.0 + self.rf() * 55.0 };
            self.cars.push(Car {
                x: if horiz { pos } else { lane },
                y: if horiz { lane } else { pos },
                ang: if horiz { 0.0 } else { std::f32::consts::FRAC_PI_2 },
                spd,
                color: if is_police { RED } else { car_cols[i % car_cols.len()] },
                w: 44.0,
                h: 22.0,
                is_police,
                ai_dir: 1.0,
                ai_horiz: horiz,
                driver_is_player: false,
            });
        }

        // Sidewalk pedestrians
        let ped_cols = [rgb(50, 50, 56), rgb(138, 112, 96), rgb(78, 108, 128), rgb(120, 120, 114)];
        for i in 0..24 {
            let bx = ((i % n) as f32) * BLOCK + ROAD + 12.0;
            let by = ((i / n % n) as f32) * BLOCK + ROAD + 12.0;
            let px = bx + self.rf() * 140.0;
            let tmr = 1.5 + self.rf() * 2.5;
            self.peds.push(Ped {
                x: px,
                y: by,
                vx: if i % 2 == 0 { 42.0 } else { -42.0 },
                vy: 0.0,
                color: ped_cols[i % ped_cols.len()],
                timer: tmr,
            });
        }
    }

    pub fn reset(&mut self) {
        *self = FreeLy::new();
    }

    fn hits_building(&self, x: f32, y: f32, r: f32) -> bool {
        self.buildings.iter().any(|b| {
            !b.is_park && x + r > b.x && x - r < b.x + b.w && y + r > b.y && y - r < b.y + b.h
        })
    }

    pub fn update(&mut self, win: &Window, dt: f32, fb_w: f32, fb_h: f32) {
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;
        self.hurt_t = (self.hurt_t - dt).max(0.0);
        self.honk_t = (self.honk_t - dt).max(0.0);
        if self.wanted > 0.0 {
            self.wanted = (self.wanted - dt * 0.08).max(0.0);
        }

        let fwd = win.key_down(vk::W) || win.key_down(vk::UP);
        let back = win.key_down(vk::S) || win.key_down(vk::DOWN);
        let left = win.key_down(vk::A) || win.key_down(vk::LEFT);
        let right = win.key_down(vk::D) || win.key_down(vk::RIGHT);
        let sprint = win.key_down(vk::SHIFT);
        let brake = win.key_down(vk::SPACE);
        let interact = win.key_pressed(vk::F) || win.key_pressed(vk::E);

        if win.key_pressed(vk::H) && self.in_car.is_some() {
            self.honk_t = 0.25;
            self.status = "beep beep";
        }
        if win.key_pressed(vk::R) {
            self.reset();
            return;
        }

        // Enter / exit car
        if interact {
            if let Some(ci) = self.in_car {
                let c = &mut self.cars[ci];
                c.driver_is_player = false;
                let ex = c.x - c.ang.sin() * 34.0;
                let ey = c.y + c.ang.cos() * 34.0;
                self.px = ex.clamp(20.0, WORLD - 20.0);
                self.py = ey.clamp(20.0, WORLD - 20.0);
                self.in_car = None;
                self.status = "on foot";
            } else {
                let mut best: Option<(usize, f32)> = None;
                for (i, c) in self.cars.iter().enumerate() {
                    let d = ((c.x - self.px).powi(2) + (c.y - self.py).powi(2)).sqrt();
                    if d < 58.0 && best.map(|b| d < b.1).unwrap_or(true) {
                        best = Some((i, d));
                    }
                }
                if let Some((i, _)) = best {
                    self.cars[i].driver_is_player = true;
                    self.in_car = Some(i);
                    self.status = if self.cars[i].is_police { "stole patrol car!" } else { "driving" };
                    if self.cars[i].is_police {
                        self.wanted = (self.wanted + 1.4).min(5.0);
                    }
                }
            }
        }

        // Player or driven car update
        if let Some(ci) = self.in_car {
            let nx;
            let ny;
            {
                let c = &mut self.cars[ci];
                let accel = if fwd { 460.0 } else if back { -280.0 } else { 0.0 };
                c.spd += accel * dt;
                let drag = if brake { 680.0 } else { 150.0 };
                if accel == 0.0 || brake {
                    let d = drag * dt;
                    c.spd = if c.spd.abs() <= d { 0.0 } else { c.spd - c.spd.signum() * d };
                }
                c.spd = c.spd.clamp(-180.0, 490.0);
                let steer = (right as i32 - left as i32) as f32;
                let turn_rate = if brake { 3.5 } else { 2.4 };
                if c.spd.abs() > 12.0 {
                    let dir_sign = if c.spd >= 0.0 { 1.0 } else { -1.0 };
                    c.ang += steer * turn_rate * dir_sign * dt;
                }
                nx = (c.x + c.ang.cos() * c.spd * dt).clamp(24.0, WORLD - 24.0);
                ny = (c.y + c.ang.sin() * c.spd * dt).clamp(24.0, WORLD - 24.0);
                if brake && c.spd.abs() > 140.0 {
                    self.skids.push(Skid { x: c.x, y: c.y, life: 4.0 });
                }
            }
            if !self.hits_building(nx, ny, 16.0) {
                self.cars[ci].x = nx;
                self.cars[ci].y = ny;
            } else {
                self.cars[ci].spd *= -0.35;
                self.hurt_t = 0.35;
                self.hp = (self.hp - 4.0).max(0.0);
            }
            self.px = self.cars[ci].x;
            self.py = self.cars[ci].y;
            self.pang = self.cars[ci].ang;
        } else {
            let mut mx = (right as i32 - left as i32) as f32;
            let mut my = (back as i32 - fwd as i32) as f32;
            let len = (mx * mx + my * my).sqrt();
            if len > 0.0 {
                mx /= len;
                my /= len;
                let spd = if sprint { 225.0 } else { 145.0 };
                let nx = (self.px + mx * spd * dt).clamp(16.0, WORLD - 16.0);
                let ny = (self.py + my * spd * dt).clamp(16.0, WORLD - 16.0);
                if !self.hits_building(nx, self.py, 10.0) { self.px = nx; }
                if !self.hits_building(self.px, ny, 10.0) { self.py = ny; }
                self.pang = my.atan2(mx);
            }
        }

        // AI cars & police chase
        let wanted_now = self.wanted >= 1.0;
        for i in 0..self.cars.len() {
            if self.cars[i].driver_is_player {
                continue;
            }
            let (is_pol, cx, cy, ai_h, ai_d, spd) = {
                let c = &self.cars[i];
                (c.is_police, c.x, c.y, c.ai_horiz, c.ai_dir, c.spd)
            };
            if is_pol && wanted_now {
                let dx = self.px - cx;
                let dy = self.py - cy;
                let ang = dy.atan2(dx);
                let chase_spd = 170.0 + self.wanted * 18.0;
                let nx = (cx + ang.cos() * chase_spd * dt).clamp(24.0, WORLD - 24.0);
                let ny = (cy + ang.sin() * chase_spd * dt).clamp(24.0, WORLD - 24.0);
                if !self.hits_building(nx, ny, 16.0) {
                    self.cars[i].x = nx;
                    self.cars[i].y = ny;
                    self.cars[i].ang = ang;
                }
            } else {
                let mut nx = cx;
                let mut ny = cy;
                if ai_h {
                    nx += ai_d * spd * dt;
                    if nx > WORLD - 32.0 { nx = 32.0; }
                    if nx < 32.0 { nx = WORLD - 32.0; }
                } else {
                    ny += ai_d * spd * dt;
                    if ny > WORLD - 32.0 { ny = 32.0; }
                    if ny < 32.0 { ny = WORLD - 32.0; }
                }
                self.cars[i].x = nx;
                self.cars[i].y = ny;
            }
            // Car bumping player / player's car
            let dist = ((self.cars[i].x - self.px).powi(2) + (self.cars[i].y - self.py).powi(2)).sqrt();
            if dist < 28.0 && self.hurt_t <= 0.0 {
                self.wanted = (self.wanted + 0.65).min(5.0);
                self.hurt_t = 0.45;
                self.hp = (self.hp - if self.in_car.is_some() { 5.0 } else { 12.0 }).max(0.0);
                self.status = if is_pol { "busted? run!" } else { "watch out!" };
            }
        }

        // Pedestrians
        for p in &mut self.peds {
            p.timer -= dt;
            if p.timer <= 0.0 {
                p.vx = -p.vx;
                p.timer = 2.0 + (self.time.sin().abs()) * 2.0;
            }
            p.x = (p.x + p.vx * dt).clamp(16.0, WORLD - 16.0);
            p.y = (p.y + p.vy * dt).clamp(16.0, WORLD - 16.0);
            let d = ((p.x - self.px).powi(2) + (p.y - self.py).powi(2)).sqrt();
            if d < 18.0 && self.in_car.is_some() && self.cars[self.in_car.unwrap()].spd.abs() > 80.0 {
                self.wanted = (self.wanted + 0.9).min(5.0);
                self.status = "wanted!";
                p.x = (p.x + 80.0).min(WORLD - 32.0);
            }
        }

        // Cash pickups
        for c in &mut self.cash {
            if !c.got && ((c.x - self.px).powi(2) + (c.y - self.py).powi(2)) < 28.0 * 28.0 {
                c.got = true;
                self.money += 100;
                self.status = "+$100";
            }
        }

        // Fade skids
        for s in &mut self.skids {
            s.life -= dt;
        }
        self.skids.retain(|s| s.life > 0.0);

        // Respawn if knocked out
        if self.hp <= 0.0 {
            self.hp = 100.0;
            self.wanted = 0.0;
            self.in_car = None;
            self.px = BLOCK * 1.5;
            self.py = ROAD * 0.5 + 16.0;
            self.status = "patched up at clinic";
        }

        // Smooth camera tracking
        let tx = (self.px - fb_w * 0.5).clamp(0.0, (WORLD - fb_w).max(0.0));
        let ty = (self.py - fb_h * 0.5).clamp(0.0, (WORLD - fb_h).max(0.0));
        let smooth = 1.0 - (-7.5 * dt).exp();
        self.cam_x += (tx - self.cam_x) * smooth;
        self.cam_y += (ty - self.cam_y) * smooth;
    }

    pub fn render(&self, fb: &mut Framebuffer, show_fps: bool, fps: f32, frame_ms: f32, backend: &str) {
        let fw = fb.w as i32;
        let fh = fb.h as i32;
        fb.clear(SIDEWALK);

        // Road grid
        let n = (WORLD / BLOCK) as i32;
        for i in 0..=n {
            let rx = (i as f32 * BLOCK - self.cam_x) as i32;
            let ry = (i as f32 * BLOCK - self.cam_y) as i32;
            fb.fill_rect(rx, 0, ROAD as i32, fh, ASPHALT);
            fb.fill_rect(0, ry, fw, ROAD as i32, ASPHALT);
            // Dashed lane markings
            let mut p = 0;
            while p < WORLD as i32 {
                let sy = p - self.cam_y as i32;
                let sx = p - self.cam_x as i32;
                if sy > -30 && sy < fh + 30 {
                    fb.fill_rect(rx + ROAD as i32 / 2 - 2, sy, 4, 22, LANE_YEL);
                }
                if sx > -30 && sx < fw + 30 {
                    fb.fill_rect(sx, ry + ROAD as i32 / 2 - 2, 22, 4, LANE_YEL);
                }
                p += 48;
            }
        }

        // Skid marks
        for s in &self.skids {
            let sx = (s.x - self.cam_x) as i32;
            let sy = (s.y - self.cam_y) as i32;
            let a = ((s.life / 4.0) * 140.0).clamp(0.0, 255.0) as u8;
            fb.fill_rect_blend(sx - 4, sy - 4, 8, 8, rgba(10, 10, 12, a));
        }

        // Buildings & parks
        for b in &self.buildings {
            let x = (b.x - self.cam_x) as i32;
            let y = (b.y - self.cam_y) as i32;
            let w = b.w as i32;
            let h = b.h as i32;
            if x + w < -20 || x > fw + 20 || y + h < -20 || y > fh + 20 {
                continue;
            }
            if b.is_park {
                fb.fill_rect(x, y, w, h, GRASS);
                fb.fill_circle_aa((x + w / 3) as f32, (y + h / 2) as f32, 20.0, rgb(66, 104, 58));
                fb.fill_circle_aa((x + w * 2 / 3) as f32, (y + h / 3) as f32, 18.0, rgb(74, 114, 66));
            } else {
                // Soft drop shadow
                fb.fill_rect_blend(x + 8, y + 8, w, h, rgba(0, 0, 0, 65));
                fb.fill_rect(x, y, w, h, ROOF_RIM);
                fb.fill_rect(x + 6, y + 6, w - 12, h - 12, b.color);
            }
        }

        // Cash pickups
        for c in &self.cash {
            if c.got { continue; }
            let x = (c.x - self.cam_x) as i32;
            let y = (c.y - self.cam_y) as i32;
            fb.fill_circle_aa(x as f32, y as f32, 7.0, GOLD);
            fb.draw_text(x - 3, y - 3, 1, "$", INK);
        }

        // Pedestrians
        for p in &self.peds {
            let x = (p.x - self.cam_x) as i32;
            let y = (p.y - self.cam_y) as i32;
            fb.fill_circle_aa(x as f32, y as f32, 6.0, p.color);
            fb.fill_circle_aa(x as f32, y as f32, 2.5, rgb(236, 200, 174));
        }

        // Cars
        for c in &self.cars {
            let x = (c.x - self.cam_x) as i32;
            let y = (c.y - self.cam_y) as i32;
            let cw = c.w as i32;
            let ch = c.h as i32;
            let (dw, dh) = if c.ang.cos().abs() >= c.ang.sin().abs() { (cw, ch) } else { (ch, cw) };
            fb.fill_rect_blend(x - dw / 2 + 3, y - dh / 2 + 4, dw, dh, rgba(0, 0, 0, 90));
            fb.fill_rect(x - dw / 2, y - dh / 2, dw, dh, c.color);
            // Windshield
            fb.fill_rect(x - dw / 4, y - dh / 4, dw / 2, dh / 2, rgb(32, 42, 58));
            if c.is_police {
                let flash = ((self.time * 10.0) as i32) & 1 == 0;
                fb.fill_rect(x - 4, y - 3, 4, 6, if flash { RED } else { BLUE });
                fb.fill_rect(x + 1, y - 3, 4, 6, if flash { BLUE } else { RED });
            }
        }

        // Tri D. on foot (with dark hair & cute lashes)
        if self.in_car.is_none() {
            let x = (self.px - self.cam_x) as i32;
            let y = (self.py - self.cam_y) as i32;
            fb.fill_circle_aa(x as f32, y as f32, 9.0, INK);
            fb.fill_circle_aa(x as f32, y as f32, 5.5, rgb(242, 208, 182));
            let ex = x + (self.pang.cos() * 3.0) as i32;
            let ey = y + (self.pang.sin() * 3.0) as i32;
            fb.fill_rect(ex - 2, ey - 1, 2, 2, INK);
            fb.fill_rect(ex + 1, ey - 1, 2, 2, INK);
        }

        // Top-left HUD
        fb.fill_rect_blend(14, 12, 250, 74, rgba(18, 18, 22, 190));
        fb.draw_text(24, 20, 2, "free-ly", PAPER);
        let cash_s = format!("$ {}   hp {}", self.money, self.hp.round() as i32);
        fb.draw_text(24, 42, 1, &cash_s, GOLD);
        let stars = self.wanted.floor() as usize;
        let mut w_s = String::from("wanted ");
        for i in 0..5 {
            w_s.push(if i < stars { '*' } else { '-' });
        }
        fb.draw_text(24, 58, 1, &w_s, if stars > 0 { RED } else { rgb(170, 170, 170) });
        fb.draw_text(24, 72, 1, self.status, rgb(210, 210, 205));

        if show_fps {
            let fps_s = format!("fps {}  {:.1}ms  {}", fps.round() as i32, frame_ms, backend);
            let tw = Framebuffer::text_width(&fps_s, 1);
            fb.fill_rect_blend(fw - tw - 32, 14, tw + 18, 20, rgba(18, 18, 22, 185));
            fb.draw_text(fw - tw - 23, 21, 1, &fps_s, PAPER);
        }

        // Bottom-left controls hint
        let hint = "wasd move/drive  f/e car  space brake  h honk  r reset  esc menu";
        fb.fill_rect_blend(14, fh - 28, Framebuffer::text_width(hint, 1) + 18, 20, rgba(18, 18, 22, 175));
        fb.draw_text(23, fh - 21, 1, hint, rgb(215, 215, 210));

        // Bottom-right live facecam of Tri D.
        let speed = self.in_car.map(|i| self.cars[i].spd.abs()).unwrap_or(0.0);
        let mood = if self.hurt_t > 0.0 {
            TriMood::Hurt
        } else if self.wanted >= 1.0 {
            TriMood::Wanted
        } else if speed > 260.0 {
            TriMood::Fast
        } else if self.in_car.is_some() {
            TriMood::Cruising
        } else {
            TriMood::Calm
        };
        draw_tri_facecam(fb, fw - 126, fh - 134, 112, 120, mood, self.time, self.honk_t > 0.0);
    }
}

/// Live animated portrait of Tri D. (21, from Japan) with dark bob hair & cute lashes.
fn draw_tri_facecam(fb: &mut Framebuffer, x: i32, y: i32, w: i32, h: i32, mood: TriMood, time: f32, honk: bool) {
    fb.fill_rect_blend(x, y, w, h, rgba(20, 20, 24, 225));
    // Border
    let border = match mood {
        TriMood::Wanted => RED,
        TriMood::Hurt => RED,
        _ => PAPER,
    };
    fb.fill_rect(x, y, w, 2, border);
    fb.fill_rect(x, y + h - 2, w, 2, border);
    fb.fill_rect(x, y, 2, h, border);
    fb.fill_rect(x + w - 2, y, 2, h, border);

    let cx = x + w / 2;
    let bob = if mood == TriMood::Fast { (time * 18.0).sin() * 2.0 } else { (time * 2.4).sin() * 1.2 };
    let cy = y + 52 + bob as i32;

    // Dark bob hair behind face
    fb.fill_rect(cx - 26, cy - 26, 52, 48, rgb(28, 24, 30));
    // Warm skin face
    fb.fill_rect(cx - 19, cy - 16, 38, 36, rgb(244, 212, 188));
    // Side bangs
    fb.fill_rect(cx - 21, cy - 20, 10, 18, rgb(28, 24, 30));
    fb.fill_rect(cx + 11, cy - 20, 10, 18, rgb(28, 24, 30));
    fb.fill_rect(cx - 19, cy - 24, 38, 10, rgb(28, 24, 30));

    // Eyes with cute crisp lashes
    let blink = ((time * 0.7).sin() > 0.96) && mood != TriMood::Fast;
    let ey = cy - 1;
    if blink {
        fb.fill_rect(cx - 13, ey + 2, 9, 2, INK);
        fb.fill_rect(cx + 4, ey + 2, 9, 2, INK);
    } else {
        let eh = if mood == TriMood::Fast { 7 } else { 5 };
        fb.fill_rect(cx - 12, ey, 7, eh, INK);
        fb.fill_rect(cx + 5, ey, 7, eh, INK);
        // Specular eye sparkle
        fb.fill_rect(cx - 11, ey + 1, 2, 2, PAPER);
        fb.fill_rect(cx + 6, ey + 1, 2, 2, PAPER);
        // Lashes (outer upward flicks!)
        fb.fill_rect(cx - 15, ey - 1, 4, 2, INK);
        fb.fill_rect(cx - 16, ey - 3, 2, 2, INK);
        fb.fill_rect(cx + 11, ey - 1, 4, 2, INK);
        fb.fill_rect(cx + 14, ey - 3, 2, 2, INK);
    }

    // Subtle blush
    fb.fill_rect_blend(cx - 15, cy + 7, 5, 3, rgba(226, 128, 128, 140));
    fb.fill_rect_blend(cx + 10, cy + 7, 5, 3, rgba(226, 128, 128, 140));

    // Reactive mouth
    match mood {
        TriMood::Hurt => fb.fill_rect(cx - 4, cy + 10, 8, 5, INK),
        TriMood::Wanted => fb.fill_rect(cx - 5, cy + 11, 10, 2, INK),
        TriMood::Fast => fb.fill_rect(cx - 4, cy + 10, 8, 4, rgb(180, 62, 62)),
        TriMood::Cruising => {
            fb.fill_rect(cx - 4, cy + 11, 8, 2, INK);
            if honk {
                fb.fill_rect(cx - 2, cy + 13, 4, 2, INK);
            }
        }
        TriMood::Calm => fb.fill_rect(cx - 3, cy + 11, 6, 2, INK),
    }

    let label = match mood {
        TriMood::Calm => "tri d.",
        TriMood::Cruising => "cruising",
        TriMood::Fast => "whoa fast",
        TriMood::Wanted => "run!!",
        TriMood::Hurt => "ouch",
    };
    let lw = Framebuffer::text_width(label, 1);
    fb.draw_text(x + (w - lw) / 2, y + h - 18, 1, label, if mood == TriMood::Wanted { RED } else { PAPER });
}
