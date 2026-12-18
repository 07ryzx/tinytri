use crate::fb::{rgba, Framebuffer};
use crate::window::{vk, WindowMode, WindowOptions};
use crate::Window;

pub const W: usize = 1280;
pub const H: usize = 720;
const FLOOR_Y: f32 = 648.0;
const WALL_L: f32 = 56.0;
const WALL_R: f32 = W as f32 - 56.0;
const CEIL_Y: f32 = 0.0;

const C_BG: u32 = 0xFF15161A;
const C_PANEL: u32 = 0xFF1A1C21;
const C_FLOOR: u32 = 0xFF24262B;
const C_FLOOR_TOP: u32 = 0xFF3C4048;
const C_WALL: u32 = 0xFF2B2E34;
const C_BODY: u32 = 0xFFE6E1D6;
const C_BODY_HURT: u32 = 0xFFE8A28C;
const C_BODY_DEAD: u32 = 0xFF8F8D88;
const C_OUTLINE: u32 = 0xFF0E0F11;
const C_CRATE: u32 = 0xFF9A825A;
const C_CRATE_DARK: u32 = 0xFF6B5838;
const C_CRATE_EDGE: u32 = 0xFF3E3423;
const C_BALL: u32 = 0xFFC6CBD4;
const C_BALL_SHADE: u32 = 0xFF8C929C;
const C_TEXT: u32 = 0xFFB7BAC1;
const C_TEXT_DIM: u32 = 0xFF7B7F87;
const C_HUD_BG: u32 = 0x99101114;

const GRAVITY: f32 = 1500.0;
const MAX_SPEED: f32 = 2800.0;
const STEP: f32 = 1.0 / 120.0;
const HURT_TIME: f32 = 2.6;
const HIT_COOLDOWN: f32 = 0.4;
const HIT_SPEED: f32 = 330.0;
const MAX_HP: i32 = 2;

const HEAD: usize = 0;
const CHEST: usize = 1;
const PELVIS: usize = 2;
const HAND_L: usize = 3;
const HAND_R: usize = 4;
const FOOT_L: usize = 5;
const FOOT_R: usize = 6;

#[derive(Clone, Copy)]
struct Pt {
    x: f32,
    y: f32,
    px: f32,
    py: f32,
    r: f32,
}

impl Pt {
    fn new(x: f32, y: f32, r: f32) -> Pt {
        Pt { x, y, px: x, py: y, r }
    }
}

fn stand_pose(ax: f32, sway: f32) -> [(f32, f32); 7] {
    [
        (ax + sway, FLOOR_Y - 114.0),
        (ax + sway * 0.6, FLOOR_Y - 84.0),
        (ax, FLOOR_Y - 52.0),
        (ax - 28.0 + sway, FLOOR_Y - 72.0),
        (ax + 28.0 + sway, FLOOR_Y - 72.0),
        (ax - 17.0, FLOOR_Y - 7.0),
        (ax + 17.0, FLOOR_Y - 7.0),
    ]
}

fn cower_pose(ax: f32, sway: f32) -> [(f32, f32); 7] {
    [
        (ax + sway, FLOOR_Y - 82.0),
        (ax + sway * 0.5, FLOOR_Y - 52.0),
        (ax, FLOOR_Y - 20.0),
        (ax - 10.0 + sway, FLOOR_Y - 80.0),
        (ax + 10.0 + sway, FLOOR_Y - 80.0),
        (ax - 46.0, FLOOR_Y - 7.0),
        (ax + 46.0, FLOOR_Y - 7.0),
    ]
}

const RADII: [f32; 7] = [12.0, 9.0, 9.0, 6.0, 6.0, 7.0, 7.0];

struct Doll {
    pts: Vec<Pt>,
    sticks: Vec<(usize, usize, f32)>,
    hp: i32,
    hurt: f32,
    dead: bool,
    seed: f32,
    hit_cd: f32,
}

impl Doll {
    fn new(x: f32, seed: f32) -> Doll {
        let pose = stand_pose(x, 0.0);
        let pts: Vec<Pt> = pose.iter().enumerate().map(|(i, &(px, py))| Pt::new(px, py, RADII[i])).collect();
        let mut sticks = Vec::new();
        let mut link = |a: usize, b: usize, pts: &[Pt]| {
            let dx = pts[a].x - pts[b].x;
            let dy = pts[a].y - pts[b].y;
            sticks.push((a, b, (dx * dx + dy * dy).sqrt()));
        };
        link(HEAD, CHEST, &pts);
        link(CHEST, PELVIS, &pts);
        link(CHEST, HAND_L, &pts);
        link(CHEST, HAND_R, &pts);
        link(PELVIS, FOOT_L, &pts);
        link(PELVIS, FOOT_R, &pts);
        link(HEAD, PELVIS, &pts);
        Doll { pts, sticks, hp: MAX_HP, hurt: 0.0, dead: false, seed, hit_cd: 0.0 }
    }

    fn anchor_x(&self) -> f32 {
        ((self.pts[FOOT_L].x + self.pts[FOOT_R].x) * 0.5).clamp(WALL_L + 48.0, WALL_R - 48.0)
    }

    fn is_cowering(&self) -> bool {
        !self.dead && self.hurt > 0.0
    }

    fn damage(&mut self, nx: f32, ny: f32, speed: f32, h: f32) {
        if self.dead || self.hit_cd > 0.0 {
            return;
        }
        self.hp -= 1;
        self.hit_cd = HIT_COOLDOWN;
        let kick = (speed * 0.55).clamp(180.0, 900.0);
        for p in self.pts.iter_mut() {
            p.x += nx * kick * h;
            p.y += ny * kick * h;
        }
        if self.hp <= 0 {
            self.dead = true;
            self.hurt = 0.0;
        } else {
            self.hurt = HURT_TIME;
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Crate,
    Ball,
}

struct Prop {
    kind: Kind,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    w: f32,
    h: f32,
    r: f32,
}

impl Prop {
    fn crate_at(x: f32, y: f32) -> Prop {
        Prop { kind: Kind::Crate, x, y, vx: 0.0, vy: 0.0, w: 52.0, h: 52.0, r: 0.0 }
    }

    fn ball_at(x: f32, y: f32) -> Prop {
        Prop { kind: Kind::Ball, x, y, vx: 0.0, vy: 0.0, w: 0.0, h: 0.0, r: 18.0 }
    }

    fn half(&self) -> (f32, f32) {
        match self.kind {
            Kind::Crate => (self.w * 0.5, self.h * 0.5),
            Kind::Ball => (self.r, self.r),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Grab {
    None,
    Pt(usize, usize),
    Prop(usize),
}

fn circle_circle(ax: f32, ay: f32, ar: f32, bx: f32, by: f32, br: f32) -> Option<(f32, f32, f32)> {
    let dx = bx - ax;
    let dy = by - ay;
    let d2 = dx * dx + dy * dy;
    let min = ar + br;
    if d2 >= min * min {
        return None;
    }
    let d = d2.sqrt();
    if d < 1e-4 {
        return Some((0.0, -1.0, min));
    }
    Some((dx / d, dy / d, min - d))
}

fn circle_aabb(cx: f32, cy: f32, cr: f32, bx: f32, by: f32, hw: f32, hh: f32) -> Option<(f32, f32, f32)> {
    let qx = cx.clamp(bx - hw, bx + hw);
    let qy = cy.clamp(by - hh, by + hh);
    let dx = cx - qx;
    let dy = cy - qy;
    let d2 = dx * dx + dy * dy;
    if d2 >= cr * cr {
        return None;
    }
    let d = d2.sqrt();
    let (nx, ny, extra) = if d > 1e-4 {
        (dx / d, dy / d, 0.0)
    } else {
        let lx = cx - (bx - hw);
        let rx = (bx + hw) - cx;
        let ty = cy - (by - hh);
        let by2 = (by + hh) - cy;
        let m = lx.min(rx).min(ty).min(by2);
        let n = if m == lx {
            (-1.0, 0.0)
        } else if m == rx {
            (1.0, 0.0)
        } else if m == ty {
            (0.0, -1.0)
        } else {
            (0.0, 1.0)
        };
        (n.0, n.1, m)
    };
    Some((nx, ny, cr - d + extra))
}

fn collide_prop_prop(a: &mut Prop, b: &mut Prop) {
    let hit = match (a.kind, b.kind) {
        (Kind::Ball, Kind::Ball) => circle_circle(a.x, a.y, a.r, b.x, b.y, b.r),
        (Kind::Ball, Kind::Crate) => {
            let (hw, hh) = b.half();
            circle_aabb(a.x, a.y, a.r, b.x, b.y, hw, hh).map(|(nx, ny, pen)| (-nx, -ny, pen))
        }
        (Kind::Crate, Kind::Ball) => {
            let (hw, hh) = a.half();
            circle_aabb(b.x, b.y, b.r, a.x, a.y, hw, hh)
        }
        (Kind::Crate, Kind::Crate) => {
            let (ahw, ahh) = a.half();
            let (bhw, bhh) = b.half();
            let dx = b.x - a.x;
            let dy = b.y - a.y;
            let ox = ahw + bhw - dx.abs();
            let oy = ahh + bhh - dy.abs();
            if ox <= 0.0 || oy <= 0.0 {
                None
            } else if ox < oy {
                Some((if dx < 0.0 { -1.0 } else { 1.0 }, 0.0, ox))
            } else {
                Some((0.0, if dy < 0.0 { -1.0 } else { 1.0 }, oy))
            }
        }
    };
    let Some((nx, ny, pen)) = hit else { return };
    let push = pen * 0.5 + 0.01;
    a.x -= nx * push;
    a.y -= ny * push;
    b.x += nx * push;
    b.y += ny * push;
    let rvx = b.vx - a.vx;
    let rvy = b.vy - a.vy;
    let vn = rvx * nx + rvy * ny;
    if vn < 0.0 {
        let j = -(1.0 + 0.5) * vn * 0.5;
        a.vx -= nx * j;
        a.vy -= ny * j;
        b.vx += nx * j;
        b.vy += ny * j;
    }
}

pub struct Playground {
    pub fb: Framebuffer,
    dolls: Vec<Doll>,
    props: Vec<Prop>,
    grab: Grab,
    mouse: (f32, f32),
    mouse_prev: (f32, f32),
    mouse_vel: (f32, f32),
    spawned: u32,
    paused: bool,
    time: f32,
    accum: f32,
    mode: WindowMode,
    top: bool,
}

impl Playground {
    pub fn new(w: usize, h: usize) -> Playground {
        let mut p = Playground {
            fb: Framebuffer::new(w, h),
            dolls: Vec::new(),
            props: Vec::new(),
            grab: Grab::None,
            mouse: (W as f32 * 0.5, H as f32 * 0.5),
            mouse_prev: (W as f32 * 0.5, H as f32 * 0.5),
            mouse_vel: (0.0, 0.0),
            spawned: 0,
            paused: false,
            time: 0.0,
            accum: 0.0,
            mode: WindowMode::Windowed,
            top: false,
        };
        p.dolls.push(Doll::new(560.0, 0.4));
        p.dolls.push(Doll::new(700.0, 2.1));
        p.props.push(Prop::crate_at(860.0, FLOOR_Y - 26.0));
        p.props.push(Prop::ball_at(980.0, 260.0));
        p
    }

    fn spawn_spot(&mut self) -> (f32, f32) {
        self.spawned = self.spawned.wrapping_add(1);
        let n = self.spawned as f32;
        let span = WALL_R - WALL_L - 240.0;
        let x = WALL_L + 120.0 + ((n * 173.0) % span);
        let y = 220.0 + ((n * 67.0) % 80.0);
        (x, y)
    }

    fn spawn(&mut self, kind: Kind) {
        let (x, y) = self.spawn_spot();
        match kind {
            Kind::Ball => self.props.push(Prop::ball_at(x, y)),
            Kind::Crate => self.props.push(Prop::crate_at(x, y)),
        }
    }

    fn spawn_doll(&mut self) {
        let (x, _) = self.spawn_spot();
        let seed = self.spawned as f32 * 1.37 + 0.3;
        self.dolls.push(Doll::new(x, seed));
    }

    fn clear(&mut self) {
        self.dolls.clear();
        self.props.clear();
        self.grab = Grab::None;
    }

    fn pick(&self, mx: f32, my: f32) -> Grab {
        let mut best = Grab::None;
        let mut best_d = 36.0f32;
        for (di, d) in self.dolls.iter().enumerate() {
            for (pi, p) in d.pts.iter().enumerate() {
                let dd = ((p.x - mx).powi(2) + (p.y - my).powi(2)).sqrt() - p.r;
                if dd < best_d {
                    best_d = dd;
                    best = Grab::Pt(di, pi);
                }
            }
        }
        for (i, pr) in self.props.iter().enumerate() {
            let (hw, hh) = pr.half();
            let dd = match pr.kind {
                Kind::Crate => ((pr.x - mx).abs() - hw).max((pr.y - my).abs() - hh).max(0.0),
                Kind::Ball => ((pr.x - mx).powi(2) + (pr.y - my).powi(2)).sqrt() - pr.r,
            };
            if dd + 6.0 < best_d {
                best_d = dd + 6.0;
                best = Grab::Prop(i);
            }
        }
        best
    }

    pub fn frame(&mut self, win: &mut Window, dt: f32) -> bool {
        if !win.pump() {
            return false;
        }
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;

        if win.key_pressed(vk::F11) {
            let next = if self.mode == WindowMode::Fullscreen { WindowMode::Windowed } else { WindowMode::Fullscreen };
            win.set_mode(next);
            self.mode = next;
        }
        if win.key_pressed(vk::F10) {
            let next = if self.mode == WindowMode::Borderless { WindowMode::Windowed } else { WindowMode::Borderless };
            win.set_mode(next);
            self.mode = next;
        }
        if win.key_pressed(vk::F9) {
            win.set_maximized();
            self.mode = win.mode();
        }
        if win.key_pressed(vk::F8) {
            self.top = !self.top;
            win.set_always_on_top(self.top);
        }
        if win.key_pressed(vk::DIGIT1) {
            self.spawn_doll();
        }
        if win.key_pressed(vk::DIGIT2) {
            self.spawn(Kind::Crate);
        }
        if win.key_pressed(vk::DIGIT3) {
            self.spawn(Kind::Ball);
        }
        if win.key_pressed(vk::R) {
            self.clear();
        }
        if win.key_pressed(vk::SPACE) {
            self.paused = !self.paused;
        }

        let (mx, my) = win.mouse_logical();
        let mx = mx.clamp(0.0, W as f32);
        let my = my.clamp(0.0, H as f32);
        self.mouse_prev = self.mouse;
        self.mouse = (mx, my);
        let inv_dt = 1.0 / dt.max(1.0 / 240.0);
        let vx = (self.mouse.0 - self.mouse_prev.0) * inv_dt;
        let vy = (self.mouse.1 - self.mouse_prev.1) * inv_dt;
        self.mouse_vel.0 = (self.mouse_vel.0 * 0.55 + vx * 0.45).clamp(-MAX_SPEED, MAX_SPEED);
        self.mouse_vel.1 = (self.mouse_vel.1 * 0.55 + vy * 0.45).clamp(-MAX_SPEED, MAX_SPEED);

        if win.mouse_pressed(crate::window::MouseButton::Left) {
            self.grab = self.pick(mx, my);
        }
        if !win.mouse_down(crate::window::MouseButton::Left) {
            match self.grab {
                Grab::Pt(di, pi) => {
                    if let Some(p) = self.dolls.get_mut(di).and_then(|d| d.pts.get_mut(pi)) {
                        p.px = p.x - self.mouse_vel.0 * STEP;
                        p.py = p.y - self.mouse_vel.1 * STEP;
                    }
                }
                Grab::Prop(i) => {
                    if let Some(pr) = self.props.get_mut(i) {
                        pr.vx = self.mouse_vel.0;
                        pr.vy = self.mouse_vel.1;
                    }
                }
                Grab::None => {}
            }
            self.grab = Grab::None;
        }

        if !self.paused {
            self.accum = (self.accum + dt).min(0.06);
            let mut n = 0;
            while self.accum >= STEP && n < 8 {
                self.step(STEP);
                self.accum -= STEP;
                n += 1;
            }
            if n == 8 {
                self.accum = 0.0;
            }
        }
        self.render();
        true
    }

    fn step(&mut self, h: f32) {
        let g = GRAVITY * h * h;
        let damp = 0.994;
        let time = self.time;
        let grab = self.grab;
        let mouse = self.mouse;

        for (di, d) in self.dolls.iter_mut().enumerate() {
            d.hurt = (d.hurt - h).max(0.0);
            d.hit_cd = (d.hit_cd - h).max(0.0);
            let held = matches!(grab, Grab::Pt(gd, _) if gd == di);
            let pose = if d.dead {
                None
            } else {
                let ax = d.anchor_x();
                let sway = ((time * 1.7 + d.seed).sin() * 1.8).max(-2.5);
                if d.hurt > 0.0 {
                    Some((cower_pose(ax, sway * 0.4), 0.22))
                } else {
                    Some((stand_pose(ax, sway), 0.16))
                }
            };

            for p in d.pts.iter_mut() {
                let vx = (p.x - p.px) * damp;
                let vy = (p.y - p.py) * damp;
                p.px = p.x;
                p.py = p.y;
                p.x += vx;
                p.y += vy + g;
            }

            if !held {
                if let Some((targets, k)) = pose {
                    for (p, &(tx, ty)) in d.pts.iter_mut().zip(targets.iter()) {
                        p.x += (tx - p.x) * k;
                        p.y += (ty - p.y) * k;
                    }
                }
            }

            let iters = if d.dead { 7 } else { 5 };
            for _ in 0..iters {
                for &(a, b, len) in &d.sticks {
                    let dx = d.pts[b].x - d.pts[a].x;
                    let dy = d.pts[b].y - d.pts[a].y;
                    let dist = (dx * dx + dy * dy).sqrt().max(0.0001);
                    let diff = (dist - len) / dist * 0.5;
                    let ox = dx * diff;
                    let oy = dy * diff;
                    d.pts[a].x += ox;
                    d.pts[a].y += oy;
                    d.pts[b].x -= ox;
                    d.pts[b].y -= oy;
                }
                for p in d.pts.iter_mut() {
                    p.x = p.x.clamp(WALL_L + p.r, WALL_R - p.r);
                    p.y = p.y.clamp(CEIL_Y + p.r, FLOOR_Y - p.r);
                }
            }

            if let Grab::Pt(gd, gp) = grab {
                if gd == di {
                    if let Some(p) = d.pts.get_mut(gp) {
                        p.x = mouse.0.clamp(WALL_L + p.r, WALL_R - p.r);
                        p.y = mouse.1.clamp(CEIL_Y + p.r, FLOOR_Y - p.r);
                    }
                }
            }
        }

        for (idx, pr) in self.props.iter_mut().enumerate() {
            let (hw, hh) = pr.half();
            if let Grab::Prop(i) = grab {
                if i == idx {
                    let tx = mouse.0.clamp(WALL_L + hw, WALL_R - hw);
                    let ty = mouse.1.clamp(CEIL_Y + hh, FLOOR_Y - hh);
                    pr.vx = (tx - pr.x) / h;
                    pr.vy = (ty - pr.y) / h;
                    pr.x = tx;
                    pr.y = ty;
                    continue;
                }
            }
            pr.vy += GRAVITY * h;
            pr.vx *= 0.9995;
            pr.x += pr.vx * h;
            pr.y += pr.vy * h;
            if pr.x < WALL_L + hw {
                pr.x = WALL_L + hw;
                pr.vx = -pr.vx * 0.35;
            }
            if pr.x > WALL_R - hw {
                pr.x = WALL_R - hw;
                pr.vx = -pr.vx * 0.35;
            }
            if pr.y < CEIL_Y + hh {
                pr.y = CEIL_Y + hh;
                pr.vy = pr.vy.abs() * 0.25;
            }
            if pr.y > FLOOR_Y - hh {
                pr.y = FLOOR_Y - hh;
                if pr.vy > 45.0 {
                    pr.vy = -pr.vy * 0.26;
                } else {
                    pr.vy = 0.0;
                }
                pr.vx *= 0.92;
            }
        }

        let prop_count = self.props.len();
        for pi in 0..prop_count {
            let (hw, hh) = self.props[pi].half();
            let kind = self.props[pi].kind;
            let px = self.props[pi].x;
            let py = self.props[pi].y;
            let pr = self.props[pi].r;
            let pvx = self.props[pi].vx;
            let pvy = self.props[pi].vy;
            let mut new_vx = pvx;
            let mut new_vy = pvy;
            let mut prop_push = (0.0f32, 0.0f32);

            for d in self.dolls.iter_mut() {
                let mut hit_info: Option<(f32, f32, f32)> = None;
                for pt in d.pts.iter_mut() {
                    let hit = match kind {
                        Kind::Ball => circle_circle(px, py, pr, pt.x, pt.y, pt.r).map(|(nx, ny, pen)| (-nx, -ny, pen)),
                        Kind::Crate => circle_aabb(pt.x, pt.y, pt.r, px, py, hw, hh),
                    };
                    let Some((nx, ny, pen)) = hit else { continue };
                    let vn = new_vx * nx + new_vy * ny;
                    if vn > 60.0 {
                        let speed = (new_vx * new_vx + new_vy * new_vy).sqrt();
                        if speed > HIT_SPEED && hit_info.is_none() {
                            hit_info = Some((-nx, -ny, speed));
                        }
                        let bounce = 1.35 * vn;
                        new_vx -= nx * bounce;
                        new_vy -= ny * bounce;
                    }
                    prop_push.0 -= nx * pen;
                    prop_push.1 -= ny * pen;
                    pt.x += nx * pen * 0.45;
                    pt.y += ny * pen * 0.45;
                }
                if let Some((nx, ny, speed)) = hit_info {
                    d.damage(nx, ny, speed, h);
                }
            }
            self.props[pi].x += prop_push.0;
            self.props[pi].y += prop_push.1;
            self.props[pi].vx = new_vx;
            self.props[pi].vy = new_vy;
        }

        for i in 0..prop_count {
            for j in (i + 1)..prop_count {
                let mut a = Prop {
                    kind: self.props[i].kind,
                    x: self.props[i].x,
                    y: self.props[i].y,
                    vx: self.props[i].vx,
                    vy: self.props[i].vy,
                    w: self.props[i].w,
                    h: self.props[i].h,
                    r: self.props[i].r,
                };
                let mut b = Prop {
                    kind: self.props[j].kind,
                    x: self.props[j].x,
                    y: self.props[j].y,
                    vx: self.props[j].vx,
                    vy: self.props[j].vy,
                    w: self.props[j].w,
                    h: self.props[j].h,
                    r: self.props[j].r,
                };
                collide_prop_prop(&mut a, &mut b);
                self.props[i].x = a.x;
                self.props[i].y = a.y;
                self.props[i].vx = a.vx;
                self.props[i].vy = a.vy;
                self.props[j].x = b.x;
                self.props[j].y = b.y;
                self.props[j].vx = b.vx;
                self.props[j].vy = b.vy;
            }
        }

        for pr in self.props.iter_mut() {
            let (hw, hh) = pr.half();
            pr.x = pr.x.clamp(WALL_L + hw, WALL_R - hw);
            pr.y = pr.y.clamp(CEIL_Y + hh, FLOOR_Y - hh);
        }
    }

    fn body_color(d: &Doll) -> u32 {
        if d.dead {
            C_BODY_DEAD
        } else if d.hurt > 0.0 {
            C_BODY_HURT
        } else {
            C_BODY
        }
    }

    fn render(&mut self) {
        let fb = &mut self.fb;
        let (w, h) = (fb.w, fb.h);
        fb.clear(C_BG);
        let sx = w as f32 / W as f32;
        let sy = h as f32 / H as f32;
        let sc = sx.min(sy);
        let mx = |x: f32| -> i32 { (x * sx).round() as i32 };
        let my = |y: f32| -> i32 { (y * sy).round() as i32 };

        let mut px = WALL_L + 96.0;
        while px < WALL_R {
            fb.fill_rect(mx(px), 0, (1.0 * sx).max(1.0) as i32, my(FLOOR_Y), C_PANEL);
            px += 156.0;
        }
        fb.fill_rect(0, my(FLOOR_Y), w as i32, h as i32 - my(FLOOR_Y), C_FLOOR);
        fb.fill_rect(0, my(FLOOR_Y), w as i32, (2.0 * sy).max(1.0) as i32, C_FLOOR_TOP);
        fb.fill_rect(0, 0, mx(WALL_L), my(FLOOR_Y), C_WALL);
        fb.fill_rect(mx(WALL_R), 0, w as i32 - mx(WALL_R), my(FLOOR_Y), C_WALL);
        fb.fill_rect(mx(WALL_L) - (2.0 * sx).max(1.0) as i32, 0, (2.0 * sx).max(1.0) as i32, my(FLOOR_Y), C_WALL);
        fb.fill_rect(mx(WALL_R), 0, (2.0 * sx).max(1.0) as i32, my(FLOOR_Y), C_WALL);

        for pr in &self.props {
            let (hw, _) = pr.half();
            let air = ((FLOOR_Y - pr.y) / 900.0).clamp(0.0, 1.0);
            let alpha = (105.0 * (1.0 - air * 0.55)) as u32;
            fb.fill_ellipse_blend(pr.x * sx, (FLOOR_Y + 10.0) * sy, (hw + 8.0) * sx * (1.0 - air * 0.25), 7.0 * sy, rgba(0, 0, 0, alpha as u8));
        }
        for d in &self.dolls {
            let ax = d.anchor_x();
            let lift = ((FLOOR_Y - d.pts[PELVIS].y) / 400.0).clamp(0.0, 1.0);
            let alpha = (95.0 * (1.0 - lift * 0.6)) as u32;
            let rx = if d.is_cowering() { 72.0 } else if d.dead { 74.0 } else { 42.0 };
            fb.fill_ellipse_blend(ax * sx, (FLOOR_Y + 10.0) * sy, rx * sx * (1.0 - lift * 0.2), 8.0 * sy, rgba(0, 0, 0, alpha as u8));
        }

        for pr in &self.props {
            match pr.kind {
                Kind::Crate => {
                    let hw = (pr.w * 0.5 * sx).round() as i32;
                    let hh = (pr.h * 0.5 * sy).round() as i32;
                    let x = mx(pr.x) - hw;
                    let y = my(pr.y) - hh;
                    fb.fill_rect(x - 2, y - 2, hw * 2 + 4, hh * 2 + 4, C_CRATE_EDGE);
                    fb.fill_rect(x, y, hw * 2, hh * 2, C_CRATE);
                    fb.fill_rect(x, y, hw * 2, (3.0 * sy).max(1.0) as i32, 0xFFB39A6E);
                    fb.fill_rect(x, y + hh * 2 - (3.0 * sy).max(1.0) as i32, hw * 2, (3.0 * sy).max(1.0) as i32, C_CRATE_DARK);
                    fb.line(x + (4.0 * sx) as i32, y + hh * 2 - (4.0 * sy) as i32, x + hw * 2 - (4.0 * sx) as i32, y + (4.0 * sy) as i32, C_CRATE_DARK);
                    fb.line(x + (4.0 * sx) as i32, y + (4.0 * sy) as i32, x + hw * 2 - (4.0 * sx) as i32, y + hh * 2 - (4.0 * sy) as i32, C_CRATE_DARK);
                }
                Kind::Ball => {
                    let cx = pr.x * sx;
                    let cy = pr.y * sy;
                    let r = pr.r * sc;
                    fb.fill_circle_aa(cx, cy, r + 2.0 * sc, C_OUTLINE);
                    fb.fill_circle_aa(cx, cy, r, C_BALL);
                    fb.fill_circle_aa(cx + r * 0.18, cy + r * 0.2, r * 0.62, C_BALL_SHADE);
                    fb.fill_circle_aa(cx, cy, r * 0.78, C_BALL);
                    fb.fill_circle_aa(cx - r * 0.3, cy - r * 0.32, r * 0.26, 0xFFE9ECF1);
                }
            }
        }

        for d in &self.dolls {
            let col = Self::body_color(d);
            let lw = (8.0 * sc).round().max(3.0) as i32;
            let aw = (6.4 * sc).round().max(2.0) as i32;
            let seg = |fb: &mut Framebuffer, a: &Pt, b: &Pt, width: i32| {
                let (x0, y0, x1, y1) = (mx(a.x), my(a.y), mx(b.x), my(b.y));
                fb.thick_line(x0, y0, x1, y1, width + 4, C_OUTLINE);
            };
            let limbs = [
                (PELVIS, CHEST, lw),
                (HEAD, CHEST, (6.0 * sc).round().max(2.0) as i32),
                (CHEST, HAND_L, aw),
                (CHEST, HAND_R, aw),
                (PELVIS, FOOT_L, aw),
                (PELVIS, FOOT_R, aw),
            ];
            for &(a, b, width) in &limbs {
                seg(fb, &d.pts[a], &d.pts[b], width);
            }
            let seg_col = |fb: &mut Framebuffer, a: &Pt, b: &Pt, width: i32| {
                fb.thick_line(mx(a.x), my(a.y), mx(b.x), my(b.y), width, col);
            };
            for &(a, b, width) in &limbs {
                seg_col(fb, &d.pts[a], &d.pts[b], width);
            }
            for &idx in &[HAND_L, HAND_R, FOOT_L, FOOT_R] {
                let p = &d.pts[idx];
                fb.fill_circle_aa(p.x * sx, p.y * sy, p.r * sc + 1.5 * sc, C_OUTLINE);
                fb.fill_circle_aa(p.x * sx, p.y * sy, p.r * sc, col);
            }
            let head = &d.pts[HEAD];
            fb.fill_circle_aa(head.x * sx, head.y * sy, head.r * sc + 2.0 * sc, C_OUTLINE);
            fb.fill_circle_aa(head.x * sx, head.y * sy, head.r * sc, col);
            if d.dead {
                let ex = 3.4 * sc;
                let ey = 2.0 * sc;
                let hx = head.x * sx;
                let hy = head.y * sy;
                fb.thick_line((hx - ex) as i32, (hy - ey) as i32, (hx - ex * 0.2) as i32, (hy - ey) as i32, (1.5 * sc).max(1.5) as i32, C_OUTLINE);
                fb.thick_line((hx + ex * 0.2) as i32, (hy - ey) as i32, (hx + ex) as i32, (hy - ey) as i32, (1.5 * sc).max(1.5) as i32, C_OUTLINE);
            } else if d.hurt > 0.0 {
                let ex = 3.2 * sc;
                let hx = head.x * sx;
                let hy = head.y * sy;
                let w0 = (2.0 * sc).max(1.5) as i32;
                fb.thick_line((hx - ex) as i32, (hy - 2.0 * sc) as i32, (hx - ex * 0.2) as i32, hy as i32, w0, C_OUTLINE);
                fb.thick_line((hx + ex * 0.2) as i32, hy as i32, (hx + ex) as i32, (hy - 2.0 * sc) as i32, w0, C_OUTLINE);
            }
        }

        if self.grab != Grab::None {
            let gx = self.mouse.0 * sx;
            let gy = self.mouse.1 * sy;
            fb.stroke_circle(gx as i32, gy as i32, (11.0 * sc).round().max(4.0) as i32, rgba(255, 255, 255, 170));
            fb.stroke_circle(gx as i32, gy as i32, (12.0 * sc).round().max(5.0) as i32, rgba(0, 0, 0, 120));
        }

        fb.fill_rect_blend(14, 12, Framebuffer::text_width("tinytri playground", 2) + 20, 34, C_HUD_BG);
        fb.draw_text(24, 20, 2, "tinytri playground", C_TEXT);
        let alive = self.dolls.iter().filter(|d| !d.dead).count();
        let hurt = self.dolls.iter().filter(|d| d.is_cowering()).count();
        let dead = self.dolls.len() - alive;
        let stats = format!("{} alive   {} hurt   {} dead   {} objects", alive, hurt, dead, self.props.len());
        let sw = Framebuffer::text_width(&stats, 1);
        fb.fill_rect_blend(w as i32 - sw - 26, 14, sw + 16, 22, C_HUD_BG);
        fb.draw_text(w as i32 - sw - 18, 20, 1, &stats, C_TEXT_DIM);
        let hint = if self.paused {
            "PAUSED   space resume"
        } else {
            "1 person   2 crate   3 ball   drag to grab   space pause   r clear   f11 fullscreen"
        };
        let hw = Framebuffer::text_width(hint, 1);
        fb.fill_rect_blend(14, h as i32 - 30, hw + 20, 22, C_HUD_BG);
        fb.draw_text(24, h as i32 - 24, 1, hint, C_TEXT_DIM);
    }
}

fn window_options() -> WindowOptions {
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
    let mut win = Window::new("tinytri playground", window_options());
    let mut game = Playground::new(W, H);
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
        static APP: RefCell<Option<(Window, Playground)>> = const { RefCell::new(None) };
    }

    #[no_mangle]
    pub extern "C" fn tt_frame(dt_ms: f32) -> i32 {
        APP.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                let win = Window::new("tinytri playground", window_options());
                *slot = Some((win, Playground::new(W, H)));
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
    fn doll_stands_cowers_and_dies() {
        let mut p = Playground::new(W, H);
        for _ in 0..240 {
            p.step(STEP);
        }
        let head_y = p.dolls[0].pts[HEAD].y;
        assert!(!p.dolls[0].dead && p.dolls[0].hurt == 0.0);
        assert!(head_y < FLOOR_Y - 96.0, "standing head y {head_y}");

        p.dolls[0].damage(0.0, -1.0, 800.0, STEP);
        assert!(p.dolls[0].is_cowering());
        for _ in 0..90 {
            p.step(STEP);
        }
        let cower_head = p.dolls[0].pts[HEAD].y;
        assert!(p.dolls[0].is_cowering());
        assert!(cower_head > head_y + 14.0, "cower head {cower_head} vs stand {head_y}");

        p.dolls[0].hit_cd = 0.0;
        p.dolls[0].damage(0.0, -1.0, 900.0, STEP);
        assert!(p.dolls[0].dead);
        for _ in 0..480 {
            p.step(STEP);
        }
        let pelvis_y = p.dolls[0].pts[PELVIS].y;
        assert!(p.dolls[0].dead);
        assert!(pelvis_y > FLOOR_Y - 55.0, "dead body should collapse, pelvis y {pelvis_y}");
    }

    #[test]
    fn props_collide_and_separate() {
        let mut a = Prop::crate_at(100.0, 100.0);
        let mut b = Prop::ball_at(115.0, 100.0);
        b.vx = -200.0;
        collide_prop_prop(&mut a, &mut b);
        let (ahw, _) = a.half();
        let dx = b.x - a.x;
        assert!(dx.abs() >= ahw + b.r - 1.0, "separated dx {dx}");
        assert!(b.vx > -200.0, "ball bounced, vx {}", b.vx);

        let mut c = Prop::crate_at(300.0, 100.0);
        let mut d = Prop::crate_at(325.0, 104.0);
        collide_prop_prop(&mut c, &mut d);
        assert!((d.x - c.x).abs() >= c.w - 1.0, "crates separated");
    }
}
