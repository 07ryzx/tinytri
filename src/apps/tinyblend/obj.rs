use crate::apps::tinyblend::scene::{MeshData, Object};
use crate::math::Vec3;

pub fn export_objects(objects: &[Object]) -> String {
    let mut out = String::new();
    let mut base: u32 = 1;
    for obj in objects {
        let m = obj.transform.matrix();
        let verts = obj.deformed_verts();
        out.push_str("o ");
        out.push_str(&obj.name);
        out.push('\n');
        for v in &verts {
            let p = m.transform_point(*v);
            out.push_str(&format!("v {:.5} {:.5} {:.5}\n", p.x, p.y, p.z));
        }
        for t in &obj.mesh.tris {
            if t[0] as usize >= verts.len() || t[1] as usize >= verts.len() || t[2] as usize >= verts.len() {
                continue;
            }
            out.push_str(&format!("f {} {} {}\n", base + t[0], base + t[1], base + t[2]));
        }
        base += verts.len() as u32;
    }
    out
}

pub fn import_obj(text: &str) -> Result<MeshData, String> {
    let mut verts: Vec<Vec3> = Vec::new();
    let mut tris: Vec<[u32; 3]> = Vec::new();
    for (ln, line) in text.lines().enumerate() {
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("v") => {
                let x = parse_f(parts.next(), ln)?;
                let y = parse_f(parts.next(), ln)?;
                let z = parse_f(parts.next(), ln)?;
                if !(x.is_finite() && y.is_finite() && z.is_finite()) {
                    return Err(format!("line {}: non-finite vertex", ln + 1));
                }
                verts.push(Vec3::new(x, y, z));
            }
            Some("f") => {
                let mut idx: Vec<u32> = Vec::new();
                for tok in parts {
                    let head = tok.split('/').next().unwrap_or("");
                    let raw: i64 = head.parse().map_err(|_| format!("line {}: bad face index", ln + 1))?;
                    if raw == 0 {
                        return Err(format!("line {}: zero face index", ln + 1));
                    }
                    let resolved = if raw > 0 { raw - 1 } else { verts.len() as i64 + raw };
                    if resolved < 0 || resolved >= verts.len() as i64 {
                        return Err(format!("line {}: face index out of range", ln + 1));
                    }
                    idx.push(resolved as u32);
                }
                if idx.len() < 3 {
                    continue;
                }
                for i in 1..idx.len() - 1 {
                    tris.push([idx[0], idx[i], idx[i + 1]]);
                }
            }
            _ => {}
        }
    }
    if verts.is_empty() || tris.is_empty() {
        return Err("obj has no faces".to_string());
    }
    Ok(MeshData { verts, tris })
}

fn parse_f(tok: Option<&str>, ln: usize) -> Result<f32, String> {
    tok.ok_or_else(|| format!("line {}: truncated vertex", ln + 1))?
        .parse::<f32>()
        .map_err(|_| format!("line {}: bad number", ln + 1))
}
