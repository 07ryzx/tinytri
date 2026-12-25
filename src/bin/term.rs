use tinytri::term::TermPresenter;
use tinytri::{lerp_color, rgb, Camera, Framebuffer, Mat4, Mesh, Renderer3D, Vec3};

fn main() {
    let cols = 80;
    let rows = 24;
    let w = cols;
    let h = rows * 2;
    let mut fb = Framebuffer::new(w, h);
    let mut r3d = Renderer3D::new(w, h);
    let mut cube = Mesh::cube(1.0);
    let palette = [
        rgb(232, 82, 74),
        rgb(124, 96, 210),
        rgb(240, 234, 220),
        rgb(80, 178, 122),
        rgb(244, 176, 66),
        rgb(72, 132, 224),
    ];
    for face in 0..6 {
        cube.tris[face * 2].color = palette[face];
        cube.tris[face * 2 + 1].color = palette[face];
    }
    let cam = Camera::look_at(Vec3::new(0.0, 1.2, 4.4), Vec3::ZERO);
    let mut term = TermPresenter::new(cols, rows);
    let sky_top = rgb(14, 16, 24);
    let sky_bot = rgb(44, 40, 68);

    let max_frames: usize = std::env::var("TINYTRI_FRAMES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(usize::MAX);

    let mut angle = 0.5f32;
    let mut last = std::time::Instant::now();
    let mut fps = 30.0f32;

    for frame in 0..max_frames {
        let now = std::time::Instant::now();
        let dt = (now - last).as_secs_f32().clamp(0.001, 0.05);
        last = now;
        fps += (1.0 / dt - fps) * 0.1;
        angle += dt * 1.15;

        for y in 0..h {
            let c = lerp_color(sky_top, sky_bot, y as f32 / (h - 1) as f32);
            let row = y * w;
            fb.px[row..row + w].fill(c);
        }

        r3d.begin();
        r3d.light = Vec3::new(0.5, 0.8, 0.6).normalize();
        let model = Mat4::rotation_y(angle).mul(&Mat4::rotation_x(angle * 0.6));
        r3d.draw_mesh(&mut fb, &cam, &cube, &model);

        let status = format!("tinytri terminal (cmd / powershell) · {:.0} fps · frame {} · ctrl+c to quit", fps, frame + 1);
        term.present(&fb, &status);
        tinytri::wait_frame(now, 30.0);
    }
}
