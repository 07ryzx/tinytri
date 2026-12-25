
use crate::fb::Framebuffer;
use crate::window::{MouseButton, WindowMode, WindowOptions};

#[link(wasm_import_module = "tinytri")]
extern "C" {
    fn tt_present(ptr: *const u32, w: u32, h: u32);
    fn tt_key_down(vk: u32) -> i32;
    fn tt_key_pressed(vk: u32) -> i32;
    fn tt_mouse_x() -> f32;
    fn tt_mouse_y() -> f32;
    fn tt_mouse_down(btn: u32) -> i32;
    fn tt_mouse_pressed(btn: u32) -> i32;
    fn tt_wheel() -> f32;
    fn tt_canvas_w() -> f32;
    fn tt_canvas_h() -> f32;
}

pub struct Window {
    wheel: f32,
}

impl Window {
    pub fn new(_title: &str, opts: WindowOptions) -> Window {
        let _ = (opts.width, opts.height);
        Window { wheel: 0.0 }
    }

    pub fn pump(&mut self) -> bool {
        self.wheel = unsafe { tt_wheel() };
        true
    }

    pub fn key_down(&self, vk: u32) -> bool {
        unsafe { tt_key_down(vk & 0xFF) != 0 }
    }

    pub fn key_pressed(&self, vk: u32) -> bool {
        unsafe { tt_key_pressed(vk & 0xFF) != 0 }
    }

    pub fn mouse_down(&self, btn: MouseButton) -> bool {
        unsafe { tt_mouse_down(btn as u32) != 0 }
    }

    pub fn mouse_pressed(&self, btn: MouseButton) -> bool {
        unsafe { tt_mouse_pressed(btn as u32) != 0 }
    }

    pub fn mouse_logical(&self) -> (f32, f32) {
        unsafe { (tt_mouse_x(), tt_mouse_y()) }
    }

    pub fn mouse_client(&self) -> (f32, f32) {
        unsafe { (tt_mouse_x(), tt_mouse_y()) }
    }

    pub fn wheel(&self) -> f32 {
        self.wheel
    }

    pub fn client_size(&self) -> (usize, usize) {
        unsafe { (tt_canvas_w() as usize, tt_canvas_h() as usize) }
    }

    pub fn set_mode(&mut self, _mode: WindowMode) {}
    pub fn set_always_on_top(&mut self, _on: bool) {}
    pub fn set_maximized(&mut self) {}
    pub fn set_vsync(&mut self, _vsync: bool) {}
    pub fn set_esc_quits(&mut self, _esc_quits: bool) {}
    pub fn mode(&self) -> WindowMode {
        WindowMode::Windowed
    }
    pub fn is_gpu_present(&self) -> bool {
        false
    }
    pub fn backend_name(&self) -> &'static str {
        "wasm"
    }
    pub fn has_gpu_3d(&self) -> bool {
        false
    }
    pub fn submit_gpu_mesh(
        &mut self,
        _cam: &crate::mesh3d::Camera,
        _mesh: &crate::mesh3d::Mesh,
        _model: &crate::math::Mat4,
        _light: crate::math::Vec3,
        _ambient: f32,
        _diffuse: f32,
        _unlit: bool,
        _toon: bool,
        _realistic: bool,
        _aspect: f32,
    ) -> bool {
        false
    }

    pub fn present(&mut self, fb: &Framebuffer) {
        unsafe {
            tt_present(fb.px.as_ptr(), fb.w as u32, fb.h as u32);
        }
    }
}
