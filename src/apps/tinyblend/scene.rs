use crate::math::{Mat4, Vec3};

pub const PALETTE: [u32; 8] = [
    0xFFD9D4C7,
    0xFFD98A3A,
    0xFF6F9FB5,
    0xFFB8605A,
    0xFF7FA06B,
    0xFF9C86B8,
    0xFFC9B458,
    0xFF5B5F66,
];

#[derive(Clone, Copy, PartialEq)]
pub enum TexKind {
    None,
    Checker,
    Stripes,
    Dots,
}

impl TexKind {
    pub fn next(self) -> TexKind {
        match self {
            TexKind::None => TexKind::Checker,
            TexKind::Checker => TexKind::Stripes,
            TexKind::Stripes => TexKind::Dots,
            TexKind::Dots => TexKind::None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TexKind::None => "solid",
            TexKind::Checker => "checker",
            TexKind::Stripes => "stripes",
            TexKind::Dots => "dots",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Shade {
    Solid,
    Unlit,
    Wire,
}

impl Shade {
    pub fn next(self) -> Shade {
        match self {
            Shade::Solid => Shade::Unlit,
            Shade::Unlit => Shade::Wire,
            Shade::Wire => Shade::Solid,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Shade::Solid => "solid",
            Shade::Unlit => "unlit",
            Shade::Wire => "wire",
        }
    }
}

#[derive(Clone)]
pub struct MeshData {
    pub verts: Vec<Vec3>,
    pub tris: Vec<[u32; 3]>,
}

impl MeshData {
    pub fn cube() -> MeshData {
        let v = vec![
            Vec3::new(-1.0, -1.0, -1.0),
            Vec3::new(1.0, -1.0, -1.0),
            Vec3::new(1.0, 1.0, -1.0),
            Vec3::new(-1.0, 1.0, -1.0),
            Vec3::new(-1.0, -1.0, 1.0),
            Vec3::new(1.0, -1.0, 1.0),
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::new(-1.0, 1.0, 1.0),
        ];
        let t = vec![
            [4, 5, 6], [4, 6, 7],
            [1, 0, 3], [1, 3, 2],
            [1, 2, 6], [1, 6, 5],
            [0, 4, 7], [0, 7, 3],
            [3, 7, 6], [3, 6, 2],
            [0, 1, 5], [0, 5, 4],
        ];
        MeshData { verts: v, tris: t }
    }

    pub fn sphere(seg: usize, rings: usize) -> MeshData {
        let seg = seg.max(4);
        let rings = rings.max(2);
        let mut verts = Vec::new();
        for i in 0..=rings {
            let lat = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / rings as f32;
            let (sl, cl) = lat.sin_cos();
            for j in 0..seg {
                let lon = std::f32::consts::TAU * j as f32 / seg as f32;
                let (so, co) = lon.sin_cos();
                verts.push(Vec3::new(cl * co, sl, cl * so));
            }
        }
        let mut tris = Vec::new();
        for i in 0..rings {
            for j in 0..seg {
                let j1 = (j + 1) % seg;
                let a = (i * seg + j) as u32;
                let b = (i * seg + j1) as u32;
                let c = ((i + 1) * seg + j) as u32;
                let d = ((i + 1) * seg + j1) as u32;
                if i > 0 {
                    tris.push([a, c, b]);
                }
                if i + 1 < rings {
                    tris.push([b, c, d]);
                }
            }
        }
        MeshData { verts, tris }
    }

    pub fn cylinder(seg: usize) -> MeshData {
        let seg = seg.max(4);
        let mut verts = Vec::new();
        for j in 0..seg {
            let a = std::f32::consts::TAU * j as f32 / seg as f32;
            let (s, c) = a.sin_cos();
            verts.push(Vec3::new(c, -1.0, s));
        }
        for j in 0..seg {
            let a = std::f32::consts::TAU * j as f32 / seg as f32;
            let (s, c) = a.sin_cos();
            verts.push(Vec3::new(c, 1.0, s));
        }
        let top_c = verts.len() as u32;
        verts.push(Vec3::new(0.0, 1.0, 0.0));
        let bot_c = verts.len() as u32;
        verts.push(Vec3::new(0.0, -1.0, 0.0));
        let mut tris = Vec::new();
        let n = seg as u32;
        for j in 0..seg as u32 {
            let j1 = (j + 1) % n;
            let b0 = j;
            let b1 = j1;
            let t0 = n + j;
            let t1 = n + j1;
            tris.push([b0, t0, b1]);
            tris.push([b1, t0, t1]);
            tris.push([top_c, t1, t0]);
            tris.push([bot_c, b0, b1]);
        }
        MeshData { verts, tris }
    }

    pub fn cone(seg: usize) -> MeshData {
        let seg = seg.max(4);
        let mut verts = Vec::new();
        for j in 0..seg {
            let a = std::f32::consts::TAU * j as f32 / seg as f32;
            let (s, c) = a.sin_cos();
            verts.push(Vec3::new(c, -1.0, s));
        }
        let apex = verts.len() as u32;
        verts.push(Vec3::new(0.0, 1.0, 0.0));
        let bot_c = verts.len() as u32;
        verts.push(Vec3::new(0.0, -1.0, 0.0));
        let mut tris = Vec::new();
        let n = seg as u32;
        for j in 0..seg as u32 {
            let j1 = (j + 1) % n;
            tris.push([j, apex, j1]);
            tris.push([bot_c, j, j1]);
        }
        MeshData { verts, tris }
    }

    pub fn plane() -> MeshData {
        MeshData {
            verts: vec![
                Vec3::new(-1.0, 0.0, -1.0),
                Vec3::new(1.0, 0.0, -1.0),
                Vec3::new(1.0, 0.0, 1.0),
                Vec3::new(-1.0, 0.0, 1.0),
            ],
            tris: vec![[0, 2, 1], [0, 3, 2]],
        }
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut lo = Vec3::new(f32::MAX, f32::MAX, f32::MAX);
        let mut hi = Vec3::new(f32::MIN, f32::MIN, f32::MIN);
        for v in &self.verts {
            lo.x = lo.x.min(v.x);
            lo.y = lo.y.min(v.y);
            lo.z = lo.z.min(v.z);
            hi.x = hi.x.max(v.x);
            hi.y = hi.y.max(v.y);
            hi.z = hi.z.max(v.z);
        }
        if self.verts.is_empty() {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        (lo, hi)
    }

    pub fn tri_normal(&self, tri: [u32; 3]) -> Vec3 {
        let a = self.verts[tri[0] as usize];
        let b = self.verts[tri[1] as usize];
        let c = self.verts[tri[2] as usize];
        (b - a).cross(c - a).normalize()
    }

    pub fn vertex_normals(&self) -> Vec<Vec3> {
        let mut acc = vec![Vec3::ZERO; self.verts.len()];
        for t in &self.tris {
            let ia = t[0] as usize;
            let ib = t[1] as usize;
            let ic = t[2] as usize;
            if ia >= self.verts.len() || ib >= self.verts.len() || ic >= self.verts.len() {
                continue;
            }
            let a = self.verts[ia];
            let b = self.verts[ib];
            let c = self.verts[ic];
            let n = (b - a).cross(c - a);
            acc[ia] = acc[ia] + n;
            acc[ib] = acc[ib] + n;
            acc[ic] = acc[ic] + n;
        }
        for n in acc.iter_mut() {
            *n = n.normalize();
        }
        acc
    }

    pub fn extrude_triangle(&mut self, tri_idx: usize, dist: f32) -> bool {
        if tri_idx >= self.tris.len() {
            return false;
        }
        let tri = self.tris[tri_idx];
        let n = self.tri_normal(tri);
        let (ia, ib, ic) = (tri[0], tri[1], tri[2]);
        let a = self.verts[ia as usize];
        let b = self.verts[ib as usize];
        let c = self.verts[ic as usize];
        let a2 = self.verts.len() as u32;
        self.verts.push(a + n * dist);
        let b2 = self.verts.len() as u32;
        self.verts.push(b + n * dist);
        let c2 = self.verts.len() as u32;
        self.verts.push(c + n * dist);
        self.tris[tri_idx] = [a2, b2, c2];
        self.tris.push([ia, ib, b2]);
        self.tris.push([ia, b2, a2]);
        self.tris.push([ib, ic, c2]);
        self.tris.push([ib, c2, b2]);
        self.tris.push([ic, ia, a2]);
        self.tris.push([ic, a2, c2]);
        true
    }

    pub fn subdivide(&mut self) {
        let mut out = Vec::with_capacity(self.tris.len() * 4);
        let old = self.tris.clone();
        for t in old {
            let (ia, ib, ic) = (t[0], t[1], t[2]);
            let a = self.verts[ia as usize];
            let b = self.verts[ib as usize];
            let c = self.verts[ic as usize];
            let ab = self.verts.len() as u32;
            self.verts.push((a + b) * 0.5);
            let bc = self.verts.len() as u32;
            self.verts.push((b + c) * 0.5);
            let ca = self.verts.len() as u32;
            self.verts.push((c + a) * 0.5);
            out.push([ia, ab, ca]);
            out.push([ab, ib, bc]);
            out.push([ca, bc, ic]);
            out.push([ab, bc, ca]);
        }
        self.tris = out;
    }

    pub fn delete_vertex(&mut self, vi: usize) -> bool {
        if vi >= self.verts.len() {
            return false;
        }
        self.verts.remove(vi);
        let v = vi as u32;
        self.tris.retain(|t| t[0] != v && t[1] != v && t[2] != v);
        for t in self.tris.iter_mut() {
            for i in t.iter_mut() {
                if *i > v {
                    *i -= 1;
                }
            }
        }
        true
    }
}

#[derive(Clone, Copy)]
pub struct Transform {
    pub pos: Vec3,
    pub rot: Vec3,
    pub scale: f32,
}

impl Transform {
    pub fn new(pos: Vec3) -> Transform {
        Transform { pos, rot: Vec3::ZERO, scale: 1.0 }
    }

    pub fn matrix(&self) -> Mat4 {
        let s = Vec3::new(self.scale, self.scale, self.scale);
        Mat4::translation(self.pos)
            .mul(&Mat4::rotation_y(self.rot.y))
            .mul(&Mat4::rotation_x(self.rot.x))
            .mul(&Mat4::rotation_z(self.rot.z))
            .mul(&Mat4::scale(s))
    }
}

#[derive(Clone, Copy)]
pub struct Key {
    pub frame: u32,
    pub t: Transform,
}

#[derive(Clone)]
pub struct Bone {
    pub head: Vec3,
    pub tail: Vec3,
    pub parent: Option<usize>,
    pub angle: f32,
}

#[derive(Clone)]
pub struct Rig {
    pub bones: Vec<Bone>,
    pub bind: Vec<usize>,
}

#[derive(Clone)]
pub struct Object {
    pub name: String,
    pub mesh: MeshData,
    pub transform: Transform,
    pub color: u32,
    pub tex: TexKind,
    pub shade: Shade,
    pub keys: Vec<Key>,
    pub rig: Option<Rig>,
    pub selected_vert: Option<usize>,
    pub selected_bone: usize,
}

impl Object {
    pub fn new(name: &str, mesh: MeshData, pos: Vec3) -> Object {
        let color = PALETTE[0];
        Object {
            name: name.to_string(),
            mesh,
            transform: Transform::new(pos),
            color,
            tex: TexKind::None,
            shade: Shade::Solid,
            keys: Vec::new(),
            rig: None,
            selected_vert: None,
            selected_bone: 0,
        }
    }

    pub fn insert_key(&mut self, frame: u32) {
        let k = Key { frame, t: self.transform };
        if let Some(existing) = self.keys.iter_mut().find(|x| x.frame == frame) {
            *existing = k;
        } else {
            self.keys.push(k);
            self.keys.sort_by_key(|x| x.frame);
        }
    }

    pub fn sample(&self, frame: u32) -> Option<Transform> {
        if self.keys.is_empty() {
            return None;
        }
        if frame <= self.keys[0].frame {
            return Some(self.keys[0].t);
        }
        let last = self.keys[self.keys.len() - 1];
        if frame >= last.frame {
            return Some(last.t);
        }
        for w in self.keys.windows(2) {
            let a = w[0];
            let b = w[1];
            if frame >= a.frame && frame <= b.frame {
                let span = (b.frame - a.frame).max(1) as f32;
                let mut t = (frame - a.frame) as f32 / span;
                t = t * t * (3.0 - 2.0 * t);
                return Some(Transform {
                    pos: lerp3(a.t.pos, b.t.pos, t),
                    rot: lerp3(a.t.rot, b.t.rot, t),
                    scale: a.t.scale + (b.t.scale - a.t.scale) * t,
                });
            }
        }
        Some(last.t)
    }
}

pub fn lerp3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    Vec3::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, a.z + (b.z - a.z) * t)
}

pub fn rot_z(v: Vec3, a: f32) -> Vec3 {
    let (s, c) = a.sin_cos();
    Vec3::new(v.x * c - v.y * s, v.x * s + v.y * c, v.z)
}

pub fn bone_pose(rig: &Rig) -> Vec<(Vec3, f32)> {
    let mut out: Vec<(Vec3, f32)> = Vec::with_capacity(rig.bones.len());
    for (i, b) in rig.bones.iter().enumerate() {
        match b.parent {
            Some(p) if p < i => {
                let (ph, pa) = out[p];
                let off = b.head - rig.bones[p].head;
                out.push((ph + rot_z(off, pa), pa + b.angle));
            }
            _ => out.push((b.head, b.angle)),
        }
    }
    out
}

impl Object {
    pub fn deformed_verts(&self) -> Vec<Vec3> {
        let Some(rig) = &self.rig else {
            return self.mesh.verts.clone();
        };
        if rig.bones.is_empty() {
            return self.mesh.verts.clone();
        }
        let cum = bone_pose(rig);
        let mut out = Vec::with_capacity(self.mesh.verts.len());
        for (i, v) in self.mesh.verts.iter().enumerate() {
            let b = rig.bind.get(i).copied().unwrap_or(0).min(rig.bones.len() - 1);
            let (wh, ang) = cum[b];
            out.push(wh + rot_z(*v - rig.bones[b].head, ang));
        }
        out
    }

    pub fn world_verts(&self) -> Vec<Vec3> {
        let m = self.transform.matrix();
        self.deformed_verts().iter().map(|v| m.transform_point(*v)).collect()
    }

    pub fn create_rig(&mut self) {
        let (lo, hi) = self.mesh.bounds();
        if self.mesh.verts.is_empty() || (hi.y - lo.y) < 1e-3 {
            return;
        }
        let cx = (lo.x + hi.x) * 0.5;
        let cz = (lo.z + hi.z) * 0.5;
        let mid = (lo.y + hi.y) * 0.5;
        let bones = vec![
            Bone { head: Vec3::new(cx, lo.y, cz), tail: Vec3::new(cx, mid, cz), parent: None, angle: 0.0 },
            Bone { head: Vec3::new(cx, mid, cz), tail: Vec3::new(cx, hi.y, cz), parent: Some(0), angle: 0.0 },
        ];
        let mut bind = Vec::with_capacity(self.mesh.verts.len());
        for v in &self.mesh.verts {
            let d0 = seg_dist(*v, bones[0].head, bones[0].tail);
            let d1 = seg_dist(*v, bones[1].head, bones[1].tail);
            bind.push(if d0 <= d1 { 0 } else { 1 });
        }
        self.rig = Some(Rig { bones, bind });
        self.selected_bone = 0;
    }
}

fn seg_dist(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let ab = b - a;
    let len2 = ab.dot(ab);
    if len2 < 1e-12 {
        return (p - a).length();
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}
