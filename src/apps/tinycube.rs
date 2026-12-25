use crate::fb::{lerp_color, rgb, rgba, Framebuffer};
use crate::math::{Mat4, Vec3};
use crate::mesh3d::{Camera, Frag, Material, Mesh, Renderer3D, Shader};
use crate::window::{vk, PresentMode, WindowMode, WindowOptions};
use crate::Window;
use std::sync::Arc;

pub const W: usize = 1280;
pub const H: usize = 720;

const FACE_NAMES: [&str; 6] = ["+x right", "-x left", "+y top", "-y bottom", "+z front", "-z back"];

const PALETTE: [(u32, &str); 8] = [
    (0xFFE8524A, "red"),
    (0xFFF4B042, "amber"),
    (0xFF50B27A, "green"),
    (0xFF4884E0, "blue"),
    (0xFF7C60D2, "violet"),
    (0xFFF0EADC, "cream"),
    (0xFF2A9D8F, "teal"),
    (0xFF1C1C1E, "ink"),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Shading {
    Flat,
    Dynamic,
    Realistic,
    Toon,
    Unlit,
}

impl Shading {
    fn name(self) -> &'static str {
        match self {
            Shading::Flat => "flat",
            Shading::Dynamic => "dynamic",
            Shading::Realistic => "realistic",
            Shading::Toon => "toon",
            Shading::Unlit => "unlit",
        }
    }

    fn next(self) -> Self {
        match self {
            Shading::Flat => Shading::Dynamic,
            Shading::Dynamic => Shading::Realistic,
            Shading::Realistic => Shading::Toon,
            Shading::Toon => Shading::Unlit,
            Shading::Unlit => Shading::Flat,
        }
    }
}

pub struct App {
    fb: Framebuffer,
    r3d: Renderer3D,
    cube: Mesh,
    cam: Camera,
    sky: Vec<u32>,
    angle: f32,
    light_t: f32,
    fps: f32,
    backend: &'static str,
    shading: Shading,
    face_sel: usize,
    face_pal: [usize; 6],
}

impl App {
    pub fn new() -> App {
        let top = rgb(12, 14, 26);
        let bottom = rgb(46, 38, 78);
        let sky: Vec<u32> = (0..H)
            .map(|y| lerp_color(top, bottom, y as f32 / (H - 1) as f32))
            .collect();
        let face_pal = [0, 4, 5, 2, 1, 3];
        let mut app = App {
            fb: Framebuffer::new(W, H),
            r3d: Renderer3D::new(W, H),
            cube: Mesh::cube(1.0),
            cam: Camera::look_at(Vec3::new(0.0, 1.25, 4.8), Vec3::ZERO),
            sky,
            angle: 0.6,
            light_t: 0.0,
            fps: 60.0,
            backend: "cpu",
            shading: Shading::Flat,
            face_sel: 0,
            face_pal,
        };
        app.apply_face_colors();
        app
    }

    fn apply_face_colors(&mut self) {
        for face in 0..6 {
            let color = PALETTE[self.face_pal[face]].0;
            self.cube.tris[face * 2].color = color;
            self.cube.tris[face * 2 + 1].color = color;
        }
    }

    pub fn frame(&mut self, win: &mut Window, dt: f32) -> bool {
        if !win.pump() {
            return false;
        }
        self.backend = win.backend_name();
        let dt = dt.clamp(0.0, 0.1);
        if dt > 0.0 {
            self.fps += (1.0 / dt - self.fps) * 0.08;
        }
        self.angle += dt * 0.85;
        self.light_t += dt * 1.35;

        // Shading mode shortcuts
        if win.key_pressed(vk::DIGIT1) { self.shading = Shading::Flat; }
        if win.key_pressed(vk::DIGIT2) { self.shading = Shading::Dynamic; }
        if win.key_pressed(vk::DIGIT3) { self.shading = Shading::Realistic; }
        if win.key_pressed(vk::DIGIT4) { self.shading = Shading::Toon; }
        if win.key_pressed(vk::DIGIT5) { self.shading = Shading::Unlit; }
        if win.key_pressed(vk::TAB) || win.key_pressed(vk::S) {
            self.shading = self.shading.next();
        }

        // Face selection & color cycling
        if win.key_pressed(vk::UP) || win.key_pressed(vk::W) {
            self.face_sel = (self.face_sel + 5) % 6;
        }
        if win.key_pressed(vk::DOWN) {
            self.face_sel = (self.face_sel + 1) % 6;
        }
        if win.key_pressed(vk::RIGHT) || win.key_pressed(vk::D) {
            self.face_pal[self.face_sel] = (self.face_pal[self.face_sel] + 1) % PALETTE.len();
            self.apply_face_colors();
        }
        if win.key_pressed(vk::LEFT) || win.key_pressed(vk::A) {
            self.face_pal[self.face_sel] = (self.face_pal[self.face_sel] + PALETTE.len() - 1) % PALETTE.len();
            self.apply_face_colors();
        }
        if win.key_pressed(vk::R) {
            self.face_pal = [0, 4, 5, 2, 1, 3];
            self.shading = Shading::Flat;
            self.apply_face_colors();
        }
        if win.key_pressed(vk::F11) {
            let next = if win.mode() == WindowMode::Fullscreen { WindowMode::Windowed } else { WindowMode::Fullscreen };
            win.set_mode(next);
        }
        if win.key_pressed(vk::F9) {
            win.set_maximized();
        }

        self.render(win);
        true
    }

    fn render(&mut self, win: &mut Window) {
        let fb = &mut self.fb;
        for (y, c) in self.sky.iter().enumerate() {
            let row = y * fb.w;
            fb.px[row..row + fb.w].fill(*c);
        }

        self.r3d.begin();
        let model = Mat4::rotation_y(self.angle).mul(&Mat4::rotation_x(self.angle * 0.55));
        let (light, ambient, diffuse, unlit, toon) = match self.shading {
            Shading::Flat => (Vec3::new(0.45, 0.8, 0.55).normalize(), 0.26, 0.86, false, false),
            Shading::Dynamic => (Vec3::new(self.light_t.cos() * 0.9, 0.65, self.light_t.sin() * 0.9).normalize(), 0.20, 0.95, false, false),
            Shading::Realistic => (Vec3::new(self.light_t.cos() * 0.7, 0.85, 0.65).normalize(), 0.16, 0.88, false, false),
            Shading::Toon => (Vec3::new(0.45, 0.8, 0.55).normalize(), 0.26, 0.86, false, true),
            Shading::Unlit => (Vec3::new(0.45, 0.8, 0.55).normalize(), 1.0, 0.0, true, false),
        };
        let realistic = self.shading == Shading::Realistic;
        let used_gpu = if win.has_gpu_3d() {
            win.submit_gpu_mesh(&self.cam, &self.cube, &model, light, ambient, diffuse, unlit, toon, realistic, W as f32 / H as f32)
        } else {
            false
        };
        if !used_gpu {
            let mat = match self.shading {
                Shading::Flat | Shading::Dynamic => {
                    self.r3d.light = light;
                    self.r3d.ambient = ambient;
                    self.r3d.diffuse = diffuse;
                    Material::default()
                }
                Shading::Realistic => {
                    self.r3d.light = light;
                    self.r3d.ambient = ambient;
                    self.r3d.diffuse = diffuse;
                    let sh: Shader = Arc::new(|f: Frag| {
                        let r = ((f.base >> 16) & 0xFF) as f32;
                        let g = ((f.base >> 8) & 0xFF) as f32;
                        let b = (f.base & 0xFF) as f32;
                        let diff = 0.18 + 0.74 * f.ndl;
                        let spec = f.ndl.powf(18.0) * 140.0;
                        let rr = (r * diff + spec).clamp(0.0, 255.0) as u32;
                        let gg = (g * diff + spec).clamp(0.0, 255.0) as u32;
                        let bb = (b * diff + spec * 1.05).clamp(0.0, 255.0) as u32;
                        0xFF00_0000 | (rr << 16) | (gg << 8) | bb
                    });
                    Material::shader(sh)
                }
                Shading::Toon => {
                    self.r3d.light = light;
                    let sh: Shader = Arc::new(|f: Frag| {
                        let q = if f.ndl > 0.72 { 1.0 } else if f.ndl > 0.35 { 0.68 } else { 0.34 };
                        let rr = ((((f.base >> 16) & 0xFF) as f32) * q).clamp(0.0, 255.0) as u32;
                        let gg = ((((f.base >> 8) & 0xFF) as f32) * q).clamp(0.0, 255.0) as u32;
                        let bb = (((f.base & 0xFF) as f32) * q).clamp(0.0, 255.0) as u32;
                        0xFF00_0000 | (rr << 16) | (gg << 8) | bb
                    });
                    Material::shader(sh)
                }
                Shading::Unlit => Material { unlit: true, ..Material::default() },
            };
            self.r3d.draw_mesh_with(fb, &self.cam, &self.cube, &model, &mat);
        }

        // Top-left info card
        fb.fill_rect_blend(12, 12, 290, 56, rgba(8, 10, 20, 175));
        fb.draw_text(24, 20, 2, "tinycube", rgb(255, 255, 255));
        let mode_lbl = if used_gpu { "vulkan gpu3d" } else { self.backend };
        let sub = format!("shading: {}   {}", self.shading.name(), mode_lbl);
        fb.draw_text(24, 42, 1, &sub, rgb(175, 190, 220));

        // Top-right fps
        let fps = format!("fps {}", self.fps.round() as i32);
        let tw = Framebuffer::text_width(&fps, 2);
        fb.draw_text(W as i32 - tw - 16, 20, 2, &fps, rgb(150, 230, 170));

        // Face color customizer panel (left side)
        fb.fill_rect_blend(12, 82, 208, 134, rgba(8, 10, 20, 170));
        fb.draw_text(22, 92, 1, "faces  (up/down  l/r)", rgb(165, 175, 205));
        for i in 0..6 {
            let y = 110 + i as i32 * 17;
            let sel = i == self.face_sel;
            let (col, cname) = PALETTE[self.face_pal[i]];
            if sel {
                fb.fill_rect_blend(18, y - 2, 196, 14, rgba(255, 255, 255, 34));
            }
            fb.fill_rect(22, y, 10, 10, col);
            let line = format!("{}  {}", FACE_NAMES[i], cname);
            fb.draw_text(38, y + 1, 1, &line, if sel { rgb(255, 255, 255) } else { rgb(175, 182, 205) });
        }

        // Bottom controls hint (lowercase)
        fb.draw_text(
            16,
            H as i32 - 22,
            1,
            "1-5 / tab shading  up/down face  left/right color  r reset  f11 full  esc quit",
            rgb(155, 165, 195),
        );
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
        present: PresentMode::Vulkan,
    }
}

pub fn run() {
    let mut win = Window::new("tinycube", window_options());
    let mut app = App::new();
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
pub extern "C" fn tt_tinycube_frame(dt_ms: f32) -> i32 {
    APP.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.is_none() {
            let win = Window::new("tinycube", window_options());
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
