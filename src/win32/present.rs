
use std::ffi::c_void;

use super::ffi::*;
use super::vulkan::VulkanPresenter;
use crate::fb::Framebuffer;
use crate::window::PresentMode;

pub fn letterbox(fw: f32, fh: f32, cw: f32, ch: f32) -> (i32, i32, i32, i32) {
    if cw <= 0.0 || ch <= 0.0 || fw <= 0.0 || fh <= 0.0 {
        return (0, 0, 0, 0);
    }
    let scale = (cw / fw).min(ch / fh);
    let dw = (fw * scale).round().max(1.0);
    let dh = (fh * scale).round().max(1.0);
    let dx = ((cw - dw) * 0.5).round();
    let dy = ((ch - dh) * 0.5).round();
    (dx as i32, dy as i32, dw as i32, dh as i32)
}

pub enum Presenter {
    Vulkan(VulkanPresenter),
    Gdi {
        mem_dc: HDC,
        bitmap: HBITMAP,
        old_bitmap: HGDIOBJ,
        bits: *mut u32,
    },
    Gl {
        ctx: HGLRC,
        tex: u32,
        sized: bool,
    },
    None,
}

impl Presenter {
    fn new_gdi(wnd_dc: HDC, width: usize, height: usize) -> Option<Presenter> {
        unsafe {
            let mem_dc = CreateCompatibleDC(wnd_dc);
            if mem_dc.is_null() {
                return None;
            }
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as DWORD,
                    biWidth: width as i32,
                    biHeight: -(height as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: 0,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [0; 3],
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bitmap = CreateDIBSection(mem_dc, &bmi, 0, &mut bits, std::ptr::null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(mem_dc);
                return None;
            }
            let old_bitmap = SelectObject(mem_dc, bitmap);
            Some(Presenter::Gdi { mem_dc, bitmap, old_bitmap, bits: bits as *mut u32 })
        }
    }

    fn new_gl(wnd_dc: HDC) -> Option<Presenter> {
        unsafe {
            let mut pfd: PIXELFORMATDESCRIPTOR = std::mem::zeroed();
            pfd.nSize = std::mem::size_of::<PIXELFORMATDESCRIPTOR>() as u16;
            pfd.nVersion = 1;
            pfd.dwFlags = 0x0000_0004 | 0x0000_0020 | 0x0000_0001;
            pfd.iPixelType = 0;
            pfd.cColorBits = 32;
            pfd.cAlphaBits = 8;
            pfd.iLayerType = 0;
            let pf = ChoosePixelFormat(wnd_dc, &pfd);
            if pf == 0 {
                return None;
            }
            if SetPixelFormat(wnd_dc, pf, &pfd) == 0 {
                return None;
            }
            let ctx = wglCreateContext(wnd_dc);
            if ctx.is_null() {
                return None;
            }
            if wglMakeCurrent(wnd_dc, ctx) == 0 {
                wglDeleteContext(ctx);
                return None;
            }
            let mut tex: u32 = 0;
            glGenTextures(1, &mut tex);
            if tex == 0 {
                wglMakeCurrent(std::ptr::null_mut(), std::ptr::null_mut());
                wglDeleteContext(ctx);
                return None;
            }
            glBindTexture(GL_TEXTURE_2D, tex);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
            glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
            glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_REPLACE);
            glDisable(GL_DEPTH_TEST);
            glDisable(GL_BLEND);
            let name = b"wglSwapIntervalEXT\0";
            let f = wglGetProcAddress(name.as_ptr() as *const i8);
            let bogus = |p: *const c_void| p.is_null() || p as usize == 1 || p as usize == 2 || p as usize == 3 || p as usize == usize::MAX;
            if !bogus(f) {
                let swap_interval: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
                swap_interval(0);
            }
            Some(Presenter::Gl { ctx, tex, sized: false })
        }
    }

    pub fn create(
        hinst: HINSTANCE,
        hwnd: HWND,
        wnd_dc: HDC,
        width: usize,
        height: usize,
        mode: PresentMode,
    ) -> Option<Presenter> {
        match mode {
            PresentMode::Gdi => Presenter::new_gdi(wnd_dc, width, height),
            PresentMode::OpenGl => {
                Presenter::new_gl(wnd_dc).or_else(|| Presenter::new_gdi(wnd_dc, width, height))
            }
            PresentMode::Vulkan => Some(
                VulkanPresenter::new(hinst, hwnd, width, height)
                    .map(Presenter::Vulkan)
                    .expect("tinytri: Vulkan GPU rasterizer is required (no CPU fallback)"),
            ),
            PresentMode::Auto => Some(
                VulkanPresenter::new(hinst, hwnd, width, height)
                    .map(Presenter::Vulkan)
                    .or_else(|| Presenter::new_gl(wnd_dc))
                    .expect("tinytri: GPU presenter (Vulkan or OpenGL) is required"),
            ),
        }
    }

    pub fn is_gl(&self) -> bool {
        matches!(self, Presenter::Gl { .. } | Presenter::Vulkan(_))
    }

    pub fn has_gpu_3d(&self) -> bool {
        match self {
            Presenter::Vulkan(vk) => vk.has_gpu_3d(),
            _ => false,
        }
    }

    pub fn queue_3d_triangles(&mut self, verts: &[super::vulkan3d::GpuVertex]) {
        if let Presenter::Vulkan(vk) = self {
            vk.queue_3d_triangles(verts);
        }
    }

    pub fn backend_name(&self) -> &'static str {
        match self {
            Presenter::Vulkan(_) => "vulkan",
            Presenter::Gl { .. } => "opengl",
            Presenter::Gdi { .. } => "gdi",
            Presenter::None => "none",
        }
    }

    pub fn set_vsync(&mut self, vsync: bool) {
        unsafe {
            match self {
                Presenter::Vulkan(vk) => vk.set_vsync(vsync),
                Presenter::Gl { .. } => {
                    let name = b"wglSwapIntervalEXT\0";
                    let f = wglGetProcAddress(name.as_ptr() as *const i8);
                    let bogus = |p: *const c_void| {
                        p.is_null() || p as usize == 1 || p as usize == 2 || p as usize == 3 || p as usize == usize::MAX
                    };
                    if !bogus(f) {
                        let swap_interval: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(f);
                        swap_interval(if vsync { 1 } else { 0 });
                    }
                }
                _ => {}
            }
        }
    }

    pub fn present(&mut self, wnd_dc: HDC, fb: &Framebuffer, cw: i32, ch: i32, view: (i32, i32, i32, i32)) {
        if cw <= 1 || ch <= 1 {
            return;
        }
        let (dx, dy, dw, dh) = view;
        unsafe {
            match self {
                Presenter::Vulkan(vk) => {
                    vk.present(fb, cw, ch, view);
                }
                Presenter::Gdi { mem_dc, bits, .. } => {
                    let n = fb.px.len();
                    std::ptr::copy_nonoverlapping(fb.px.as_ptr(), *bits, n);
                    if dx == 0 && dy == 0 && dw == fb.w as i32 && dh == fb.h as i32 {
                        BitBlt(wnd_dc, 0, 0, dw, dh, *mem_dc, 0, 0, SRCCOPY);
                    } else {
                        // Clear letterbox bands so maximize/fullscreen never shows stale pixels
                        const BLACKNESS: DWORD = 0x0000_0042;
                        if dy > 0 {
                            BitBlt(wnd_dc, 0, 0, cw, dy, *mem_dc, 0, 0, BLACKNESS);
                        }
                        if dy + dh < ch {
                            BitBlt(wnd_dc, 0, dy + dh, cw, ch - (dy + dh), *mem_dc, 0, 0, BLACKNESS);
                        }
                        if dx > 0 {
                            BitBlt(wnd_dc, 0, dy, dx, dh, *mem_dc, 0, 0, BLACKNESS);
                        }
                        if dx + dw < cw {
                            BitBlt(wnd_dc, dx + dw, dy, cw - (dx + dw), dh, *mem_dc, 0, 0, BLACKNESS);
                        }
                        SetStretchBltMode(wnd_dc, 3);
                        StretchBlt(wnd_dc, dx, dy, dw, dh, *mem_dc, 0, 0, fb.w as i32, fb.h as i32, SRCCOPY);
                    }
                }
                Presenter::Gl { tex, sized, .. } => {
                    glViewport(0, 0, cw, ch);
                    glClearColor(0.0, 0.0, 0.0, 1.0);
                    glClear(GL_COLOR_BUFFER_BIT);
                    if dw > 0 && dh > 0 {
                        glMatrixMode(GL_PROJECTION);
                        glLoadIdentity();
                        glOrtho(0.0, cw as f64, ch as f64, 0.0, -1.0, 1.0);
                        glMatrixMode(GL_MODELVIEW);
                        glLoadIdentity();
                        glEnable(GL_TEXTURE_2D);
                        glBindTexture(GL_TEXTURE_2D, *tex);
                        glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
                        glBindTexture(GL_TEXTURE_2D, *tex);
                        if *sized {
                            glTexSubImage2D(
                                GL_TEXTURE_2D,
                                0,
                                0,
                                0,
                                fb.w as i32,
                                fb.h as i32,
                                GL_BGRA,
                                GL_UNSIGNED_BYTE,
                                fb.px.as_ptr() as *const c_void,
                            );
                        } else {
                            glTexImage2D(
                                GL_TEXTURE_2D,
                                0,
                                GL_RGBA,
                                fb.w as i32,
                                fb.h as i32,
                                0,
                                GL_BGRA,
                                GL_UNSIGNED_BYTE,
                                fb.px.as_ptr() as *const c_void,
                            );
                            *sized = true;
                        }
                        glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_REPLACE);
                        glDisable(GL_DEPTH_TEST);
                        glDisable(GL_BLEND);
                        glColor4f(1.0, 1.0, 1.0, 1.0);
                        let x0 = dx as f32;
                        let y0 = dy as f32;
                        let x1 = (dx + dw) as f32;
                        let y1 = (dy + dh) as f32;
                        glBegin(GL_QUADS);
                        glTexCoord2f(0.0, 0.0);
                        glVertex2f(x0, y0);
                        glTexCoord2f(1.0, 0.0);
                        glVertex2f(x1, y0);
                        glTexCoord2f(1.0, 1.0);
                        glVertex2f(x1, y1);
                        glTexCoord2f(0.0, 1.0);
                        glVertex2f(x0, y1);
                        glEnd();
                    }
                    SwapBuffers(wnd_dc);
                }
                Presenter::None => {}
            }
        }
    }
}

impl Drop for Presenter {
    fn drop(&mut self) {
        unsafe {
            match self {
                Presenter::Vulkan(_) => {}
                Presenter::Gdi { mem_dc, bitmap, old_bitmap, .. } => {
                    SelectObject(*mem_dc, *old_bitmap);
                    DeleteObject(*bitmap);
                    DeleteDC(*mem_dc);
                }
                Presenter::Gl { ctx, tex, .. } => {
                    let t = *tex;
                    glDeleteTextures(1, &t);
                    wglMakeCurrent(std::ptr::null_mut(), std::ptr::null_mut());
                    wglDeleteContext(*ctx);
                }
                Presenter::None => {}
            }
        }
    }
}
