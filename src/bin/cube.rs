
use std::fmt::Write as _;
use std::time::Instant;

use tinytri::*;

const W: usize = 1280;
const H: usize = 720;

fn main() {
    let mut win = Window::new("tinytri - spinning cube", WindowOptions::new(W, H));
    let mut fb = Framebuffer::new(W, H);
    let mut r3d = Renderer3D::new(W, H);
    let cube = Mesh::cube(1.0);
    let cam = Camera::look_at(Vec3::new(0.0, 1.25, 4.8), Vec3::ZERO);

    let top = rgb(12, 14, 26);
    let bottom = rgb(46, 38, 78);
    let sky: Vec<u32> = (0..H)
        .map(|y| lerp_color(top, bottom, y as f32 / (H - 1) as f32))
        .collect();

    let frame_cap: usize = std::env::var("TINYTRI_FRAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(usize::MAX);
    let mut frame_no = 0usize;

    let mut angle = 0.6f32;
    let mut last = Instant::now();
    let mut fps = 60.0f32;
    let mut fps_text = String::with_capacity(24);

    while win.pump() {
        let frame_start = Instant::now();
        let dt = (frame_start - last).as_secs_f32().min(0.1);
        last = frame_start;
        if dt > 0.0 {
            fps += (1.0 / dt - fps) * 0.08;
        }
        angle += dt * 0.85;

        for (y, c) in sky.iter().enumerate() {
            fb.fill_rect(0, y as i32, W as i32, 1, *c);
        }

        r3d.begin();
        let model = Mat4::rotation_y(angle).mul(&Mat4::rotation_x(angle * 0.55));
        r3d.draw_mesh(&mut fb, &cam, &cube, &model);

        fb.fill_rect_blend(12, 12, 252, 44, rgba(8, 10, 20, 170));
        fb.draw_text(24, 20, 2, "TINYTRI 3D", rgb(255, 255, 255));
        fb.draw_text(24, 38, 1, "SPINNING CUBE  ESC TO QUIT", rgb(170, 180, 210));

        fps_text.clear();
        let _ = write!(fps_text, "FPS {}", fps.round() as i32);
        let tw = Framebuffer::text_width(&fps_text, 2);
        fb.draw_text(W as i32 - tw - 16, 20, 2, &fps_text, rgb(150, 230, 170));

        fb.draw_text(
            16,
            H as i32 - 22,
            1,
            "SOFTWARE RASTER  Z-BUFFER  FLAT SHADING",
            rgb(140, 150, 180),
        );

        win.present(&fb);
        frame_no += 1;
        if frame_no >= frame_cap {
            break;
        }
        wait_frame(frame_start, 60.0);
    }
}
