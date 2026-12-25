
mod ffi;
mod present;
mod vulkan;
pub mod vulkan3d;

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

use crate::fb::Framebuffer;
use crate::window::{MouseButton, WindowMode, WindowOptions};
use ffi::*;
use present::{letterbox, Presenter};

static KEYS: [AtomicBool; 256] = [const { AtomicBool::new(false) }; 256];
static BUTTONS: [AtomicBool; 3] = [const { AtomicBool::new(false) }; 3];
static MOUSE_X: AtomicI32 = AtomicI32::new(0);
static MOUSE_Y: AtomicI32 = AtomicI32::new(0);
static WHEEL: AtomicI32 = AtomicI32::new(0);
static QUIT: AtomicBool = AtomicBool::new(false);

const VK_ESCAPE: usize = 0x1B;

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: UINT, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        0x0008 => {
            for k in KEYS.iter() {
                k.store(false, Ordering::Relaxed);
            }
            for b in BUTTONS.iter() {
                b.store(false, Ordering::Relaxed);
            }
            ReleaseCapture();
            0
        }
        0x0100 | 0x0104 => {
            KEYS[(wparam & 0xFF) as usize].store(true, Ordering::Relaxed);
            0
        }
        0x0101 | 0x0105 => {
            KEYS[(wparam & 0xFF) as usize].store(false, Ordering::Relaxed);
            0
        }
        0x0200 => {
            MOUSE_X.store((lparam & 0xFFFF) as i16 as i32, Ordering::Relaxed);
            MOUSE_Y.store(((lparam >> 16) & 0xFFFF) as i16 as i32, Ordering::Relaxed);
            0
        }
        0x0201 | 0x0202 | 0x0204 | 0x0205 | 0x0207 | 0x0208 => {
            let idx = match msg {
                0x0201 | 0x0202 => 0,
                0x0204 | 0x0205 => 1,
                _ => 2,
            };
            let down = matches!(msg, 0x0201 | 0x0204 | 0x0207);
            BUTTONS[idx].store(down, Ordering::Relaxed);
            MOUSE_X.store((lparam & 0xFFFF) as i16 as i32, Ordering::Relaxed);
            MOUSE_Y.store(((lparam >> 16) & 0xFFFF) as i16 as i32, Ordering::Relaxed);
            if down {
                SetCapture(hwnd);
            } else if !BUTTONS.iter().any(|b| b.load(Ordering::Relaxed)) {
                ReleaseCapture();
            }
            0
        }
        0x020A => {
            let delta = ((wparam >> 16) & 0xFFFF) as i16 as i32;
            WHEEL.fetch_add(delta, Ordering::Relaxed);
            0
        }
        0x0014 => 1,
        0x0010 => {
            QUIT.store(true, Ordering::Relaxed);
            DestroyWindow(hwnd);
            0
        }
        0x0002 => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn windowed_style(resizable: bool, maximized: bool) -> u32 {
    let mut s = 0x00C0_0000
        | 0x0008_0000
        | 0x0002_0000;
    if resizable || maximized {
        s |= 0x0004_0000 | 0x0001_0000;
    }
    s
}

pub struct Window {
    hwnd: HWND,
    wnd_dc: HDC,
    presenter: Presenter,
    client_w: i32,
    client_h: i32,
    fb_w: i32,
    fb_h: i32,
    view: (i32, i32, i32, i32),
    mode: WindowMode,
    resizable: bool,
    always_on_top: bool,
    windowed_rect: RECT,
    has_saved_rect: bool,
    prev_keys: [bool; 256],
    pressed_keys: [bool; 256],
    prev_buttons: [bool; 3],
    pressed_buttons: [bool; 3],
    wheel: f32,
    esc_quits: bool,
    maximized: bool,
}

impl Window {
    pub fn new(title: &str, opts: WindowOptions) -> Window {
        let width = opts.width.max(1);
        let height = opts.height.max(1);
        unsafe {
            SetProcessDPIAware();
            timeBeginPeriod(1);
            QUIT.store(false, Ordering::Relaxed);
            WHEEL.store(0, Ordering::Relaxed);
            for k in KEYS.iter() {
                k.store(false, Ordering::Relaxed);
            }
            for b in BUTTONS.iter() {
                b.store(false, Ordering::Relaxed);
            }

            let hinst = GetModuleHandleW(std::ptr::null());
            let class_name = wide("TinytriWindow");
            let window_name = wide(title);
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: wnd_proc,
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinst,
                hIcon: std::ptr::null_mut(),
                hCursor: LoadCursorW(std::ptr::null_mut(), 32512usize as *const u16),
                hbrBackground: std::ptr::null_mut(),
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name.as_ptr(),
            };
            RegisterClassW(&wc);

            let style = windowed_style(opts.resizable, opts.maximized);
            let mut rc = RECT { left: 0, top: 0, right: width as i32, bottom: height as i32 };
            AdjustWindowRectEx(&mut rc, style, 0, 0);
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                window_name.as_ptr(),
                style,
                0x8000_0000u32 as i32,
                0x8000_0000u32 as i32,
                rc.right - rc.left,
                rc.bottom - rc.top,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null_mut(),
            );
            if hwnd.is_null() {
                timeEndPeriod(1);
                panic!("CreateWindowExW failed");
            }
            ShowWindow(hwnd, 5);
            UpdateWindow(hwnd);

            let wnd_dc = GetDC(hwnd);
            let presenter = match Presenter::create(hinst, hwnd, wnd_dc, width, height, opts.present) {
                Some(p) => p,
                None => {
                    DestroyWindow(hwnd);
                    ReleaseDC(hwnd, wnd_dc);
                    timeEndPeriod(1);
                    panic!("no usable presenter (Vulkan, OpenGL, and GDI all failed)");
                }
            };

            let mut rect: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rect);
            let client_w = (rect.right - rect.left).max(1);
            let client_h = (rect.bottom - rect.top).max(1);

            let mut win = Window {
                hwnd,
                wnd_dc,
                presenter,
                client_w,
                client_h,
                fb_w: width as i32,
                fb_h: height as i32,
                view: letterbox(width as f32, height as f32, client_w as f32, client_h as f32),
                mode: WindowMode::Windowed,
                resizable: opts.resizable,
                always_on_top: opts.always_on_top,
                windowed_rect: RECT { left: 0, top: 0, right: width as i32, bottom: height as i32 },
                has_saved_rect: false,
                prev_keys: [false; 256],
                pressed_keys: [false; 256],
                prev_buttons: [false; 3],
                pressed_buttons: [false; 3],
                wheel: 0.0,
                esc_quits: true,
                maximized: opts.maximized,
            };
            if opts.maximized {
                ShowWindow(hwnd, 3);
            }
            if opts.mode != WindowMode::Windowed {
                win.apply_mode(opts.mode);
            } else if opts.always_on_top {
                win.set_always_on_top(true);
            }
            win.refresh_client();
            win
        }
    }

    fn refresh_client(&mut self) {
        unsafe {
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(self.hwnd, &mut rc);
            self.client_w = (rc.right - rc.left).max(1);
            self.client_h = (rc.bottom - rc.top).max(1);
        }
    }

    fn save_windowed_rect(&mut self) {
        unsafe {
            let mut rc: RECT = std::mem::zeroed();
            GetWindowRect(self.hwnd, &mut rc);
            self.windowed_rect = rc;
            self.has_saved_rect = true;
        }
    }

    unsafe fn apply_mode(&mut self, new_mode: WindowMode) {
        let hwnd = self.hwnd;
        let top = if self.always_on_top { HWND_TOPMOST } else { HWND_NOTOPMOST };
        match new_mode {
            WindowMode::Windowed => {
                let style = windowed_style(self.resizable, false) as isize;
                SetWindowLongPtrW(hwnd, -16, style);
                let r = if self.has_saved_rect {
                    self.windowed_rect
                } else {
                    let mut c = RECT { left: 0, top: 0, right: self.fb_w, bottom: self.fb_h };
                    AdjustWindowRectEx(&mut c, style as u32, 0, 0);
                    RECT { left: 160, top: 120, right: 160 + c.right - c.left, bottom: 120 + c.bottom - c.top }
                };
                SetWindowPos(
                    hwnd,
                    top,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
            }
            WindowMode::Borderless => {
                if self.mode == WindowMode::Windowed {
                    self.save_windowed_rect();
                }
                SetWindowLongPtrW(hwnd, -16, 0x8000_0000u32 as isize);
                let r = if self.mode == WindowMode::Fullscreen && self.has_saved_rect {
                    self.windowed_rect
                } else {
                    let mut cur: RECT = std::mem::zeroed();
                    GetWindowRect(hwnd, &mut cur);
                    cur
                };
                SetWindowPos(
                    hwnd,
                    top,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
            }
            WindowMode::Fullscreen => {
                if self.mode == WindowMode::Windowed {
                    self.save_windowed_rect();
                }
                SetWindowLongPtrW(hwnd, -16, 0x8000_0000u32 as isize);
                let mon = MonitorFromWindow(hwnd, 2);
                let mut mi: MONITORINFO = std::mem::zeroed();
                mi.cbSize = std::mem::size_of::<MONITORINFO>() as DWORD;
                let (x, y, w, h) = if !mon.is_null() && GetMonitorInfoW(mon, &mut mi) != 0 {
                    let m = mi.rcMonitor;
                    (m.left, m.top, m.right - m.left, m.bottom - m.top)
                } else {
                    (0, 0, GetSystemMetrics(0), GetSystemMetrics(1))
                };
                let after = if self.always_on_top { HWND_TOPMOST } else { HWND_TOP };
                SetWindowPos(hwnd, after, x, y, w, h, SWP_FRAMECHANGED | SWP_SHOWWINDOW);
            }
        }
        self.mode = new_mode;
    }

    pub fn set_mode(&mut self, mode: WindowMode) {
        if mode == self.mode {
            return;
        }
        unsafe {
            self.apply_mode(mode);
        }
        self.refresh_client();
    }

    pub fn set_always_on_top(&mut self, on: bool) {
        self.always_on_top = on;
        unsafe {
            let after = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
            SetWindowPos(self.hwnd, after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }

    pub fn set_maximized(&mut self) {
        if self.mode == WindowMode::Windowed {
            self.maximized = !self.maximized;
            unsafe {
                ShowWindow(self.hwnd, if self.maximized { 3 } else { 9 });
            }
            self.refresh_client();
        }
    }

    pub fn set_vsync(&mut self, vsync: bool) {
        self.presenter.set_vsync(vsync);
    }

    pub fn set_esc_quits(&mut self, esc_quits: bool) {
        self.esc_quits = esc_quits;
    }

    pub fn mode(&self) -> WindowMode {
        self.mode
    }

    pub fn is_gpu_present(&self) -> bool {
        self.presenter.is_gl()
    }

    pub fn backend_name(&self) -> &'static str {
        self.presenter.backend_name()
    }

    pub fn has_gpu_3d(&self) -> bool {
        self.presenter.has_gpu_3d()
    }

    pub fn submit_gpu_mesh(
        &mut self,
        cam: &crate::mesh3d::Camera,
        mesh: &crate::mesh3d::Mesh,
        model: &crate::math::Mat4,
        light: crate::math::Vec3,
        ambient: f32,
        diffuse: f32,
        unlit: bool,
        toon: bool,
        realistic: bool,
        aspect: f32,
    ) -> bool {
        if !self.presenter.has_gpu_3d() {
            return false;
        }
        let vp = cam.proj(aspect).mul(&cam.view());
        let mut verts = Vec::with_capacity(mesh.tris.len() * 3);
        for tri in &mesh.tris {
            let wa = model.transform_point(mesh.verts[tri.a as usize]);
            let wb = model.transform_point(mesh.verts[tri.b as usize]);
            let wc = model.transform_point(mesh.verts[tri.c as usize]);
            let n_raw = (wb - wa).cross(wc - wa);
            if n_raw.dot(cam.eye - wa) <= 0.0 {
                continue;
            }
            let n = n_raw.normalize();
            let ndl = n.dot(light).max(0.0);
            let base = vulkan3d::color_to_vec4(tri.color);
            let col = if realistic {
                let center = (wa + wb + wc) * (1.0 / 3.0);
                let view_dir = (cam.eye - center).normalize();
                let half = (light + view_dir).normalize();
                let spec = n.dot(half).max(0.0).powf(24.0) * 0.65;
                let diff = 0.18 + 0.74 * ndl;
                [
                    (base[0] * diff + spec).min(1.0),
                    (base[1] * diff + spec).min(1.0),
                    (base[2] * diff + spec * 1.05).min(1.0),
                    1.0,
                ]
            } else {
                let s = if unlit {
                    1.0
                } else if toon {
                    if ndl > 0.72 { 1.0 } else if ndl > 0.35 { 0.68 } else { 0.34 }
                } else {
                    (ambient + diffuse * ndl).min(1.0)
                };
                [
                    (base[0] * s).min(1.0),
                    (base[1] * s).min(1.0),
                    (base[2] * s).min(1.0),
                    1.0,
                ]
            };
            for wp in [wa, wb, wc] {
                let c = vp.transform_point4(wp);
                // Convert OpenGL-style clip Y/+1/-1 Z to Vulkan clip Y-down [0, 1] Z
                verts.push(vulkan3d::GpuVertex {
                    pos: [c.x, -c.y, (c.z + c.w) * 0.5, c.w],
                    color: col,
                });
            }
        }
        self.presenter.queue_3d_triangles(&verts);
        true
    }

    pub fn pump(&mut self) -> bool {
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            while PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, 1) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        self.refresh_client();
        if QUIT.load(Ordering::Relaxed) {
            return false;
        }
        for i in 0..256 {
            let down = KEYS[i].load(Ordering::Relaxed);
            self.pressed_keys[i] = down && !self.prev_keys[i];
            self.prev_keys[i] = down;
        }
        for i in 0..3 {
            let down = BUTTONS[i].load(Ordering::Relaxed);
            self.pressed_buttons[i] = down && !self.prev_buttons[i];
            self.prev_buttons[i] = down;
        }
        self.wheel = WHEEL.swap(0, Ordering::Relaxed) as f32 / 120.0;
        if self.esc_quits && self.pressed_keys[VK_ESCAPE] {
            return false;
        }
        true
    }

    #[inline]
    pub fn key_down(&self, vk: u32) -> bool {
        KEYS[(vk & 0xFF) as usize].load(Ordering::Relaxed)
    }

    #[inline]
    pub fn key_pressed(&self, vk: u32) -> bool {
        self.pressed_keys[(vk & 0xFF) as usize]
    }

    #[inline]
    pub fn mouse_down(&self, btn: MouseButton) -> bool {
        BUTTONS[btn as usize].load(Ordering::Relaxed)
    }

    #[inline]
    pub fn mouse_pressed(&self, btn: MouseButton) -> bool {
        self.pressed_buttons[btn as usize]
    }

    pub fn mouse_logical(&self) -> (f32, f32) {
        let mx = MOUSE_X.load(Ordering::Relaxed) as f32;
        let my = MOUSE_Y.load(Ordering::Relaxed) as f32;
        let (dx, dy, dw, dh) = self.view;
        if dw <= 0 || dh <= 0 || self.fb_w <= 0 || self.fb_h <= 0 {
            return (mx, my);
        }
        (
            (mx - dx as f32) * self.fb_w as f32 / dw as f32,
            (my - dy as f32) * self.fb_h as f32 / dh as f32,
        )
    }

    pub fn mouse_client(&self) -> (f32, f32) {
        (MOUSE_X.load(Ordering::Relaxed) as f32, MOUSE_Y.load(Ordering::Relaxed) as f32)
    }

    pub fn wheel(&self) -> f32 {
        self.wheel
    }

    pub fn client_size(&self) -> (usize, usize) {
        (self.client_w as usize, self.client_h as usize)
    }

    pub fn present(&mut self, fb: &Framebuffer) {
        let (cw, ch) = (self.client_w.max(1), self.client_h.max(1));
        let view = letterbox(fb.w as f32, fb.h as f32, cw as f32, ch as f32);
        self.view = view;
        self.fb_w = fb.w as i32;
        self.fb_h = fb.h as i32;
        self.presenter.present(self.wnd_dc, fb, cw, ch, view);
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            let presenter = std::mem::replace(&mut self.presenter, Presenter::None);
            drop(presenter);
            ReleaseDC(self.hwnd, self.wnd_dc);
            DestroyWindow(self.hwnd);
            timeEndPeriod(1);
        }
    }
}
