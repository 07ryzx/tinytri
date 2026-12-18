
use std::sync::Arc;

use crate::fb::{rgb, Framebuffer};
use crate::math::{Mat4, Vec3, Vec4};
use crate::raster::{self, ScreenVert};

#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub color: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Frag {
    pub u: f32,
    pub v: f32,
    pub z: f32,
    pub x: i32,
    pub y: i32,
    pub base: u32,
    pub texel: u32,
    pub ndl: f32,
}

pub type Shader = Arc<dyn Fn(Frag) -> u32 + Send + Sync>;

#[derive(Clone)]
pub struct Texture {
    pub w: usize,
    pub h: usize,
    pub px: Vec<u32>,
}

impl Texture {
    pub fn new(w: usize, h: usize, px: Vec<u32>) -> Texture {
        let need = w.saturating_mul(h);
        let mut px = px;
        px.resize(need, 0xFFFF_FFFF);
        Texture { w, h, px }
    }

    pub fn from_fn(w: usize, h: usize, f: impl Fn(usize, usize) -> u32) -> Texture {
        let mut px = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                px.push(f(x, y));
            }
        }
        Texture { w, h, px }
    }

    pub fn checker(w: usize, h: usize, cell: usize, a: u32, b: u32) -> Texture {
        let cell = cell.max(1);
        Texture::from_fn(w, h, |x, y| {
            if ((x / cell) + (y / cell)) & 1 == 0 { a } else { b }
        })
    }

    #[inline]
    pub fn sample(&self, u: f32, v: f32) -> u32 {
        if self.w == 0 || self.h == 0 {
            return 0xFFFF_FFFF;
        }
        let fx = (u * self.w as f32).floor();
        let fy = (v * self.h as f32).floor();
        if !fx.is_finite() || !fy.is_finite() {
            return 0xFFFF_FFFF;
        }
        let x = (fx as i64).rem_euclid(self.w as i64) as usize;
        let y = (fy as i64).rem_euclid(self.h as i64) as usize;
        self.px[y * self.w + x]
    }
}

#[derive(Clone)]
pub struct Material {
    pub color: u32,
    pub texture: Option<Arc<Texture>>,
    pub unlit: bool,
    pub shader: Option<Shader>,
}

impl Default for Material {
    fn default() -> Material {
        Material { color: 0xFFFF_FFFF, texture: None, unlit: false, shader: None }
    }
}

impl Material {
    pub fn textured(tex: Arc<Texture>) -> Material {
        Material { texture: Some(tex), ..Material::default() }
    }

    pub fn shader(shader: Shader) -> Material {
        Material { shader: Some(shader), ..Material::default() }
    }
}

#[derive(Clone)]
pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub uvs: Vec<[f32; 2]>,
    pub tris: Vec<Triangle>,
}

impl Mesh {
    pub fn new(verts: Vec<Vec3>, tris: Vec<Triangle>) -> Mesh {
        Mesh { verts, uvs: Vec::new(), tris }
    }

    pub fn with_uvs(verts: Vec<Vec3>, uvs: Vec<[f32; 2]>, tris: Vec<Triangle>) -> Mesh {
        Mesh { verts, uvs, tris }
    }

    pub fn cube(half: f32) -> Mesh {
        let h = half;
        let faces: [([Vec3; 4], u32); 6] = [
            ([Vec3::new(h, -h, h), Vec3::new(h, -h, -h), Vec3::new(h, h, -h), Vec3::new(h, h, h)], rgb(232, 82, 74)),
            ([Vec3::new(-h, -h, -h), Vec3::new(-h, -h, h), Vec3::new(-h, h, h), Vec3::new(-h, h, -h)], rgb(124, 96, 210)),
            ([Vec3::new(-h, h, h), Vec3::new(h, h, h), Vec3::new(h, h, -h), Vec3::new(-h, h, -h)], rgb(240, 234, 220)),
            ([Vec3::new(-h, -h, -h), Vec3::new(h, -h, -h), Vec3::new(h, -h, h), Vec3::new(-h, -h, h)], rgb(80, 178, 122)),
            ([Vec3::new(-h, -h, h), Vec3::new(h, -h, h), Vec3::new(h, h, h), Vec3::new(-h, h, h)], rgb(244, 176, 66)),
            ([Vec3::new(h, -h, -h), Vec3::new(-h, -h, -h), Vec3::new(-h, h, -h), Vec3::new(h, h, -h)], rgb(72, 132, 224)),
        ];
        let uv = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        let mut verts = Vec::with_capacity(24);
        let mut uvs = Vec::with_capacity(24);
        let mut tris = Vec::with_capacity(12);
        for (quad, color) in faces {
            let base = verts.len() as u32;
            for corner in 0..4 {
                verts.push(quad[corner]);
                uvs.push(uv[corner]);
            }
            tris.push(Triangle { a: base, b: base + 1, c: base + 2, color });
            tris.push(Triangle { a: base, b: base + 2, c: base + 3, color });
        }
        Mesh::with_uvs(verts, uvs, tris)
    }

    pub fn quad(w: f32, h: f32) -> Mesh {
        let (hw, hh) = (w * 0.5, h * 0.5);
        let verts = vec![
            Vec3::new(-hw, -hh, 0.0),
            Vec3::new(hw, -hh, 0.0),
            Vec3::new(hw, hh, 0.0),
            Vec3::new(-hw, hh, 0.0),
        ];
        let uvs = vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];
        let tris = vec![
            Triangle { a: 0, b: 1, c: 2, color: 0xFFFF_FFFF },
            Triangle { a: 0, b: 2, c: 3, color: 0xFFFF_FFFF },
        ];
        Mesh::with_uvs(verts, uvs, tris)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
}

impl Camera {
    pub fn look_at(eye: Vec3, target: Vec3) -> Camera {
        Camera {
            eye,
            target,
            up: Vec3::Y,
            fov_y: 60f32.to_radians(),
            near: 0.1,
            far: 200.0,
        }
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_at(self.eye, self.target, self.up)
    }

    pub fn proj(&self, aspect: f32) -> Mat4 {
        Mat4::perspective(self.fov_y, aspect, self.near, self.far)
    }
}

pub struct Renderer3D {
    pub w: usize,
    pub h: usize,
    pub depth: Vec<f32>,
    pub light: Vec3,
    pub ambient: f32,
    pub diffuse: f32,
    max_px: f32,
}

impl Renderer3D {
    pub fn new(w: usize, h: usize) -> Self {
        Renderer3D {
            w,
            h,
            depth: vec![1.0; w * h],
            light: Vec3::new(0.45, 0.8, 0.55).normalize(),
            ambient: 0.26,
            diffuse: 0.86,
            max_px: 1.0e8,
        }
    }

    pub fn begin(&mut self) {
        self.depth.fill(1.0);
    }

    pub fn draw_mesh(&mut self, fb: &mut Framebuffer, cam: &Camera, mesh: &Mesh, model: &Mat4) {
        self.draw_mesh_with(fb, cam, mesh, model, &Material::default());
    }

    pub fn draw_mesh_with(
        &mut self,
        fb: &mut Framebuffer,
        cam: &Camera,
        mesh: &Mesh,
        model: &Mat4,
        mat: &Material,
    ) {
        if fb.w != self.w || fb.h != self.h {
            return;
        }
        let view = cam.view();
        let proj = cam.proj(self.w as f32 / self.h as f32);
        let vp = proj.mul(&view);
        let light = self.light;
        let textured = mat.texture.is_some();
        let relit = !mat.unlit;
        let shader = mat.shader.as_ref();
        let has_uv = textured && mesh.uvs.len() == mesh.verts.len();

        for tri in &mesh.tris {
            let ia = tri.a as usize;
            let ib = tri.b as usize;
            let ic = tri.c as usize;
            if ia >= mesh.verts.len() || ib >= mesh.verts.len() || ic >= mesh.verts.len() {
                continue;
            }
            let wa = model.transform_point(mesh.verts[ia]);
            let wb = model.transform_point(mesh.verts[ib]);
            let wc = model.transform_point(mesh.verts[ic]);

            let n_raw = (wb - wa).cross(wc - wa);
            if n_raw.dot(cam.eye - wa) <= 0.0 {
                continue;
            }
            let n = n_raw.normalize();
            let ndl = n.dot(light).max(0.0);
            let shade = (self.ambient + self.diffuse * ndl).min(1.0);

            let tex_ref = mat.texture.as_deref();
            let base = tri.color;
            let mat_color = mat.color;

            let ca = vp.transform_point4(wa);
            let cb = vp.transform_point4(wb);
            let cc = vp.transform_point4(wc);
            let (poly, nverts) = clip_near([ca, cb, cc]);
            let mut puv = [[0.0f32; 2]; 4];
            if has_uv {
                let orig_uv = [mesh.uvs[ia], mesh.uvs[ib], mesh.uvs[ic]];
                for k in 0..nverts {
                    puv[k] = bary_uv(poly[k], [ca, cb, cc], orig_uv);
                }
            }
            for i in 1..nverts.saturating_sub(1) {
                let Some(s0) = self.to_screen(poly[0]) else { continue };
                let Some(s1) = self.to_screen(poly[i]) else { continue };
                let Some(s2) = self.to_screen(poly[i + 1]) else { continue };
                let v0 = apply_uv(s0, puv[0], has_uv);
                let v1 = apply_uv(s1, puv[i], has_uv);
                let v2 = apply_uv(s2, puv[i + 1], has_uv);

                if !has_uv && shader.is_none() {
                    let color = if mat_color == 0xFFFF_FFFF {
                        if relit { shade_color(base, shade) } else { base | 0xFF00_0000 }
                    } else {
                        let tinted = mul_color(base, mat_color);
                        if relit { shade_color(tinted, shade) } else { tinted | 0xFF00_0000 }
                    };
                    raster::fill_flat(fb, &mut self.depth, v0, v1, v2, color);
                    continue;
                }

                let frag = |mut f: Frag| -> u32 {
                    let base_c = if f.base == 0xFFFF_FFFF { mat_color } else { mul_color(f.base, mat_color) };
                    let mut c = if let Some(tex) = tex_ref {
                        f.texel = tex.sample(f.u, f.v);
                        if mat_color != 0xFFFF_FFFF { mul_color(f.texel, mat_color) } else { f.texel }
                    } else {
                        base_c
                    };
                    if relit {
                        c = shade_color(c, shade);
                    }
                    if let Some(sh) = shader {
                        c = sh(f);
                    }
                    c
                };
                raster::fill_attr(fb, &mut self.depth, v0, v1, v2, base, ndl, has_uv, &frag);
            }
        }
    }

    #[inline]
    fn to_screen(&self, c: Vec4) -> Option<ScreenVert> {
        if c.w <= 1.0e-6 {
            return None;
        }
        let inv = 1.0 / c.w;
        let ndc_x = c.x * inv;
        let ndc_y = c.y * inv;
        let ndc_z = c.z * inv;
        if !(ndc_x.is_finite() && ndc_y.is_finite() && ndc_z.is_finite()) {
            return None;
        }
        let x = ((ndc_x * 0.5 + 0.5) * self.w as f32).clamp(-self.max_px, self.max_px);
        let y = ((0.5 - ndc_y * 0.5) * self.h as f32).clamp(-self.max_px, self.max_px);
        Some(ScreenVert { x, y, z: ndc_z, iw: inv, uw: 0.0, vw: 0.0 })
    }
}

#[inline]
fn apply_uv(s: ScreenVert, uv: [f32; 2], has: bool) -> ScreenVert {
    if has {
        ScreenVert { uw: uv[0] * s.iw, vw: uv[1] * s.iw, ..s }
    } else {
        s
    }
}

fn bary_uv(p: Vec4, t: [Vec4; 3], uv: [[f32; 2]; 3]) -> [f32; 2] {
    let sub = |a: Vec4, b: Vec4| Vec4::new(a.x - b.x, a.y - b.y, a.z - b.z, a.w - b.w);
    let e1 = sub(t[1], t[0]);
    let e2 = sub(t[2], t[0]);
    let e = sub(p, t[0]);
    let d = |a: Vec4, b: Vec4| a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w;
    let d11 = d(e1, e1);
    let d12 = d(e1, e2);
    let d22 = d(e2, e2);
    let r1 = d(e, e1);
    let r2 = d(e, e2);
    let det = d11 * d22 - d12 * d12;
    if !det.is_finite() || det.abs() < 1e-20 {
        return uv[0];
    }
    let b1 = ((r1 * d22 - r2 * d12) / det).clamp(-1.0, 2.0);
    let b2 = ((r2 * d11 - r1 * d12) / det).clamp(-1.0, 2.0);
    let b0 = 1.0 - b1 - b2;
    [
        b0 * uv[0][0] + b1 * uv[1][0] + b2 * uv[2][0],
        b0 * uv[0][1] + b1 * uv[1][1] + b2 * uv[2][1],
    ]
}

#[inline]
fn mul_color(a: u32, b: u32) -> u32 {
    let r = (((a >> 16) & 0xFF) * ((b >> 16) & 0xFF)) / 255;
    let g = (((a >> 8) & 0xFF) * ((b >> 8) & 0xFF)) / 255;
    let bl = ((a & 0xFF) * (b & 0xFF)) / 255;
    let al = (((a >> 24) & 0xFF) * ((b >> 24) & 0xFF)) / 255;
    (al << 24) | (r << 16) | (g << 8) | bl
}

fn clip_near(tri: [Vec4; 3]) -> ([Vec4; 4], usize) {
    let mut out = [Vec4::default(); 4];
    let mut n = 0usize;
    for i in 0..3 {
        let a = tri[i];
        let b = tri[(i + 1) % 3];
        let fa = a.z + a.w;
        let fb = b.z + b.w;
        let ain = fa >= 0.0;
        let bin = fb >= 0.0;
        if ain {
            out[n] = a;
            n += 1;
        }
        if ain != bin {
            let t = fa / (fa - fb);
            out[n] = Vec4::new(
                a.x + (b.x - a.x) * t,
                a.y + (b.y - a.y) * t,
                a.z + (b.z - a.z) * t,
                a.w + (b.w - a.w) * t,
            );
            n += 1;
        }
    }
    (out, n)
}

#[inline]
fn shade_color(c: u32, s: f32) -> u32 {
    let r = (((c >> 16) & 0xFF) as f32 * s).round().clamp(0.0, 255.0) as u32;
    let g = (((c >> 8) & 0xFF) as f32 * s).round().clamp(0.0, 255.0) as u32;
    let b = ((c & 0xFF) as f32 * s).round().clamp(0.0, 255.0) as u32;
    ((c >> 24) << 24) | (r << 16) | (g << 8) | b
}
