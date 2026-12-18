use crate::fb::{lerp_color, rgb, rgba, Framebuffer};
use crate::math::{Mat4, Vec3};
use crate::mesh3d::{Camera, Mesh, Renderer3D};
use crate::window::{PresentMode, WindowMode, WindowOptions};
use crate::Window;

pub const W: usize = 1280;
pub const H: usize = 720;

pub struct App {
    fb: Framebuffer,
    r3d: Renderer3D,
    cube: Mesh,
    cam: Camera,
    sky: Vec<u32>,
    angle: f32,
    fps: f32,
    frame: usize,
}

impl App {
    pub fn new() -> App {
        let top = rgb(12, 14, 26);
        let bottom = rgb(46, 38, 78);
        let sky: Vec<u32> = (0..H)
            .map(|y| lerp_color(top, bottom, y as f32 / (H - 1) as f32))
            .collect();
        App {
            fb: Framebuffer::new(W, H),
            r3d: Renderer3D::new(W, H),
            cube: Mesh::cube(1.0),
            cam: Camera::look_at(Vec3::new(0.0, 1.25, 4.8), Vec3::ZERO),
            sky,
            angle: 0.6,
            fps: 60.0,
            frame: 0,
        }
    }

    pub fn frame(&mut self, win: &mut Window, dt: f32) -> bool {
        if !win.pump() {
            return false;
        }
        let dt = dt.clamp(0.0, 0.1);
        if dt > 0.0 {
            self.fps += (1.0 / dt - self.fps) * 0.08;
        }
        self.angle += dt * 0.85;
        self.render();
        self.frame += 1;
        true
    }

    fn render(&mut self) {
        let fb = &mut self.fb;
        for (y, c) in self.sky.iter().enumerate() {
            fb.fill_rect(0, y as i32, W as i32, 1, *c);
        }
        self.r3d.begin();
        let model = Mat4::rotation_y(self.angle).mul(&Mat4::rotation_x(self.angle * 0.55));
        self.r3d.draw_mesh(fb, &self.cam, &self.cube, &model);
        fb.fill_rect_blend(12, 12, 236, 44, rgba(8, 10, 20, 170));
        fb.draw_text(24, 20, 2, "tinycube", rgb(255, 255, 255));
        fb.draw_text(24, 38, 1, "esc to quit", rgb(170, 180, 210));
        let fps = format!("fps {}", self.fps.round() as i32);
        let tw = Framebuffer::text_width(&fps, 2);
        fb.draw_text(W as i32 - tw - 16, 20, 2, &fps, rgb(150, 230, 170));
        fb.draw_text(
            16,
            H as i32 - 22,
            1,
            "software raster  z-buffer  flat shading",
            rgb(140, 150, 180),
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
        present: PresentMode::Auto,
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
