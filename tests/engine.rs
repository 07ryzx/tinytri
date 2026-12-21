use tinytri::*;

#[test]
fn fill_rect_clips_to_bounds() {
    let mut fb = Framebuffer::new(32, 32);
    fb.clear(rgb(0, 0, 0));
    fb.fill_rect(-5, -5, 10, 10, rgb(255, 0, 0));
    assert_eq!(fb.get_px(0, 0), rgb(255, 0, 0));
    assert_eq!(fb.get_px(4, 4), rgb(255, 0, 0));
    assert_eq!(fb.get_px(5, 5), rgb(0, 0, 0));
    assert_eq!(fb.get_px(-1, -1), 0);
}

#[test]
fn sprite_blit_alpha_and_transparency() {
    let mut fb = Framebuffer::new(8, 8);
    fb.clear(rgb(0, 0, 0));
    let mut spr = Sprite::new(4, 4);
    spr.set(1, 1, rgb(255, 255, 255));
    spr.set(2, 1, rgba(255, 255, 255, 128));
    fb.blit(&spr, 0, 0);
    assert_eq!(fb.get_px(1, 1), rgb(255, 255, 255));
    let r = (fb.get_px(2, 1) >> 16) & 0xFF;
    assert!((118..=136).contains(&r), "half blend got {r}");
    assert_eq!(fb.get_px(0, 0), rgb(0, 0, 0));
    fb.blit(&spr, -2, -2);
    assert_eq!(fb.get_px(0, 0), rgb(0, 0, 0));
}

#[test]
fn circle_line_and_text() {
    let mut fb = Framebuffer::new(200, 100);
    fb.clear(0);
    fb.fill_circle(50.0, 50.0, 10.0, rgb(0, 200, 0));
    assert_eq!(fb.get_px(50, 50), rgb(0, 200, 0));
    assert_eq!(fb.get_px(50, 38), 0);
    fb.line(0, 0, 20, 20, rgb(1, 2, 3));
    assert_eq!(fb.get_px(10, 10), rgb(1, 2, 3));

    let mut ft = Framebuffer::new(200, 40);
    ft.clear(0);
    ft.draw_text(0, 0, 2, "A1", rgb(255, 255, 255));
    assert!(ft.px.iter().any(|&p| p == rgb(255, 255, 255)));
    assert_eq!(Framebuffer::text_width("AB", 2), 24);
}

#[test]
fn cube_renders_lit_and_occludes() {
    let mut fb = Framebuffer::new(320, 240);
    fb.clear(0);
    let mut r = Renderer3D::new(320, 240);
    let cam = Camera::look_at(Vec3::new(0.0, 0.0, 4.0), Vec3::ZERO);
    let cube = Mesh::cube(1.0);
    r.begin();
    r.draw_mesh(&mut fb, &cam, &cube, &Mat4::IDENTITY);

    let lit = fb.px.iter().filter(|&&p| p != 0).count();
    assert!(lit > 3000, "expected cube pixels, got {lit}");
    let center = fb.get_px(160, 120);
    assert_ne!(center, 0);
    let r_ch = (center >> 16) & 0xFF;
    let b_ch = center & 0xFF;
    assert!(r_ch > b_ch, "center {center:#010x} not amber face");
    assert!(fb.px.iter().all(|&p| p == 0 || (p >> 24) == 0xFF));

    fb.clear(0);
    r.begin();
    let rot = Mat4::rotation_y(0.6).mul(&Mat4::rotation_x(0.4));
    r.draw_mesh(&mut fb, &cam, &cube, &rot);
    let lit2 = fb.px.iter().filter(|&&p| p != 0).count();
    assert!(lit2 > 3000, "rotated cube pixels {lit2}");
    assert_ne!(fb.get_px(160, 120), center);
}

#[test]
fn near_plane_clip_keeps_visible_geometry() {
    let mut fb = Framebuffer::new(160, 120);
    fb.clear(0);
    let mut r = Renderer3D::new(160, 120);
    let cam = Camera {
        eye: Vec3::ZERO,
        target: Vec3::new(0.0, 0.0, -1.0),
        up: Vec3::Y,
        fov_y: 60f32.to_radians(),
        near: 0.1,
        far: 100.0,
    };
    let mesh = Mesh::new(
        vec![
            Vec3::new(-2.0, -2.0, 0.5),
            Vec3::new(2.0, -2.0, 0.5),
            Vec3::new(0.0, 2.0, -1.0),
        ],
        vec![Triangle { a: 0, b: 1, c: 2, color: rgb(255, 255, 255) }],
    );
    r.begin();
    r.draw_mesh(&mut fb, &cam, &mesh, &Mat4::IDENTITY);
    let lit = fb.px.iter().filter(|&&p| p != 0).count();
    assert!(lit > 0, "clipped triangle produced no pixels");

    let behind = Mesh::new(
        vec![
            Vec3::new(-1.0, -1.0, 1.0),
            Vec3::new(1.0, -1.0, 1.0),
            Vec3::new(0.0, 1.0, 2.0),
        ],
        vec![Triangle { a: 0, b: 1, c: 2, color: rgb(255, 255, 255) }],
    );
    fb.clear(0);
    r.begin();
    r.draw_mesh(&mut fb, &cam, &behind, &Mat4::IDENTITY);
    assert!(fb.px.iter().all(|&p| p == 0));
}

#[test]
fn texture_and_unlit_material() {
    let mut fb = Framebuffer::new(200, 200);
    fb.clear(0);
    let mut r = Renderer3D::new(200, 200);
    let cam = Camera::look_at(Vec3::new(0.0, 0.0, 4.0), Vec3::ZERO);
    let quad = Mesh::quad(2.0, 2.0);
    let red = rgb(255, 0, 0);
    let blue = rgb(0, 0, 255);
    let tex = std::sync::Arc::new(Texture::checker(8, 8, 4, red, blue));
    let mat = Material { unlit: true, texture: Some(tex), ..Material::default() };
    r.begin();
    r.draw_mesh_with(&mut fb, &cam, &quad, &Mat4::IDENTITY, &mat);
    let reds = fb.px.iter().filter(|&&p| p == red).count();
    let blues = fb.px.iter().filter(|&&p| p == blue).count();
    assert!(reds > 1000 && blues > 1000, "checker reds={reds} blues={blues}");
    let t = Texture::from_fn(2, 2, |x, y| rgb((x * 100) as u8, (y * 100) as u8, 0));
    assert_eq!(t.sample(-0.1, -0.1), rgb(100, 100, 0));
    assert_eq!(t.sample(1.2, 0.1), rgb(0, 0, 0));
}

#[test]
fn custom_shader_runs_per_fragment() {
    let mut fb = Framebuffer::new(160, 120);
    fb.clear(0);
    let mut r = Renderer3D::new(160, 120);
    let cam = Camera::look_at(Vec3::new(0.0, 0.0, 4.0), Vec3::ZERO);
    let cube = Mesh::cube(1.0);
    let want = rgb(12, 34, 56);
    let shader: Shader = std::sync::Arc::new(move |_f: Frag| want);
    let mat = Material { shader: Some(shader), ..Material::default() };
    r.begin();
    r.draw_mesh_with(&mut fb, &cam, &cube, &Mat4::IDENTITY, &mat);
    let count = fb.px.iter().filter(|&&p| p == want).count();
    assert!(count > 1000, "shader pixels {count}");
}

#[test]
fn custom_font_roundtrip_and_draw() {
    let font = Font::builtin();
    let text = font.to_text();
    let parsed = Font::from_str(&text).expect("font parse");
    assert_eq!(font, parsed);
    assert_eq!(parsed.glyph('A').map(|g| g.len()), Some(7));
    let mut fb = Framebuffer::new(80, 20);
    fb.clear(0);
    fb.draw_text_font(&parsed, 2, 2, 1, "A", rgb(255, 255, 255));
    assert!(fb.px.iter().any(|&p| p == rgb(255, 255, 255)));
}

#[test]
fn sprite_from_rgba_and_ppm() {
    let s = Sprite::from_rgba(2, 1, &[255, 0, 0, 255, 0, 255, 0, 128]);
    assert_eq!(s.px[0], rgb(255, 0, 0));
    assert_eq!(s.px[1], rgba(0, 255, 0, 128));
    let ppm = b"P3\n# tiny\n2 1\n255\n255 0 0  0 0 255\n";
    let p = Sprite::from_ppm(ppm).expect("ppm");
    assert_eq!(p.px[0], rgb(255, 0, 0));
    assert_eq!(p.px[1], rgb(0, 0, 255));
    assert_eq!(p.flip_x().px[0], rgb(0, 0, 255));
}

#[test]
fn lowercase_glyphs_distinct_from_uppercase() {
    let font = Font::builtin();
    for offset in 0..26u8 {
        let upper = (b'A' + offset) as char;
        let lower = (b'a' + offset) as char;
        assert_ne!(
            tinytri::font::glyph_rows(upper),
            tinytri::font::glyph_rows(lower),
            "{upper} and {lower} should have distinct glyphs"
        );
        assert_ne!(font.glyph(upper), font.glyph(lower));
    }
    let mut up = Framebuffer::new(80, 16);
    let mut lo = Framebuffer::new(80, 16);
    up.clear(0);
    lo.clear(0);
    up.draw_text(2, 2, 1, "FREETRI", rgb(255, 255, 255));
    lo.draw_text(2, 2, 1, "freetri", rgb(255, 255, 255));
    assert_ne!(up.px, lo.px);
}
