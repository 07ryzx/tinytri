
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowMode {
    Windowed,
    Borderless,
    Fullscreen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentMode {
    Auto,
    Vulkan,
    OpenGl,
    Gdi,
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
    pub const B: u32 = 0x42;
    pub const C: u32 = 0x43;
    pub const D: u32 = 0x44;
    pub const E: u32 = 0x45;
    pub const F: u32 = 0x46;
    pub const G: u32 = 0x47;
    pub const H: u32 = 0x48;
    pub const I: u32 = 0x49;
    pub const M: u32 = 0x4D;
    pub const O: u32 = 0x4F;
    pub const Q: u32 = 0x51;
    pub const R: u32 = 0x52;
    pub const S: u32 = 0x53;
    pub const T: u32 = 0x54;
    pub const V: u32 = 0x56;
    pub const W: u32 = 0x57;
    pub const X: u32 = 0x58;
    pub const Y: u32 = 0x59;
    pub const Z: u32 = 0x5A;
    pub const DIGIT5: u32 = 0x35;
    pub const LBRACKET: u32 = 0xDB;
    pub const RBRACKET: u32 = 0xDD;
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
