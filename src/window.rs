
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowMode {
    Windowed,
    Borderless,
    Fullscreen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentMode {
    Auto,
    Gdi,
    OpenGl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left = 0,
    Right = 1,
    Middle = 2,
}

#[derive(Clone, Copy, Debug)]
pub struct WindowOptions {
    pub width: usize,
    pub height: usize,
    pub mode: WindowMode,
    pub resizable: bool,
    pub maximized: bool,
    pub always_on_top: bool,
    pub present: PresentMode,
}

impl Default for WindowOptions {
    fn default() -> Self {
        WindowOptions {
            width: 800,
            height: 600,
            mode: WindowMode::Windowed,
            resizable: false,
            maximized: false,
            always_on_top: false,
            present: PresentMode::Auto,
        }
    }
}

impl WindowOptions {
    pub fn new(width: usize, height: usize) -> Self {
        WindowOptions { width, height, ..Default::default() }
    }
}

pub mod vk {
    pub const TAB: u32 = 0x09;
    pub const ENTER: u32 = 0x0D;
    pub const SHIFT: u32 = 0x10;
    pub const ESCAPE: u32 = 0x1B;
    pub const SPACE: u32 = 0x20;
    pub const LEFT: u32 = 0x25;
    pub const UP: u32 = 0x26;
    pub const RIGHT: u32 = 0x27;
    pub const DOWN: u32 = 0x28;
    pub const DIGIT0: u32 = 0x30;
    pub const DIGIT1: u32 = 0x31;
    pub const DIGIT2: u32 = 0x32;
    pub const DIGIT3: u32 = 0x33;
    pub const DIGIT4: u32 = 0x34;
    pub const A: u32 = 0x41;
    pub const C: u32 = 0x43;
    pub const D: u32 = 0x44;
    pub const M: u32 = 0x4D;
    pub const R: u32 = 0x52;
    pub const T: u32 = 0x54;
    pub const W: u32 = 0x57;
    pub const F7: u32 = 0x76;
    pub const F8: u32 = 0x77;
    pub const F9: u32 = 0x78;
    pub const F10: u32 = 0x79;
    pub const F11: u32 = 0x7A;
}
pub fn wait_frame(start: std::time::Instant, target_fps: f32) {
    let target = std::time::Duration::from_secs_f32(1.0 / target_fps.max(1.0));
    let elapsed = start.elapsed();
    if elapsed >= target {
        return;
    }
    let rem = target - elapsed;
    if rem > std::time::Duration::from_millis(2) {
        std::thread::sleep(rem - std::time::Duration::from_millis(1));
    }
    while start.elapsed() < target {
        std::hint::spin_loop();
    }
}
