//! Zero-dependency terminal renderer for Windows `cmd.exe`, PowerShell, and ANSI terminals.
//!
//! Renders any [`Framebuffer`] using 24-bit truecolor Unicode half-blocks (`▀`), packing
//! two vertical pixels per terminal character cell for crisp aspect ratio and fast single-write output.

use crate::fb::Framebuffer;
use std::io::{self, Write};

#[cfg(windows)]
extern "system" {
    fn GetStdHandle(nStdHandle: u32) -> isize;
    fn GetConsoleMode(hConsoleHandle: isize, lpMode: *mut u32) -> i32;
    fn SetConsoleMode(hConsoleHandle: isize, dwMode: u32) -> i32;
}

#[cfg(windows)]
const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
#[cfg(windows)]
const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;
#[cfg(windows)]
const ENABLE_PROCESSED_OUTPUT: u32 = 0x0001;

/// Enables ANSI 24-bit truecolor virtual terminal sequences on Windows `cmd.exe` and PowerShell.
pub fn enable_ansi() -> bool {
    #[cfg(windows)]
    unsafe {
        let h = GetStdHandle(STD_OUTPUT_HANDLE);
        if h == 0 || h == -1 {
            return false;
        }
        let mut mode: u32 = 0;
        if GetConsoleMode(h, &mut mode) == 0 {
            return false;
        }
        SetConsoleMode(h, mode | ENABLE_PROCESSED_OUTPUT | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0
    }
    #[cfg(not(windows))]
    {
        true
    }
}

/// Renders a [`Framebuffer`] into the terminal using 24-bit truecolor half-block characters.
pub struct TermPresenter {
    cols: usize,
    rows: usize,
    buf: String,
    started: bool,
}

impl TermPresenter {
    /// Creates a new terminal presenter targeting `cols` characters wide by `rows` lines tall
    /// (effective pixel resolution: `cols × (rows * 2)`).
    pub fn new(cols: usize, rows: usize) -> Self {
        let cols = cols.max(8);
        let rows = rows.max(4);
        enable_ansi();
        TermPresenter {
            cols,
            rows,
            buf: String::with_capacity(cols * rows * 28 + 64),
            started: false,
        }
    }

    pub fn cols(&self) -> usize { self.cols }
    pub fn rows(&self) -> usize { self.rows }

    /// Enters the alternate screen and hides the cursor for flicker-free animation.
    pub fn enter(&mut self) {
        if !self.started {
            self.started = true;
            let mut out = io::stdout().lock();
            let _ = out.write_all(b"\x1b[?1049h\x1b[?25l\x1b[2J\x1b[H");
            let _ = out.flush();
        }
    }

    /// Presents `fb` scaled smoothly via nearest-neighbor to `(cols, rows * 2)`.
    pub fn present(&mut self, fb: &Framebuffer, status: &str) {
        self.enter();
        self.buf.clear();
        self.buf.push_str("\x1b[H");

        let mut last_fg: u32 = u32::MAX;
        let mut last_bg: u32 = u32::MAX;
        let eff_h = self.rows * 2;

        for r in 0..self.rows {
            let sy_top = ((r * 2) * fb.h / eff_h).min(fb.h - 1);
            let sy_bot = ((r * 2 + 1) * fb.h / eff_h).min(fb.h - 1);
            let row_top = sy_top * fb.w;
            let row_bot = sy_bot * fb.w;

            for c in 0..self.cols {
                let sx = (c * fb.w / self.cols).min(fb.w - 1);
                let top = fb.px[row_top + sx] & 0x00FF_FFFF;
                let bot = fb.px[row_bot + sx] & 0x00FF_FFFF;

                if top != last_fg {
                    let (cr, cg, cb) = ((top >> 16) & 0xFF, (top >> 8) & 0xFF, top & 0xFF);
                    push_sgr(&mut self.buf, 38, cr, cg, cb);
                    last_fg = top;
                }
                if bot != last_bg {
                    let (cr, cg, cb) = ((bot >> 16) & 0xFF, (bot >> 8) & 0xFF, bot & 0xFF);
                    push_sgr(&mut self.buf, 48, cr, cg, cb);
                    last_bg = bot;
                }
                self.buf.push('▀');
            }
            self.buf.push_str("\x1b[0m\r\n");
            last_fg = u32::MAX;
            last_bg = u32::MAX;
        }
        if !status.is_empty() {
            self.buf.push_str("\x1b[0m");
            self.buf.push_str(status);
            self.buf.push_str("\x1b[K");
        }

        let mut out = io::stdout().lock();
        let _ = out.write_all(self.buf.as_bytes());
        let _ = out.flush();
    }

    /// Formats `fb` into an ANSI truecolor string without writing to stdout (useful for tests).
    pub fn render_to_string(&mut self, fb: &Framebuffer) -> String {
        self.buf.clear();
        let eff_h = self.rows * 2;
        for r in 0..self.rows {
            let sy_top = ((r * 2) * fb.h / eff_h).min(fb.h - 1);
            let sy_bot = ((r * 2 + 1) * fb.h / eff_h).min(fb.h - 1);
            for c in 0..self.cols {
                let sx = (c * fb.w / self.cols).min(fb.w - 1);
                let top = fb.px[sy_top * fb.w + sx] & 0x00FF_FFFF;
                let bot = fb.px[sy_bot * fb.w + sx] & 0x00FF_FFFF;
                push_sgr(&mut self.buf, 38, (top >> 16) & 0xFF, (top >> 8) & 0xFF, top & 0xFF);
                push_sgr(&mut self.buf, 48, (bot >> 16) & 0xFF, (bot >> 8) & 0xFF, bot & 0xFF);
                self.buf.push('▀');
            }
            self.buf.push_str("\x1b[0m\n");
        }
        self.buf.clone()
    }
}

impl Drop for TermPresenter {
    fn drop(&mut self) {
        if self.started {
            let mut out = io::stdout().lock();
            let _ = out.write_all(b"\x1b[0m\x1b[?25h\x1b[?1049l");
            let _ = out.flush();
        }
    }
}

#[inline]
fn push_sgr(out: &mut String, kind: u32, r: u32, g: u32, b: u32) {
    out.push_str("\x1b[");
    push_u8(out, kind);
    out.push_str(";2;");
    push_u8(out, r);
    out.push(';');
    push_u8(out, g);
    out.push(';');
    push_u8(out, b);
    out.push('m');
}

#[inline]
fn push_u8(out: &mut String, n: u32) {
    if n >= 100 {
        out.push((b'0' + (n / 100) as u8) as char);
        out.push((b'0' + ((n / 10) % 10) as u8) as char);
        out.push((b'0' + (n % 10) as u8) as char);
    } else if n >= 10 {
        out.push((b'0' + (n / 10) as u8) as char);
        out.push((b'0' + (n % 10) as u8) as char);
    } else {
        out.push((b'0' + n as u8) as char);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fb::rgb;

    #[test]
    fn terminal_half_block_renders_truecolor_ansi() {
        let mut fb = Framebuffer::new(4, 4);
        fb.fill_rect(0, 0, 4, 2, rgb(255, 0, 0));
        fb.fill_rect(0, 2, 4, 2, rgb(0, 0, 255));
        let mut term = TermPresenter::new(4, 2);
        let s = term.render_to_string(&fb);
        assert!(s.contains("\x1b[38;2;255;0;0m"));
        assert!(s.contains("\x1b[48;2;0;0;255m"));
        assert!(s.contains('▀'));
    }
}
