
use crate::fb::{blend, Framebuffer};
use crate::mesh3d::Frag;

#[derive(Clone, Copy)]
pub struct ScreenVert {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub iw: f32,
    pub uw: f32,
    pub vw: f32,
}

const SUB: f32 = 16.0;
const SUB_I: i64 = 16;
const HALF_SUB: i64 = 8;

struct Setup {
    x0: i32,
    x1: i32,
    y0: i32,
    y1: i32,
    area: i64,
    e0: i64,
    e1: i64,
    e2: i64,
    de0x: i64,
    de1x: i64,
    de2x: i64,
    de0y: i64,
    de1y: i64,
    de2y: i64,
    v: [ScreenVert; 3],
}

#[inline(always)]
fn edge(ax: i64, ay: i64, bx: i64, by: i64, px: i64, py: i64) -> i64 {
    (bx - ax) * (py - ay) - (by - ay) * (px - ax)
}

fn setup(v0: ScreenVert, mut v1: ScreenVert, mut v2: ScreenVert, w: usize, h: usize) -> Option<Setup> {
    let area = (v1.x - v0.x) * (v2.y - v0.y) - (v1.y - v0.y) * (v2.x - v0.x);
    if !area.is_finite() || area.abs() < 1.0e-4 {
        return None;
    }
    if area < 0.0 {
        std::mem::swap(&mut v1, &mut v2);
    }
    let min_x = v0.x.min(v1.x).min(v2.x);
    let max_x = v0.x.max(v1.x).max(v2.x);
    let min_y = v0.y.min(v1.y).min(v2.y);
    let max_y = v0.y.max(v1.y).max(v2.y);
    if max_x < 0.0 || max_y < 0.0 || min_x > w as f32 || min_y > h as f32 {
        return None;
    }
    let x0 = min_x.floor().max(0.0).min((w - 1) as f32) as i32;
    let x1 = max_x.ceil().min((w - 1) as f32).max(0.0) as i32;
    let y0 = min_y.floor().max(0.0).min((h - 1) as f32) as i32;
    let y1 = max_y.ceil().min((h - 1) as f32).max(0.0) as i32;
    if x0 > x1 || y0 > y1 {
        return None;
    }
    let fx = |v: f32| -> i64 { (v * SUB).round() as i64 };
    let (ax, ay) = (fx(v0.x), fx(v0.y));
    let (bx, by) = (fx(v1.x), fx(v1.y));
    let (cx, cy) = (fx(v2.x), fx(v2.y));
    let area_f = edge(ax, ay, bx, by, cx, cy);
    if area_f == 0 {
        return None;
    }
    let px = x0 as i64 * SUB_I + HALF_SUB;
    let py = y0 as i64 * SUB_I + HALF_SUB;
    let e0 = edge(bx, by, cx, cy, px, py);
    let e1 = edge(cx, cy, ax, ay, px, py);
    let e2 = edge(ax, ay, bx, by, px, py);
    let de0x = -(cy - by) * SUB_I;
    let de0y = (cx - bx) * SUB_I;
    let de1x = -(ay - cy) * SUB_I;
    let de1y = (ax - cx) * SUB_I;
    let de2x = -(by - ay) * SUB_I;
    let de2y = (bx - ax) * SUB_I;
    Some(Setup {
        x0, x1, y0, y1, area: area_f, e0, e1, e2,
        de0x, de1x, de2x, de0y, de1y, de2y,
        v: [v0, v1, v2],
    })
}

impl Setup {
    #[inline]
    fn attr(&self, a: [f64; 3]) -> (f64, f64, f64) {
        let af = self.area as f64;
        let start = (self.e0 as f64 * a[0] + self.e1 as f64 * a[1] + self.e2 as f64 * a[2]) / af;
        let dx = (self.de0x as f64 * a[0] + self.de1x as f64 * a[1] + self.de2x as f64 * a[2]) / af;
        let dy = (self.de0y as f64 * a[0] + self.de1y as f64 * a[1] + self.de2y as f64 * a[2]) / af;
        (start, dx, dy)
    }
}

pub fn fill_flat(fb: &mut Framebuffer, depth: &mut [f32], v0: ScreenVert, v1: ScreenVert, v2: ScreenVert, color: u32) {
    let w = fb.w;
    let h = fb.h;
    let Some(s) = setup(v0, v1, v2, w, h) else {
        return;
    };
    let c = color | 0xFF00_0000;
    let z = s.v.map(|v| v.z as f64);
    let (z_start, dzdx, dzdy) = s.attr(z);
    let mut row_e0 = s.e0;
    let mut row_e1 = s.e1;
    let mut row_e2 = s.e2;
    let mut row_z = z_start as f32;
    let dzdx = dzdx as f32;
    let dzdy = dzdy as f32;
    for yy in s.y0..=s.y1 {
        let mut ce0 = row_e0;
        let mut ce1 = row_e1;
        let mut ce2 = row_e2;
        let mut cz = row_z;
        let mut idx = yy as usize * w + s.x0 as usize;
        for _ in s.x0..=s.x1 {
            if (ce0 | ce1 | ce2) >= 0 && cz < depth[idx] {
                depth[idx] = cz;
                fb.px[idx] = c;
            }
            ce0 += s.de0x;
            ce1 += s.de1x;
            ce2 += s.de2x;
            cz += dzdx;
            idx += 1;
        }
        row_e0 += s.de0y;
        row_e1 += s.de1y;
        row_e2 += s.de2y;
        row_z += dzdy;
    }
}

#[allow(clippy::too_many_arguments)]
pub fn fill_attr(
    fb: &mut Framebuffer,
    depth: &mut [f32],
    v0: ScreenVert,
    v1: ScreenVert,
    v2: ScreenVert,
    base: u32,
    ndl: f32,
    has_uv: bool,
    frag: &dyn Fn(Frag) -> u32,
) {
    let w = fb.w;
    let h = fb.h;
    let Some(s) = setup(v0, v1, v2, w, h) else {
        return;
    };
    let z = s.v.map(|v| v.z as f64);
    let (z_start, dzdx, dzdy) = s.attr(z);
    let uw = s.v.map(|v| v.uw as f64);
    let (uw_start, duwdx, duwdy) = s.attr(uw);
    let vw = s.v.map(|v| v.vw as f64);
    let (vw_start, dvwdx, dvwdy) = s.attr(vw);
    let iw = s.v.map(|v| v.iw as f64);
    let (iw_start, diwdx, diwdy) = s.attr(iw);

    let mut row_e0 = s.e0;
    let mut row_e1 = s.e1;
    let mut row_e2 = s.e2;
    let mut row_z = z_start;
    let mut row_uw = uw_start;
    let mut row_vw = vw_start;
    let mut row_iw = iw_start;

    for yy in s.y0..=s.y1 {
        let mut ce0 = row_e0;
        let mut ce1 = row_e1;
        let mut ce2 = row_e2;
        let mut cz = row_z;
        let mut cuw = row_uw;
        let mut cvw = row_vw;
        let mut ciw = row_iw;
        let mut idx = yy as usize * w + s.x0 as usize;
        let mut px = s.x0;
        for _ in s.x0..=s.x1 {
            if (ce0 | ce1 | ce2) >= 0 && (cz as f32) < depth[idx] {
                let (u, v) = if has_uv && ciw > 0.0 {
                    let inv = 1.0 / ciw;
                    ((cuw * inv) as f32, (cvw * inv) as f32)
                } else {
                    (0.0, 0.0)
                };
                let color = frag(Frag { u, v, z: cz as f32, x: px, y: yy, base, texel: 0xFFFF_FFFF, ndl });
                let a = color >> 24;
                if a != 0 {
                    fb.px[idx] = if a == 255 { color | 0xFF00_0000 } else { blend(fb.px[idx], color) };
                    depth[idx] = cz as f32;
                }
            }
            ce0 += s.de0x;
            ce1 += s.de1x;
            ce2 += s.de2x;
            cz += dzdx;
            cuw += duwdx;
            cvw += dvwdx;
            ciw += diwdx;
            idx += 1;
            px += 1;
        }
        row_e0 += s.de0y;
        row_e1 += s.de1y;
        row_e2 += s.de2y;
        row_z += dzdy;
        row_uw += duwdy;
        row_vw += dvwdy;
        row_iw += diwdy;
    }
}
