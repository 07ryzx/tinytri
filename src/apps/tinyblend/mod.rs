pub mod obj;
pub mod scene;

use std::sync::Arc;

use crate::fb::{rgba, Framebuffer};
use crate::math::{Mat4, Vec3};
use crate::mesh3d::{Camera, Material, Mesh, Renderer3D, Texture, Triangle};
use crate::window::{vk, MouseButton, PresentMode, WindowMode, WindowOptions};
use crate::Window;

use obj::{export_objects, import_obj};
use scene::*;

pub const W: usize = 1280;
pub const H: usize = 720;
const TOP_H: i32 = 36;
const LEFT_W: i32 = 188;
const RIGHT_W: i32 = 232;
const TL_H: i32 = 104;
const MAX_FRAME: u32 = 120;
const PROP_Y: i32 = TOP_H + 26 + 9 * 20 + 14;
const COLOR_Y: i32 = PROP_Y + 54;
const TEX_Y: i32 = COLOR_Y + 18;
const SHADE_Y: i32 = TEX_Y + 18;

const BG: u32 = 0xFF16171A;
const PANEL: u32 = 0xFF1E2023;
const PANEL2: u32 = 0xFF2A2D32;
const LINE: u32 = 0xFF383B41;
const TEXT: u32 = 0xFFE7E4DD;
const DIM: u32 = 0xFF8A8E96;
const ACCENT: u32 = 0xFFD98A3A;
const GRID: u32 = 0xFF25272B;
const AXIS_X: u32 = 0xFF7A4A44;
const AXIS_Z: u32 = 0xFF4A5D7A;

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Object,
    Edit,
    Sculpt,
    Pose,
}

impl Mode {
    fn next(self) -> Mode {
        match self {
            Mode::Object => Mode::Edit,
            Mode::Edit => Mode::Sculpt,
            Mode::Sculpt => Mode::Pose,
            Mode::Pose => Mode::Object,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Mode::Object => "object",
            Mode::Edit => "edit",
            Mode::Sculpt => "sculpt",
            Mode::Pose => "pose",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Brush {
    Inflate,
    Grab,
}

fn make_tex(kind: TexKind) -> Option<Arc<Texture>> {
    let tex = match kind {
        TexKind::None => return None,
        TexKind::Checker => Texture::from_fn(64, 64, |x, y| {
            if ((x / 8) + (y / 8)) % 2 == 0 { PALETTE[0] } else { PALETTE[2] }
        }),
        TexKind::Stripes => Texture::from_fn(64, 64, |x, _| {
            if (x / 8) % 2 == 0 { PALETTE[1] } else { PALETTE[0] }
        }),
        TexKind::Dots => Texture::from_fn(64, 64, |x, y| {
            let cx = (x % 16) as i32 - 8;
            let cy = (y % 16) as i32 - 8;
            if cx * cx + cy * cy <= 16 { PALETTE[0] } else { PALETTE[7] }
        }),
    };
    Some(Arc::new(tex))
}

fn project(vp: &Mat4, p: Vec3) -> Option<(f32, f32)> {
    let c = vp.transform_point4(p);
    if c.w <= 1e-4 || !c.w.is_finite() {
        return None;
    }
    let nx = c.x / c.w;
    let ny = c.y / c.w;
    if !(nx.is_finite() && ny.is_finite()) {
        return None;
    }
    Some(((nx * 0.5 + 0.5) * W as f32, (0.5 - ny * 0.5) * H as f32))
}

pub struct App {
    fb: Framebuffer,
    r3d: Renderer3D,
    objects: Vec<Object>,
    selected: usize,
    next_id: u32,
    mode: Mode,
    brush: Brush,
    brush_px: f32,
    yaw: f32,
    pitch: f32,
    dist: f32,
    target: Vec3,
    cyaw: f32,
    cpitch: f32,
    cdist: f32,
    ctarget: Vec3,
    frame: u32,
    playing: bool,
    play_pos: f32,
    fps: f32,
    show_grid: bool,
    show_help: bool,
    mouse: (f32, f32),
    prev_mouse: (f32, f32),
    acting: bool,
    orbiting: bool,
    panning: bool,
    status: String,
    status_time: f32,
    time: f32,
    tex_checker: Option<Arc<Texture>>,
    tex_stripes: Option<Arc<Texture>>,
    tex_dots: Option<Arc<Texture>>,
}

impl App {
    pub fn new() -> App {
        let mut cube = Object::new("cube", MeshData::cube(), Vec3::new(0.0, 1.0, 0.0));
        cube.color = PALETTE[1];
        let mut app = App {
            fb: Framebuffer::new(W, H),
            r3d: Renderer3D::new(W, H),
            objects: vec![cube],
            selected: 0,
            next_id: 1,
            mode: Mode::Object,
            brush: Brush::Inflate,
            brush_px: 70.0,
            yaw: 0.72,
            pitch: 0.42,
            dist: 7.5,
            target: Vec3::new(0.0, 1.0, 0.0),
            cyaw: 0.72,
            cpitch: 0.42,
            cdist: 7.5,
            ctarget: Vec3::new(0.0, 1.0, 0.0),
            frame: 1,
            playing: false,
            play_pos: 0.0,
            fps: 60.0,
            show_grid: true,
            show_help: false,
            mouse: (640.0, 360.0),
            prev_mouse: (640.0, 360.0),
            acting: false,
            orbiting: false,
            panning: false,
            status: String::new(),
            status_time: 0.0,
            time: 0.0,
            tex_checker: make_tex(TexKind::Checker),
            tex_stripes: make_tex(TexKind::Stripes),
            tex_dots: make_tex(TexKind::Dots),
        };
        app.set_status("ready - press h for help");
        app
    }

    fn set_status(&mut self, msg: &str) {
        self.status.clear();
        self.status.push_str(msg);
        self.status_time = 3.2;
    }

    fn camera(&self) -> Camera {
        let (sy, cy) = self.cyaw.sin_cos();
        let (sp, cp) = self.cpitch.sin_cos();
        let eye = self.ctarget + Vec3::new(cp * sy, sp, cp * cy) * self.cdist;
        Camera::look_at(eye, self.ctarget)
    }

    fn vp(&self, cam: &Camera) -> Mat4 {
        cam.proj(W as f32 / H as f32).mul(&cam.view())
    }

    fn basis(&self) -> (Vec3, Vec3, Vec3) {
        let eye = {
            let (sy, cy) = self.cyaw.sin_cos();
            let (sp, cp) = self.cpitch.sin_cos();
            self.ctarget + Vec3::new(cp * sy, sp, cp * cy) * self.cdist
        };
        let fwd = (self.ctarget - eye).normalize();
        let right = fwd.cross(Vec3::Y).normalize();
        let up = right.cross(fwd).normalize();
        (right, up, fwd)
    }

    fn wpp(&self) -> f32 {
        2.0 * self.cdist * (W as f32 / H as f32).max(1.0) * 0.5 * 0.57735 / (H as f32 * 0.5)
    }

    fn screen_delta(&self, dx: f32, dy: f32) -> Vec3 {
        let (right, up, _) = self.basis();
        let s = self.wpp();
        right * (dx * s) - up * (dy * s)
    }

    fn ray(&self, mx: f32, my: f32) -> (Vec3, Vec3) {
        let eye = {
            let (sy, cy) = self.cyaw.sin_cos();
            let (sp, cp) = self.cpitch.sin_cos();
            self.ctarget + Vec3::new(cp * sy, sp, cp * cy) * self.cdist
        };
        let (right, up, fwd) = self.basis();
        let aspect = W as f32 / H as f32;
        let tan_half = 0.57735;
        let nx = (mx / W as f32) * 2.0 - 1.0;
        let ny = 1.0 - (my / H as f32) * 2.0;
        let dir = (fwd + right * (nx * aspect * tan_half) + up * (ny * tan_half)).normalize();
        (eye, dir)
    }

    fn pick_object(&self, mx: f32, my: f32) -> Option<usize> {
        let (orig, dir) = self.ray(mx, my);
        let mut best: Option<(f32, usize)> = None;
        for (oi, obj) in self.objects.iter().enumerate() {
            let wv = obj.world_verts();
            for t in &obj.mesh.tris {
                let ia = t[0] as usize;
                let ib = t[1] as usize;
                let ic = t[2] as usize;
                if ia >= wv.len() || ib >= wv.len() || ic >= wv.len() {
                    continue;
                }
                if let Some(d) = ray_tri(orig, dir, wv[ia], wv[ib], wv[ic]) {
                    if best.map(|(bd, _)| d < bd).unwrap_or(true) {
                        best = Some((d, oi));
                    }
                }
            }
        }
        best.map(|(_, oi)| oi)
    }

    fn pick_triangle(&self, oi: usize, mx: f32, my: f32) -> Option<usize> {
        let obj = &self.objects[oi];
        let wv = obj.world_verts();
        let (orig, dir) = self.ray(mx, my);
        let mut best: Option<(f32, usize)> = None;
        for (ti, t) in obj.mesh.tris.iter().enumerate() {
            let ia = t[0] as usize;
            let ib = t[1] as usize;
            let ic = t[2] as usize;
            if ia >= wv.len() || ib >= wv.len() || ic >= wv.len() {
                continue;
            }
            if let Some(d) = ray_tri(orig, dir, wv[ia], wv[ib], wv[ic]) {
                if best.map(|(bd, _)| d < bd).unwrap_or(true) {
                    best = Some((d, ti));
                }
            }
        }
        best.map(|(_, ti)| ti)
    }

    fn add_primitive(&mut self, mesh: MeshData, name: &str, y: f32) {
        self.next_id += 1;
        let full = format!("{}{}", name, self.next_id);
        let mut o = Object::new(&full, mesh, Vec3::new(0.0, y, 0.0));
        o.color = PALETTE[(self.next_id as usize) % PALETTE.len()];
        self.objects.push(o);
        self.selected = self.objects.len() - 1;
        self.set_status(&format!("added {}", full));
    }

    fn import_text(&mut self, text: &str) -> bool {
        match import_obj(text) {
            Ok(mesh) => {
                self.next_id += 1;
                let name = format!("import{}", self.next_id);
                let mut o = Object::new(&name, mesh, Vec3::ZERO);
                o.color = PALETTE[(self.next_id as usize) % PALETTE.len()];
                let (lo, hi) = o.mesh.bounds();
                let c = (lo + hi) * 0.5;
                o.transform.pos = c;
                let size = (hi - lo).length().max(1.0);
                self.objects.push(o);
                self.selected = self.objects.len() - 1;
                self.target = c;
                self.dist = (size * 2.2).clamp(2.0, 30.0);
                self.set_status(&format!("imported {}", name));
                true
            }
            Err(_) => {
                self.set_status("import failed: bad obj file");
                false
            }
        }
    }

    fn export(&mut self) {
        let text = export_objects(&self.objects);
        let ok = save_download("tinyblend.obj", text.as_bytes());
        if ok {
            self.set_status("exported tinyblend.obj");
        } else {
            self.set_status("export failed");
        }
    }

    fn apply_frame(&mut self) {
        let f = self.frame;
        for o in self.objects.iter_mut() {
            if let Some(t) = o.sample(f) {
                o.transform = t;
            }
        }
    }

    fn set_frame(&mut self, f: u32) {
        let f = f.clamp(1, MAX_FRAME);
        if f != self.frame {
            self.frame = f;
            self.play_pos = (f - 1) as f32;
            self.apply_frame();
        }
    }

    fn selected_obj(&self) -> Option<&Object> {
        self.objects.get(self.selected)
    }

    pub fn frame(&mut self, win: &mut Window, dt: f32) -> bool {
        if !win.pump() {
            return false;
        }
        let dt = dt.clamp(0.0, 0.1);
        if dt > 0.0 {
            self.fps += (1.0 / dt - self.fps) * 0.08;
        }
        self.time += dt;
        if self.status_time > 0.0 {
            self.status_time -= dt;
        }
        self.handle_input(win, dt);
        self.mode_key_actions(win, dt);
        self.update_camera(dt);
        self.render();
        true
    }

    fn update_camera(&mut self, dt: f32) {
        let k = 1.0 - (-16.0 * dt).exp();
        self.cyaw += (self.yaw - self.cyaw) * k;
        self.cpitch += (self.pitch - self.cpitch) * k;
        self.cdist += (self.dist - self.cdist) * k;
        self.ctarget = self.ctarget + (self.target - self.ctarget) * k;
    }

    fn handle_input(&mut self, win: &mut Window, dt: f32) {
        let p = win.mouse_logical();
        self.mouse = p;
        let (mx, my) = (p.0.round() as i32, p.1.round() as i32);
        let dx = p.0 - self.prev_mouse.0;
        let dy = p.1 - self.prev_mouse.1;
        self.prev_mouse = p;
        let wheel = win.wheel();
        let in_view = mx > LEFT_W && mx < W as i32 - RIGHT_W && my > TOP_H && my < H as i32 - TL_H;
        let in_tl = my >= H as i32 - TL_H;
        let ldown = win.mouse_down(MouseButton::Left);
        let lpress = win.mouse_pressed(MouseButton::Left);
        let rdown = win.mouse_down(MouseButton::Right);
        let rpress = win.mouse_pressed(MouseButton::Right);
        let mdown = win.mouse_down(MouseButton::Middle);
        let mpress = win.mouse_pressed(MouseButton::Middle);

        if win.key_pressed(vk::H) {
            self.show_help = !self.show_help;
        }
        if win.key_pressed(vk::G) {
            self.show_grid = !self.show_grid;
        }
        if win.key_pressed(vk::TAB) {
            self.mode = self.mode.next();
            self.set_status(&format!("mode: {}", self.mode.label()));
        }
        if win.key_pressed(vk::SPACE) {
            self.playing = !self.playing;
            if self.playing {
                self.play_pos = (self.frame - 1) as f32;
            }
            self.set_status(if self.playing { "playing" } else { "paused" });
        }
        if win.key_pressed(vk::I) {
            if let Some(o) = self.objects.get_mut(self.selected) {
                o.insert_key(self.frame);
                self.set_status(&format!("key inserted at frame {}", self.frame));
            }
        }
        if win.key_pressed(vk::O) {
            self.export();
        }
        if win.key_pressed(vk::LEFT) {
            let f = self.frame;
            self.set_frame(if f <= 1 { MAX_FRAME } else { f - 1 });
        }
        if win.key_pressed(vk::RIGHT) {
            let f = self.frame;
            self.set_frame(if f >= MAX_FRAME { 1 } else { f + 1 });
        }
        if self.playing {
            self.play_pos += dt * 24.0;
            let f = 1 + ((self.play_pos as u32) % MAX_FRAME);
            if f != self.frame {
                self.frame = f;
                self.apply_frame();
            }
        }

        if (rpress || rdown) && (in_view || self.orbiting) {
            if rpress {
                self.orbiting = true;
            }
            if self.orbiting && rdown {
                self.yaw -= dx * 0.008;
                self.pitch = (self.pitch + dy * 0.008).clamp(-1.45, 1.45);
            }
            if !rdown {
                self.orbiting = false;
            }
        } else if !rdown {
            self.orbiting = false;
        }
        if (mpress || mdown) && (in_view || self.panning) {
            if mpress {
                self.panning = true;
            }
            if self.panning && mdown {
                let (right, up, _) = self.basis();
                let s = self.wpp();
                self.target = self.target - right * (dx * s) + up * (dy * s);
            }
            if !mdown {
                self.panning = false;
            }
        } else if !mdown {
            self.panning = false;
        }
        if wheel != 0.0 && in_view {
            self.dist = (self.dist * 0.88f32.powf(wheel)).clamp(1.2, 40.0);
        }

        if self.show_help {
            if lpress && in_view {
                self.show_help = false;
            }
        } else if lpress && in_tl {
            self.set_frame(x_to_frame(mx));
            self.playing = false;
        } else if ldown && in_tl && self.acting {
            self.set_frame(x_to_frame(mx));
        } else if lpress && mx < LEFT_W && my > TOP_H && my < H as i32 - TL_H {
            let row = (my - TOP_H - 30) / 24;
            if (0..4).contains(&row) {
                self.mode = match row {
                    0 => Mode::Object,
                    1 => Mode::Edit,
                    2 => Mode::Sculpt,
                    _ => Mode::Pose,
                };
                self.set_status(&format!("mode: {}", self.mode.label()));
            }
        } else if lpress && mx > W as i32 - RIGHT_W && my > TOP_H && my < H as i32 - TL_H {
            let row = (my - TOP_H - 30) / 20;
            if (0..9).contains(&row) && (row as usize) < self.objects.len() {
                self.selected = row as usize;
                self.set_status(&format!("selected {}", self.objects[self.selected].name));
            } else {
                let row_x0 = W as i32 - RIGHT_W + 10;
                if mx >= row_x0 && mx < W as i32 - 10 {
                    if (COLOR_Y - 2..COLOR_Y + 14).contains(&my) {
                        self.cycle_color();
                    } else if (TEX_Y - 2..TEX_Y + 14).contains(&my) {
                        self.cycle_tex();
                    } else if (SHADE_Y - 2..SHADE_Y + 14).contains(&my) {
                        self.cycle_shade();
                    }
                }
            }
        } else if lpress && in_view {
            self.acting = true;
            self.begin_action(mx, my);
        }

        if !ldown {
            self.acting = false;
        } else if self.acting && in_view {
            self.drag_action(dx, dy, dt);
        }

        if !self.acting && in_view && !self.show_help {
            self.hover_keys();
        }
    }

    fn cycle_color(&mut self) {
        if let Some(o) = self.objects.get_mut(self.selected) {
            let idx = PALETTE.iter().position(|c| *c == o.color).unwrap_or(0);
            o.color = PALETTE[(idx + 1) % PALETTE.len()];
            let c = o.color;
            self.set_status(&format!("color {:06x}", c & 0xFFFFFF));
        }
    }

    fn cycle_tex(&mut self) {
        if let Some(o) = self.objects.get_mut(self.selected) {
            o.tex = o.tex.next();
            let l = o.tex.label();
            self.set_status(&format!("texture: {}", l));
        }
    }

    fn cycle_shade(&mut self) {
        if let Some(o) = self.objects.get_mut(self.selected) {
            o.shade = o.shade.next();
            let l = o.shade.label();
            self.set_status(&format!("shading: {}", l));
        }
    }

    fn hover_keys(&mut self) {
        if self.objects.is_empty() {
            return;
        }
        match self.mode {
            Mode::Object => {
                if self.objects[self.selected].rig.is_none() && false {
                    self.set_status("no rig");
                }
            }
            Mode::Pose => {
                if self.selected_obj().map(|o| o.rig.is_none()).unwrap_or(true) {
                    self.set_status("no rig - object mode, press b");
                }
            }
            _ => {}
        }
    }

    fn begin_action(&mut self, mx: i32, my: i32) {
        match self.mode {
            Mode::Object => {
                if let Some(oi) = self.pick_object(mx as f32, my as f32) {
                    self.selected = oi;
                    self.set_status(&format!("selected {}", self.objects[oi].name));
                } else {
                    self.acting = false;
                }
            }
            Mode::Edit => {
                let oi = self.selected;
                if let Some(o) = self.objects.get(oi) {
                    let wv = o.world_verts();
                    let cam = self.camera();
                    let vp = self.vp(&cam);
                    let mut best: Option<(f32, usize)> = None;
                    for (i, v) in wv.iter().enumerate() {
                        if let Some((sx, sy)) = project(&vp, *v) {
                            let d = ((sx - mx as f32).powi(2) + (sy - my as f32).powi(2)).sqrt();
                            if d < 24.0 && best.map(|(bd, _)| d < bd).unwrap_or(true) {
                                best = Some((d, i));
                            }
                        }
                    }
                    if let Some((_, vi)) = best {
                        if let Some(o) = self.objects.get_mut(self.selected) {
                            o.selected_vert = Some(vi);
                            self.set_status(&format!("vertex {}", vi));
                        }
                    } else {
                        self.acting = false;
                    }
                }
            }
            Mode::Sculpt => {
                if self.selected_obj().is_none() {
                    self.acting = false;
                }
            }
            Mode::Pose => {
                let oi = self.selected;
                let Some(o) = self.objects.get(oi) else {
                    self.acting = false;
                    return;
                };
                let Some(rig) = &o.rig else {
                    self.acting = false;
                    return;
                };
                let cum = bone_pose(rig);
                let m = o.transform.matrix();
                let cam = self.camera();
                let vp = self.vp(&cam);
                let mut best: Option<(f32, usize)> = None;
                for (i, b) in rig.bones.iter().enumerate() {
                    let _ = b;
                    let head = m.transform_point(cum[i].0);
                    let tail_local = rig.bones[i].tail;
                    let off = tail_local - rig.bones[i].head;
                    let tail = m.transform_point(cum[i].0 + rot_z(off, cum[i].1));
                    let Some((hx, hy)) = project(&vp, head) else { continue };
                    let Some((tx, ty)) = project(&vp, tail) else { continue };
                    let d = seg_dist_2d(mx as f32, my as f32, hx, hy, tx, ty);
                    if d < 26.0 && best.map(|(bd, _)| d < bd).unwrap_or(true) {
                        best = Some((d, i));
                    }
                }
                if let Some((_, bi)) = best {
                    if let Some(o) = self.objects.get_mut(self.selected) {
                        o.selected_bone = bi;
                    }
                    self.set_status(&format!("bone {}", bi));
                } else {
                    self.acting = false;
                }
            }
        }
    }

    fn drag_action(&mut self, dx: f32, dy: f32, dt: f32) {
        if dx == 0.0 && dy == 0.0 {
            if self.mode == Mode::Sculpt && self.brush == Brush::Inflate {
                self.sculpt_inflate(0.0);
            }
            return;
        }
        match self.mode {
            Mode::Object => {
                let delta = self.screen_delta(dx, dy);
                if let Some(o) = self.objects.get_mut(self.selected) {
                    o.transform.pos = o.transform.pos + delta;
                }
            }
            Mode::Edit => {
                let delta = self.screen_delta(dx, dy);
                if let Some(o) = self.objects.get_mut(self.selected) {
                    let Some(vi) = o.selected_vert else { return };
                    if vi >= o.mesh.verts.len() {
                        return;
                    }
                    let rinv = Mat4::rotation_y(-o.transform.rot.y)
                        .mul(&Mat4::rotation_x(-o.transform.rot.x))
                        .mul(&Mat4::rotation_z(-o.transform.rot.z));
                    let s = o.transform.scale.max(1e-4);
                    let local = rinv.transform_point(delta) * (1.0 / s);
                    o.mesh.verts[vi] = o.mesh.verts[vi] + local;
                }
            }
            Mode::Sculpt => match self.brush {
                Brush::Inflate => {
                    let amt = (dt * 60.0).clamp(0.0, 2.0);
                    self.sculpt_inflate(amt);
                }
                Brush::Grab => {
                    let delta = self.screen_delta(dx, dy);
                    self.sculpt_grab(delta);
                }
            },
            Mode::Pose => {
                if let Some(o) = self.objects.get_mut(self.selected) {
                    if let Some(rig) = o.rig.as_mut() {
                        let bi = o.selected_bone.min(rig.bones.len().saturating_sub(1));
                        if !rig.bones.is_empty() {
                            rig.bones[bi].angle += dx * 0.012;
                        }
                    }
                }
            }
        }
    }

    fn sculpt_positions(&self) -> Vec<(usize, f32, f32)> {
        let Some(o) = self.objects.get(self.selected) else { return Vec::new() };
        let cam = self.camera();
        let vp = self.vp(&cam);
        let wv = o.world_verts();
        let (mx, my) = self.mouse;
        let r = self.brush_px;
        let mut out = Vec::new();
        for (i, v) in wv.iter().enumerate() {
            if let Some((sx, sy)) = project(&vp, *v) {
                let d = ((sx - mx).powi(2) + (sy - my).powi(2)).sqrt();
                if d < r {
                    let fall = 1.0 - d / r;
                    out.push((i, d, fall * fall));
                }
            }
        }
        out
    }

    fn sculpt_inflate(&mut self, amount: f32) {
        if amount <= 0.0 {
            return;
        }
        let hits = self.sculpt_positions();
        if hits.is_empty() {
            return;
        }
        let Some(o) = self.objects.get_mut(self.selected) else { return };
        let normals = o.mesh.vertex_normals();
        for (i, _, fall) in hits {
            if i < o.mesh.verts.len() {
                let n = normals[i];
                o.mesh.verts[i] = o.mesh.verts[i] + n * (0.018 * amount * fall);
            }
        }
    }

    fn sculpt_grab(&mut self, world_delta: Vec3) {
        let hits = self.sculpt_positions();
        if hits.is_empty() {
            return;
        }
        let Some(o) = self.objects.get_mut(self.selected) else { return };
        let rinv = Mat4::rotation_y(-o.transform.rot.y)
            .mul(&Mat4::rotation_x(-o.transform.rot.x))
            .mul(&Mat4::rotation_z(-o.transform.rot.z));
        let s = o.transform.scale.max(1e-4);
        let local = rinv.transform_point(world_delta) * (1.0 / s);
        for (i, _, fall) in hits {
            if i < o.mesh.verts.len() {
                o.mesh.verts[i] = o.mesh.verts[i] + local * fall;
            }
        }
    }

    fn mode_key_actions(&mut self, win: &Window, dt: f32) {
        let sel = self.selected;
        if sel >= self.objects.len() {
            return;
        }
        match self.mode {
            Mode::Object => {
                if win.key_pressed(vk::DIGIT1) {
                    self.add_primitive(MeshData::cube(), "cube", 1.0);
                }
                if win.key_pressed(vk::DIGIT2) {
                    self.add_primitive(MeshData::sphere(18, 10), "sphere", 1.0);
                }
                if win.key_pressed(vk::DIGIT3) {
                    self.add_primitive(MeshData::cylinder(18), "cyl", 1.0);
                }
                if win.key_pressed(vk::DIGIT4) {
                    self.add_primitive(MeshData::cone(18), "cone", 1.0);
                }
                if win.key_pressed(vk::DIGIT5) {
                    self.add_primitive(MeshData::plane(), "plane", 0.02);
                }
                if win.key_pressed(vk::C) {
                    let mut copy = self.objects[sel].clone();
                    self.next_id += 1;
                    copy.name = format!("{}-{}", self.objects[sel].name, self.next_id);
                    copy.transform.pos.x += 2.6;
                    copy.keys.clear();
                    self.objects.push(copy);
                    self.selected = self.objects.len() - 1;
                    let n = self.objects[self.selected].name.clone();
                    self.set_status(&format!("duplicated {}", n));
                }
                if win.key_pressed(vk::X) && self.objects.len() > 1 {
                    let name = self.objects[sel].name.clone();
                    self.objects.remove(sel);
                    self.selected = sel.min(self.objects.len() - 1);
                    self.set_status(&format!("deleted {}", name));
                }
                if win.key_pressed(vk::B) {
                    let o = &mut self.objects[sel];
                    if o.rig.is_some() {
                        self.set_status("rig already exists");
                    } else {
                        o.create_rig();
                        self.set_status("rig added - tab to pose");
                    }
                }
                if win.key_pressed(vk::T) {
                    self.cycle_tex();
                }
                if win.key_pressed(vk::Z) {
                    self.cycle_shade();
                }
                if win.key_pressed(vk::V) {
                    self.cycle_color();
                }
                if win.key_pressed(vk::F) {
                    let o = &self.objects[sel];
                    self.target = o.transform.pos;
                    let (lo, hi) = o.mesh.bounds();
                    let r = (hi - lo).length() * 0.5 * o.transform.scale.max(0.2);
                    self.dist = (r * 3.6).clamp(2.0, 30.0);
                    self.set_status("framed selection");
                }
                if win.key_down(vk::A) {
                    self.objects[sel].transform.rot.y -= 2.6 * dt;
                }
                if win.key_down(vk::D) {
                    self.objects[sel].transform.rot.y += 2.6 * dt;
                }
                if win.key_down(vk::Q) {
                    self.objects[sel].transform.pos.y -= 2.6 * dt;
                }
                if win.key_down(vk::E) {
                    self.objects[sel].transform.pos.y += 2.6 * dt;
                }
                if win.key_down(vk::LBRACKET) {
                    let s = self.objects[sel].transform.scale - 1.2 * dt;
                    self.objects[sel].transform.scale = s.clamp(0.1, 20.0);
                }
                if win.key_down(vk::RBRACKET) {
                    let s = self.objects[sel].transform.scale + 1.2 * dt;
                    self.objects[sel].transform.scale = s.clamp(0.1, 20.0);
                }
            }
            Mode::Edit => {
                if win.key_pressed(vk::E) {
                    if let Some(ti) = self.pick_triangle(sel, self.mouse.0, self.mouse.1) {
                        if self.objects[sel].mesh.extrude_triangle(ti, 0.3) {
                            self.set_status("extruded face");
                        }
                    } else {
                        self.set_status("point at a face to extrude");
                    }
                }
                if win.key_pressed(vk::S) {
                    self.objects[sel].mesh.subdivide();
                    self.set_status("subdivided");
                }
                if win.key_pressed(vk::X) {
                    if let Some(vi) = self.objects[sel].selected_vert.take() {
                        if self.objects[sel].mesh.delete_vertex(vi) {
                            self.set_status("deleted vertex");
                        }
                    }
                }
                if win.key_pressed(vk::T) {
                    self.cycle_tex();
                }
                if win.key_pressed(vk::Z) {
                    self.cycle_shade();
                }
                if win.key_pressed(vk::V) {
                    self.cycle_color();
                }
            }
            Mode::Sculpt => {
                if win.key_pressed(vk::Z) {
                    self.brush = match self.brush {
                        Brush::Inflate => Brush::Grab,
                        Brush::Grab => Brush::Inflate,
                    };
                    let l = match self.brush {
                        Brush::Inflate => "inflate",
                        Brush::Grab => "grab",
                    };
                    self.set_status(&format!("brush: {}", l));
                }
                if win.key_down(vk::LBRACKET) {
                    self.brush_px = (self.brush_px - 90.0 * dt).clamp(20.0, 180.0);
                }
                if win.key_down(vk::RBRACKET) {
                    self.brush_px = (self.brush_px + 90.0 * dt).clamp(20.0, 180.0);
                }
                if win.key_down(vk::A) {
                    let sel = self.selected;
                    if let Some(o) = self.objects.get_mut(sel) {
                        o.transform.rot.y -= 2.6 * dt;
                    }
                }
                if win.key_down(vk::D) {
                    let sel = self.selected;
                    if let Some(o) = self.objects.get_mut(sel) {
                        o.transform.rot.y += 2.6 * dt;
                    }
                }
            }
            Mode::Pose => {
                if win.key_pressed(vk::X) {
                    if let Some(o) = self.objects.get_mut(sel) {
                        if let Some(rig) = o.rig.as_mut() {
                            for b in rig.bones.iter_mut() {
                                b.angle = 0.0;
                            }
                            self.set_status("pose reset");
                        }
                    }
                }
                if win.key_down(vk::A) {
                    if let Some(o) = self.objects.get_mut(sel) {
                        if let Some(rig) = o.rig.as_mut() {
                            if !rig.bones.is_empty() {
                                let bi = o.selected_bone.min(rig.bones.len() - 1);
                                rig.bones[bi].angle -= 2.4 * dt;
                            }
                        }
                    }
                }
                if win.key_down(vk::D) {
                    if let Some(o) = self.objects.get_mut(sel) {
                        if let Some(rig) = o.rig.as_mut() {
                            if !rig.bones.is_empty() {
                                let bi = o.selected_bone.min(rig.bones.len() - 1);
                                rig.bones[bi].angle += 2.4 * dt;
                            }
                        }
                    }
                }
            }
        }
    }

    fn render(&mut self) {
        let cam = self.camera();
        let vp = self.vp(&cam);
        let fb = &mut self.fb;
        fb.clear(BG);

        if self.show_grid {
            for i in -10..=10 {
                let fi = i as f32;
                draw_world_line(fb, &vp, Vec3::new(-10.0, 0.0, fi), Vec3::new(10.0, 0.0, fi), GRID);
                draw_world_line(fb, &vp, Vec3::new(fi, 0.0, -10.0), Vec3::new(fi, 0.0, 10.0), GRID);
            }
            draw_world_line(fb, &vp, Vec3::new(-10.0, 0.0, 0.0), Vec3::new(10.0, 0.0, 0.0), AXIS_X);
            draw_world_line(fb, &vp, Vec3::new(0.0, 0.0, -10.0), Vec3::new(0.0, 0.0, 10.0), AXIS_Z);
        }

        let tex_checker = self.tex_checker.clone();
        let tex_stripes = self.tex_stripes.clone();
        let tex_dots = self.tex_dots.clone();
        self.r3d.begin();

        for (oi, obj) in self.objects.iter().enumerate() {
            let dv = obj.deformed_verts();
            let model = obj.transform.matrix();
            let is_sel = oi == self.selected;
            let wire = obj.shade == Shade::Wire;
            if !wire {
                let mut verts = Vec::with_capacity(obj.mesh.tris.len() * 3);
                let mut uvs = Vec::with_capacity(obj.mesh.tris.len() * 3);
                let mut tris = Vec::with_capacity(obj.mesh.tris.len());
                for t in &obj.mesh.tris {
                    let ia = t[0] as usize;
                    let ib = t[1] as usize;
                    let ic = t[2] as usize;
                    if ia >= dv.len() || ib >= dv.len() || ic >= dv.len() {
                        continue;
                    }
                    let base = verts.len() as u32;
                    for k in [ia, ib, ic] {
                        let v = dv[k];
                        verts.push(v);
                        uvs.push([v.x * 0.32 + 0.5, v.y * 0.32 + 0.5]);
                    }
                    tris.push(Triangle { a: base, b: base + 1, c: base + 2, color: obj.color });
                }
                let mesh = Mesh::with_uvs(verts, uvs, tris);
                let texture = match obj.tex {
                    TexKind::None => None,
                    TexKind::Checker => tex_checker.clone(),
                    TexKind::Stripes => tex_stripes.clone(),
                    TexKind::Dots => tex_dots.clone(),
                };
                let mat = Material {
                    color: 0xFFFF_FFFF,
                    texture,
                    unlit: obj.shade == Shade::Unlit,
                    shader: None,
                };
                self.r3d.draw_mesh_with(fb, &cam, &mesh, &model, &mat);
            }
            if wire || (is_sel && (self.mode == Mode::Edit || self.mode == Mode::Sculpt)) {
                let wv: Vec<Vec3> = dv.iter().map(|v| model.transform_point(*v)).collect();
                for t in &obj.mesh.tris {
                    let ia = t[0] as usize;
                    let ib = t[1] as usize;
                    let ic = t[2] as usize;
                    if ia >= wv.len() || ib >= wv.len() || ic >= wv.len() {
                        continue;
                    }
                    let c = if wire { obj.color } else { LINE };
                    draw_world_line(fb, &vp, wv[ia], wv[ib], c);
                    draw_world_line(fb, &vp, wv[ib], wv[ic], c);
                    draw_world_line(fb, &vp, wv[ic], wv[ia], c);
                }
            }
            if is_sel && self.mode == Mode::Edit {
                let wv: Vec<Vec3> = dv.iter().map(|v| model.transform_point(*v)).collect();
                for (vi, v) in wv.iter().enumerate() {
                    if let Some((sx, sy)) = project(&vp, *v) {
                        let sel_v = obj.selected_vert == Some(vi);
                        let s = if sel_v { 4 } else { 2 };
                        let c = if sel_v { ACCENT } else { TEXT };
                        fb.fill_rect(sx.round() as i32 - s, sy.round() as i32 - s, s * 2, s * 2, c);
                    }
                }
            }
            if let Some(rig) = &obj.rig {
                if is_sel && (self.mode == Mode::Pose || self.mode == Mode::Object) {
                    let cum = bone_pose(rig);
                    for (i, b) in rig.bones.iter().enumerate() {
                        let head = model.transform_point(cum[i].0);
                        let off = b.tail - b.head;
                        let tail = model.transform_point(cum[i].0 + rot_z(off, cum[i].1));
                        let Some((hx, hy)) = project(&vp, head) else { continue };
                        let Some((tx, ty)) = project(&vp, tail) else { continue };
                        let c = if i == obj.selected_bone && self.mode == Mode::Pose { ACCENT } else { 0xFFC8B26A };
                        fb.thick_line(hx.round() as i32, hy.round() as i32, tx.round() as i32, ty.round() as i32, 3, c);
                        fb.fill_circle(hx, hy, 4.0, c);
                        fb.fill_circle(tx, ty, 3.0, c);
                    }
                }
            }
        }

        if self.mode == Mode::Sculpt && !self.show_help {
            let (mx, my) = self.mouse;
            fb.stroke_circle(mx.round() as i32, my.round() as i32, self.brush_px.round() as i32, ACCENT);
            fb.fill_circle(mx, my, 2.0, ACCENT);
        }

        self.draw_ui();
    }

    fn draw_ui(&mut self) {
        let fb = &mut self.fb;
        let w = W as i32;
        let h = H as i32;
        fb.fill_rect(0, 0, w, TOP_H, PANEL);
        fb.fill_rect(0, TOP_H - 1, w, 1, LINE);
        fb.draw_text(14, 12, 2, "tinyblend", TEXT);
        let info = format!(
            "mode {}   obj {}   frame {}   fps {}",
            self.mode.label(),
            self.objects.len(),
            self.frame,
            self.fps.round() as i32
        );
        let iw = Framebuffer::text_width(&info, 1);
        fb.draw_text(w - iw - 14, 14, 1, &info, DIM);

        fb.fill_rect(0, TOP_H, LEFT_W, h - TOP_H - TL_H, PANEL);
        fb.fill_rect(LEFT_W - 1, TOP_H, 1, h - TOP_H - TL_H, LINE);
        fb.draw_text(10, TOP_H + 12, 1, "modes", DIM);
        let modes = [Mode::Object, Mode::Edit, Mode::Sculpt, Mode::Pose];
        for (i, m) in modes.iter().enumerate() {
            let y = TOP_H + 30 + i as i32 * 24;
            let active = self.mode == *m;
            if active {
                fb.fill_rect(6, y - 3, LEFT_W - 12, 20, PANEL2);
                fb.fill_rect(6, y - 3, 2, 20, ACCENT);
            }
            fb.draw_text(16, y, 1, m.label(), if active { TEXT } else { DIM });
        }
        let key_y0 = TOP_H + 30 + 4 * 24 + 16;
        fb.draw_text(10, key_y0, 1, "keys", DIM);
        let lines: &[&str] = match self.mode {
            Mode::Object => &[
                "1 cube   2 sphere",
                "3 cylinder  4 cone",
                "5 plane",
                "lmb drag move",
                "a d rotate  q e up/down",
                "[ ] scale",
                "c duplicate  x delete",
                "b add rig  v color",
                "t texture  z shading",
                "i key  space play",
                "o export obj",
                "left/right scrub",
                "rmb orbit  mmb pan",
                "wheel zoom  f frame",
                "tab next mode  h help",
            ],
            Mode::Edit => &[
                "lmb pick vertex",
                "drag move vertex",
                "e extrude face",
                "s subdivide mesh",
                "x delete vertex",
                "t texture  z shading",
                "v color",
                "rmb orbit  mmb pan",
                "wheel zoom",
                "tab next mode  h help",
            ],
            Mode::Sculpt => &[
                "lmb drag sculpt",
                "z inflate / grab",
                "[ ] brush size",
                "a d rotate object",
                "rmb orbit  mmb pan",
                "wheel zoom",
                "tab next mode  h help",
            ],
            Mode::Pose => &[
                "lmb pick bone",
                "drag rotate bone",
                "a d rotate bone",
                "x reset pose",
                "rmb orbit  mmb pan",
                "wheel zoom",
                "tab next mode  h help",
            ],
        };
        for (i, l) in lines.iter().enumerate() {
            fb.draw_text(12, key_y0 + 16 + i as i32 * 13, 1, l, DIM);
        }

        let rx = w - RIGHT_W;
        fb.fill_rect(rx, TOP_H, RIGHT_W, h - TOP_H - TL_H, PANEL);
        fb.fill_rect(rx, TOP_H, 1, h - TOP_H - TL_H, LINE);
        fb.draw_text(rx + 10, TOP_H + 12, 1, "objects", DIM);
        for (i, o) in self.objects.iter().enumerate().take(9) {
            let y = TOP_H + 30 + i as i32 * 20;
            let sel = i == self.selected;
            if sel {
                fb.fill_rect(rx + 6, y - 3, RIGHT_W - 12, 18, PANEL2);
                fb.fill_rect(rx + 6, y - 3, 2, 18, ACCENT);
            }
            let mut nm: String = o.name.chars().take(24).collect();
            if o.rig.is_some() {
                nm.push('*');
            }
            fb.draw_text(rx + 14, y, 1, &nm, if sel { TEXT } else { DIM });
        }
        if let Some(o) = self.objects.get(self.selected) {
            let px = rx + 10;
            let vi = o.mesh.verts.len();
            let ti = o.mesh.tris.len();
            fb.draw_text(px, PROP_Y, 1, &format!("verts {}  tris {}", vi, ti), TEXT);
            fb.draw_text(
                px,
                PROP_Y + 18,
                1,
                &format!("pos {:.1} {:.1} {:.1}", o.transform.pos.x, o.transform.pos.y, o.transform.pos.z),
                DIM,
            );
            fb.draw_text(
                px,
                PROP_Y + 36,
                1,
                &format!("rot {:.1} {:.1}  s {:.2}", o.transform.rot.x, o.transform.rot.y, o.transform.scale),
                DIM,
            );
            fb.draw_text(px, COLOR_Y, 1, "color", DIM);
            fb.fill_rect(px + 62, COLOR_Y - 2, 24, 11, o.color);
            fb.fill_rect(px + 62, COLOR_Y - 2, 24, 1, LINE);
            fb.draw_text(px, TEX_Y, 1, &format!("texture {}", o.tex.label()), TEXT);
            fb.draw_text(px, SHADE_Y, 1, &format!("shade {}", o.shade.label()), TEXT);
            let rig_txt = match &o.rig {
                Some(r) => format!("rig {} bones", r.bones.len()),
                None => "rig none".to_string(),
            };
            fb.draw_text(px, SHADE_Y + 18, 1, &rig_txt, DIM);
            fb.draw_text(px, SHADE_Y + 36, 1, &format!("keys {}", o.keys.len()), DIM);
            fb.draw_text(px, SHADE_Y + 54, 1, "click rows to cycle", DIM);
        }

        let tl_y = h - TL_H;
        fb.fill_rect(0, tl_y, w, TL_H, PANEL);
        fb.fill_rect(0, tl_y, w, 1, LINE);
        let head = format!("frame {:03} / {}", self.frame, MAX_FRAME);
        fb.draw_text(16, tl_y + 12, 1, &head, TEXT);
        let play = if self.playing { "playing" } else { "paused" };
        fb.draw_text(160, tl_y + 12, 1, play, DIM);
        let (tx, ty, tw, th) = track_rect();
        fb.fill_rect(tx, ty, tw, th, PANEL2);
        fb.fill_rect(tx, ty, tw, 1, LINE);
        for f in (1..=MAX_FRAME).step_by(10) {
            let x = frame_to_x(f);
            fb.fill_rect(x, ty + th - 6, 1, 6, LINE);
        }
        for f in [1u32, 30, 60, 90, 120] {
            let x = frame_to_x(f);
            let label = format!("{}", f);
            let lw = Framebuffer::text_width(&label, 1);
            fb.draw_text((x - lw / 2).clamp(tx, tx + tw - lw), ty + th + 3, 1, &label, DIM);
        }
        if let Some(o) = self.objects.get(self.selected) {
            for k in &o.keys {
                let x = frame_to_x(k.frame);
                fb.fill_rect(x - 2, ty + 4, 4, th - 8, ACCENT);
            }
        }
        let cx = frame_to_x(self.frame);
        fb.fill_rect(cx - 1, ty - 4, 2, th + 8, TEXT);
        fb.fill_rect(cx - 4, ty - 7, 8, 5, TEXT);
        let hint = if self.status_time > 0.0 && !self.status.is_empty() {
            self.status.clone()
        } else {
            "space play/pause   i insert key   o export obj   h help   tab next mode".to_string()
        };
        fb.draw_text(16, tl_y + TL_H - 18, 1, &hint, if self.status_time > 0.0 { ACCENT } else { DIM });

        if self.show_help {
            let hx = w / 2 - 330;
            let hy = 110;
            fb.fill_rect_blend(hx, hy, 660, 500, rgba(16, 17, 20, 242));
            fb.fill_rect(hx, hy, 660, 1, LINE);
            fb.draw_text(hx + 20, hy + 16, 2, "tinyblend help", TEXT);
            let help = [
                "tab   cycle mode: object / edit / sculpt / pose",
                "rmb drag  orbit camera     mmb drag  pan     wheel  zoom",
                "f     frame selected object     g  toggle grid     h  close help",
                "",
                "object mode",
                "  1..5  add cube / sphere / cylinder / cone / plane",
                "  lmb drag moves the object in the view plane",
                "  a d rotate around y     q e move up / down     [ ] scale",
                "  c duplicate     x delete     f frame     v cycle color",
                "  t cycle texture     z cycle shading (solid / unlit / wire)",
                "  b add a 2-bone rig     i insert keyframe     space play/pause",
                "  left / right arrows scrub frames     o export tinyblend.obj",
                "",
                "edit mode",
                "  lmb pick and drag a vertex     e extrude the face under cursor",
                "  s subdivide whole mesh     x delete selected vertex",
                "",
                "sculpt mode",
                "  lmb drag to sculpt     z switch inflate / grab     [ ] brush size",
                "",
                "pose mode",
                "  lmb pick bone and drag to rotate it     a d rotate     x reset pose",
                "",
                "files",
                "  export downloads tinyblend.obj (native writes to the working dir)",
                "  import: native tinyblend <file.obj>; web button on the webplay page",
            ];
            for (i, l) in help.iter().enumerate() {
                fb.draw_text(hx + 20, hy + 50 + i as i32 * 15, 1, l, if l.ends_with("mode") || *l == "files" { ACCENT } else { TEXT });
            }
        }
    }
}

#[inline]
fn seg_dist_2d(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let abx = bx - ax;
    let aby = by - ay;
    let len2 = abx * abx + aby * aby;
    if len2 < 1e-6 {
        return ((px - ax).powi(2) + (py - ay).powi(2)).sqrt();
    }
    let t = (((px - ax) * abx + (py - ay) * aby) / len2).clamp(0.0, 1.0);
    let cx = ax + abx * t;
    let cy = ay + aby * t;
    ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
}

fn ray_tri(o: Vec3, d: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Option<f32> {
    let e1 = b - a;
    let e2 = c - a;
    let p = d.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-7 {
        return None;
    }
    let inv = 1.0 / det;
    let tvec = o - a;
    let u = tvec.dot(p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = tvec.cross(e1);
    let v = d.dot(q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = e2.dot(q) * inv;
    if t > 1e-4 {
        Some(t)
    } else {
        None
    }
}

fn draw_world_line(fb: &mut Framebuffer, vp: &Mat4, a: Vec3, b: Vec3, color: u32) {
    if let (Some((ax, ay)), Some((bx, by))) = (project(vp, a), project(vp, b)) {
        fb.line(ax.round() as i32, ay.round() as i32, bx.round() as i32, by.round() as i32, color);
    }
}

fn track_rect() -> (i32, i32, i32, i32) {
    (24, H as i32 - TL_H + 40, W as i32 - 48, 26)
}

fn frame_to_x(f: u32) -> i32 {
    let (x, _, w, _) = track_rect();
    let t = (f.clamp(1, MAX_FRAME) - 1) as f32 / (MAX_FRAME - 1) as f32;
    x + (t * (w - 2) as f32).round() as i32
}

fn x_to_frame(x: i32) -> u32 {
    let (tx, _, tw, _) = track_rect();
    let t = ((x - tx) as f32 / (tw - 2) as f32).clamp(0.0, 1.0);
    1 + (t * (MAX_FRAME - 1) as f32).round() as u32
}

fn save_download(name: &str, data: &[u8]) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe {
            tt_save(name.as_ptr(), name.len(), data.as_ptr(), data.len());
        }
        true
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::write(name, data).is_ok()
    }
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "tinytri")]
extern "C" {
    fn tt_save(name: *const u8, name_len: usize, data: *const u8, data_len: usize);
}

pub fn window_options() -> WindowOptions {
    WindowOptions {
        width: W,
        height: H,
        mode: WindowMode::Windowed,
        resizable: true,
        maximized: false,
        always_on_top: false,
        present: PresentMode::Auto,
    }
}

pub fn run() {
    let mut win = Window::new("tinyblend", window_options());
    let mut app = App::new();
    if let Some(path) = std::env::args().nth(1) {
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                if !app.import_text(&text) {
                    eprintln!("tinyblend: could not import {path}");
                }
            }
            Err(e) => eprintln!("tinyblend: {path}: {e}"),
        }
    }
    let mut last = std::time::Instant::now();
    let cap: usize = std::env::var("TINYTRI_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX);
    let mut frames = 0usize;
    loop {
        let start = std::time::Instant::now();
        let dt = (start - last).as_secs_f32().min(0.05);
        last = start;
        if !app.frame(&mut win, dt) {
            break;
        }
        win.present(&app.fb);
        frames += 1;
        if frames >= cap {
            break;
        }
        crate::window::wait_frame(start, 60.0);
    }
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static APP: std::cell::RefCell<Option<(Window, App)>> = const { std::cell::RefCell::new(None) };
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn tt_tinyblend_frame(dt_ms: f32) -> i32 {
    APP.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            let win = Window::new("tinyblend", window_options());
            *slot = Some((win, App::new()));
        }
        let (win, app) = slot.as_mut().unwrap();
        let dt = (dt_ms * 0.001).clamp(0.0, 0.05);
        if !app.frame(win, dt) {
            return 0;
        }
        win.present(&app.fb);
        1
    })
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn tt_import(ptr: *const u8, len: usize) -> i32 {
    if ptr.is_null() || len == 0 || len > 32 * 1024 * 1024 {
        return 0;
    }
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let Ok(text) = std::str::from_utf8(bytes) else {
        return 0;
    };
    APP.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            return 0;
        }
        if let Some((_, app)) = slot.as_mut() {
            if app.import_text(text) {
                1
            } else {
                0
            }
        } else {
            0
        }
    })
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn tt_alloc(len: usize) -> *mut u8 {
    let mut buf = vec![0u8; len.min(32 * 1024 * 1024).max(1)];
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obj_roundtrip_keeps_geometry() {
        let o = Object::new("cube", MeshData::cube(), Vec3::new(0.0, 1.0, 0.0));
        let text = export_objects(&[o]);
        let mesh = import_obj(&text).expect("obj should parse");
        assert_eq!(mesh.verts.len(), 8);
        assert_eq!(mesh.tris.len(), 12);
    }

    #[test]
    fn rig_bone_angle_moves_bound_vertices() {
        let mut o = Object::new("cube", MeshData::cube(), Vec3::new(0.0, 1.0, 0.0));
        o.create_rig();
        let before = o.deformed_verts();
        if let Some(rig) = o.rig.as_mut() {
            rig.bones[0].angle = 0.8;
        }
        let after = o.deformed_verts();
        let moved = before.iter().zip(after.iter()).filter(|(a, b)| (**a - **b).length() > 0.05).count();
        assert!(moved > 0, "posing a bone must deform vertices");
    }

    #[test]
    fn extrude_adds_three_verts_and_six_tris() {
        let mut m = MeshData::cube();
        assert!(m.extrude_triangle(0, 0.3));
        assert_eq!(m.verts.len(), 11);
        assert_eq!(m.tris.len(), 18);
    }

    #[test]
    fn keyframes_interpolate() {
        let mut o = Object::new("cube", MeshData::cube(), Vec3::new(0.0, 1.0, 0.0));
        o.insert_key(1);
        o.transform.pos = Vec3::new(0.0, 4.0, 0.0);
        o.insert_key(11);
        let mid = o.sample(6).expect("middle sample");
        assert!((mid.pos.y - 2.5).abs() < 0.01, "mid y {}", mid.pos.y);
    }
}
