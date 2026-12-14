//! mesh.rs — mesh poligon (vertex + face) dan generator primitif.
use crate::math::{GeometryData, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MeshData {
    pub vertices: Vec<Vec3>,
    /// Setiap face adalah lista indeks vertex (boleh n-gon).
    pub faces: Vec<Vec<usize>>,
}

impl MeshData {
    pub fn empty() -> Self { Self { vertices: Vec::new(), faces: Vec::new() } }

    /// Daftar edge unik (a, b) dengan a < b.
    pub fn edges(&self) -> Vec<(usize, usize)> {
        let mut seen: HashSet<(usize, usize)> = HashSet::new();
        let mut out = Vec::new();
        for f in &self.faces {
            for i in 0..f.len() {
                let a = f[i];
                let b = f[(i + 1) % f.len()];
                if a == b { continue; }
                let (lo, hi) = if a < b { (a, b) } else { (b, a) };
                if seen.insert((lo, hi)) { out.push((lo, hi)); }
            }
        }
        out
    }

    /// Normal sebuah face (rata-rata cross product, mengabaikan degenerat).
    pub fn face_normal(&self, face: &[usize]) -> Vec3 {
        let mut n = Vec3::ZERO;
        for i in 0..face.len() {
            let a = self.vertices[face[i]];
            let b = self.vertices[face[(i + 1) % face.len()]];
            n = n.add(a.cross(b));
        }
        n.normalize()
    }

    pub fn face_center(&self, face: &[usize]) -> Vec3 {
        if face.is_empty() { return Vec3::ZERO; }
        let mut c = Vec3::ZERO;
        for &i in face { c = c.add(self.vertices[i]); }
        c.mul(1.0 / face.len() as f32)
    }

    /// Konversi ke data render: triangle list + normal (flat atau smooth).
    pub fn to_geometry(&self, smooth: bool) -> GeometryData {
        let mut positions = Vec::with_capacity(self.vertices.len() * 3);
        for v in &self.vertices { positions.extend_from_slice(&v.to_array()); }

        // Normal vertex: rata-rata normal face-around-vertex untuk smooth.
        let mut normals = vec![Vec3::ZERO; self.vertices.len()];
        if smooth {
            for f in &self.faces {
                let n = self.face_normal(f);
                for &i in f { normals[i] = normals[i].add(n); }
            }
            for n in &mut normals { *n = n.normalize(); }
        } else {
            // Flat shading: normal dihitung per triangle di shader dari posisi,
            // di sini beri normal face agar cukup untuk kebutuhan kita.
            for f in &self.faces {
                let n = self.face_normal(f);
                for &i in f { normals[i] = n; }
            }
        }

        let mut indices = Vec::with_capacity(self.faces.len() * 3);
        for f in &self.faces {
            if f.len() < 3 { continue; }
            for i in 1..f.len() - 1 {
                indices.push(f[0] as u32);
                indices.push(f[i] as u32);
                indices.push(f[i + 1] as u32);
            }
        }

        let mut nout = Vec::with_capacity(normals.len() * 3);
        for n in &normals { nout.extend_from_slice(&n.to_array()); }

        GeometryData { positions, normals: nout, indices }
    }

    /// Bounding box lokal untuk frame-selected / gizmo.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        if self.vertices.is_empty() { return (Vec3::ZERO, Vec3::ZERO); }
        let mut mn = self.vertices[0];
        let mut mx = self.vertices[0];
        for &v in &self.vertices {
            mn.x = mn.x.min(v.x); mn.y = mn.y.min(v.y); mn.z = mn.z.min(v.z);
            mx.x = mx.x.max(v.x); mx.y = mx.y.max(v.y); mx.z = mx.z.max(v.z);
        }
        (mn, mx)
    }
}

fn grid_faces(rows: usize, cols: usize, offset: usize) -> Vec<Vec<usize>> {
    let mut faces = Vec::with_capacity((rows - 1) * (cols - 1));
    for r in 0..rows - 1 {
        for c in 0..cols - 1 {
            let a = offset + r * cols + c;
            let b = a + 1;
            let d = a + cols;
            let e = d + 1;
            faces.push(vec![a, b, e, d]);
        }
    }
    faces
}

pub fn primitive(kind: &str) -> MeshData {
    match kind.to_lowercase().as_str() {
        "cube" | "box" | "kubus" => cube(),
        "sphere" | "ball" | "bola" => sphere(16, 24),
        "cylinder" | "silinder" => cylinder(24),
        "plane" | "bidang" => plane(),
        "pyramid" | "piramida" => pyramid(),
        "cone" | "kerucut" => cone(24),
        "torus" => torus(24, 12),
        _ => cube(),
    }
}

pub fn cube() -> MeshData {
    let v = vec![
        Vec3::new(-0.5, -0.5, 0.5), Vec3::new(0.5, -0.5, 0.5),
        Vec3::new(0.5, 0.5, 0.5), Vec3::new(-0.5, 0.5, 0.5),
        Vec3::new(0.5, -0.5, -0.5), Vec3::new(-0.5, -0.5, -0.5),
        Vec3::new(-0.5, 0.5, -0.5), Vec3::new(0.5, 0.5, -0.5),
    ];
    let f = vec![
        vec![0, 1, 2, 3], vec![4, 5, 6, 7],
        vec![1, 4, 7, 2], vec![5, 0, 3, 6],
        vec![3, 2, 7, 6], vec![5, 4, 1, 0],
    ];
    MeshData { vertices: v, faces: f }
}

pub fn sphere(lat: usize, lon: usize) -> MeshData {
    let mut vertices = Vec::with_capacity((lat + 1) * (lon + 1));
    for i in 0..=lat {
        let phi = (i as f32 / lat as f32) * std::f32::consts::PI;
        for j in 0..=lon {
            let theta = (j as f32 / lon as f32) * std::f32::consts::PI * 2.0;
            vertices.push(Vec3::new(
                phi.sin() * theta.cos() * 0.5,
                phi.cos() * 0.5,
                phi.sin() * theta.sin() * 0.5,
            ));
        }
    }
    MeshData { vertices, faces: grid_faces(lat + 1, lon + 1, 0) }
}

pub fn cylinder(seg: usize) -> MeshData {
    let mut vertices = Vec::with_capacity(seg * 2 + 2);
    for i in 0..seg {
        let a = i as f32 / seg as f32 * std::f32::consts::PI * 2.0;
        vertices.push(Vec3::new(a.cos() * 0.5, -0.5, a.sin() * 0.5));
    }
    for i in 0..seg {
        let a = i as f32 / seg as f32 * std::f32::consts::PI * 2.0;
        vertices.push(Vec3::new(a.cos() * 0.5, 0.5, a.sin() * 0.5));
    }
    let top = vertices.len(); vertices.push(Vec3::new(0.0, 0.5, 0.0));
    let bot = vertices.len(); vertices.push(Vec3::new(0.0, -0.5, 0.0));
    let mut faces = Vec::with_capacity(seg + 2);
    for i in 0..seg {
        let j = (i + 1) % seg;
        faces.push(vec![i, j, seg + j, seg + i]);
    }
    let mut topf = Vec::with_capacity(seg);
    let mut botf = Vec::with_capacity(seg);
    for i in 0..seg { topf.push(seg + i); botf.push((seg - 1 - i) % seg); }
    faces.push(topf);
    faces.push(botf);
    let _ = (top, bot);
    MeshData { vertices, faces }
}

pub fn plane() -> MeshData {
    MeshData {
        vertices: vec![
            Vec3::new(-0.5, 0.0, 0.5), Vec3::new(0.5, 0.0, 0.5),
            Vec3::new(0.5, 0.0, -0.5), Vec3::new(-0.5, 0.0, -0.5),
        ],
        faces: vec![vec![0, 1, 2, 3]],
    }
}

pub fn pyramid() -> MeshData {
    MeshData {
        vertices: vec![
            Vec3::new(-0.5, -0.5, -0.5), Vec3::new(0.5, -0.5, -0.5),
            Vec3::new(0.5, -0.5, 0.5), Vec3::new(-0.5, -0.5, 0.5),
            Vec3::new(0.0, 0.5, 0.0),
        ],
        faces: vec![
            vec![0, 1, 4], vec![1, 2, 4], vec![2, 3, 4], vec![3, 0, 4],
            vec![3, 2, 1, 0],
        ],
    }
}

pub fn cone(seg: usize) -> MeshData {
    let mut vertices = Vec::with_capacity(seg + 2);
    for i in 0..seg {
        let a = i as f32 / seg as f32 * std::f32::consts::PI * 2.0;
        vertices.push(Vec3::new(a.cos() * 0.5, -0.5, a.sin() * 0.5));
    }
    let apex = vertices.len(); vertices.push(Vec3::new(0.0, 0.5, 0.0));
    let mut faces = Vec::with_capacity(seg + 1);
    for i in 0..seg {
        let j = (i + 1) % seg;
        faces.push(vec![i, j, apex]);
    }
    let base: Vec<usize> = (0..seg).rev().collect();
    faces.push(base);
    MeshData { vertices, faces }
}

pub fn torus(major_seg: usize, minor_seg: usize) -> MeshData {
    let mut vertices = Vec::with_capacity(major_seg * minor_seg);
    for i in 0..major_seg {
        let u = i as f32 / major_seg as f32 * std::f32::consts::PI * 2.0;
        for j in 0..minor_seg {
            let v = j as f32 / minor_seg as f32 * std::f32::consts::PI * 2.0;
            let r = 0.35 + 0.15 * v.cos();
            vertices.push(Vec3::new(r * u.cos(), 0.15 * v.sin(), r * u.sin()));
        }
    }
    let mut faces = Vec::with_capacity(major_seg * minor_seg);
    for i in 0..major_seg {
        for j in 0..minor_seg {
            let ni = (i + 1) % major_seg;
            let nj = (j + 1) % minor_seg;
            faces.push(vec![
                i * minor_seg + j,
                ni * minor_seg + j,
                ni * minor_seg + nj,
                i * minor_seg + nj,
            ]);
        }
    }
    MeshData { vertices, faces }
}

/// Operasi manipulasi mesh (dipakai oleh tools MCP).
pub mod ops {
    use super::*;

    /// Extrude face: duplikat vertex face, geser sepanjang normal, tutup sisi.
    pub fn extrude(mesh: &mut MeshData, face_indices: &[usize], distance: f32) -> usize {
        if face_indices.is_empty() { return 0; }
        let mut done = 0;
        for &fi in face_indices.iter().rev() {
            if fi >= mesh.faces.len() { continue; }
            let face = mesh.faces[fi].clone();
            if face.len() < 3 { continue; }
            let normal = mesh.face_normal(&face);
            let mut new_ring = Vec::with_capacity(face.len());
            for &vi in &face {
                let p = mesh.vertices[vi].add(normal.mul(distance));
                new_ring.push(mesh.vertices.len());
                mesh.vertices.push(p);
            }
            // Sisi: quad antara edge lama dan edge baru
            for i in 0..face.len() {
                let j = (i + 1) % face.len();
                mesh.faces.push(vec![face[i], face[j], new_ring[j], new_ring[i]]);
            }
            mesh.faces[fi] = new_ring;
            done += 1;
        }
        done
    }

    /// Subdivide semua face dengan memotong edge di tengah + titik pusat.
    pub fn subdivide(mesh: &mut MeshData) -> usize {
        let mut mid: HashMap<(usize, usize), usize> = HashMap::new();
        let original_faces = mesh.faces.clone();
        let mut out = Vec::with_capacity(original_faces.len() * 4);
        for face in &original_faces {
            if face.len() < 3 { continue; }
            let mut ring = Vec::with_capacity(face.len());
            for i in 0..face.len() {
                let a = face[i];
                let b = face[(i + 1) % face.len()];
                let key = if a < b { (a, b) } else { (b, a) };
                let m = if let Some(&idx) = mid.get(&key) {
                    idx
                } else {
                    let idx = mesh.vertices.len();
                    mesh.vertices.push(mesh.vertices[a].lerp(mesh.vertices[b], 0.5));
                    mid.insert(key, idx);
                    idx
                };
                ring.push(m);
            }
            let center_idx = mesh.vertices.len();
            mesh.vertices.push(mesh.face_center(face));
            let n = ring.len();
            // n kuad: [vertex asli, midpoint edge berikutnya, pusat, midpoint edge sebelumnya]
            for i in 0..n {
                out.push(vec![face[i], ring[i], center_idx, ring[(i + n - 1) % n]]);
            }
        }
        mesh.faces = out;
        original_faces.len()
    }

    /// Inset face: buat ring dalam dan sisi penghubung.
    pub fn inset(mesh: &mut MeshData, face_indices: &[usize], amount: f32) -> usize {
        let mut done = 0;
        for &fi in face_indices.iter().rev() {
            if fi >= mesh.faces.len() { continue; }
            let face = mesh.faces[fi].clone();
            if face.len() < 3 { continue; }
            let center = mesh.face_center(&face);
            let mut inner = Vec::with_capacity(face.len());
            for &vi in &face {
                let p = mesh.vertices[vi].lerp(center, amount.clamp(0.0, 0.95));
                inner.push(mesh.vertices.len());
                mesh.vertices.push(p);
            }
            for i in 0..face.len() {
                let j = (i + 1) % face.len();
                mesh.faces.push(vec![face[i], face[j], inner[j], inner[i]]);
            }
            mesh.faces[fi] = inner;
            done += 1;
        }
        done
    }

    /// Hapus vertex beserta face yang memakainya.
    pub fn delete_vertices(mesh: &mut MeshData, indices: &[usize]) -> usize {
        let kill: std::collections::HashSet<usize> = indices.iter().copied().collect();
        if kill.is_empty() { return 0; }
        let old_len = mesh.vertices.len();
        let mut map = vec![usize::MAX; old_len];
        let mut verts = Vec::with_capacity(old_len);
        for i in 0..old_len {
            if kill.contains(&i) { continue; }
            map[i] = verts.len();
            verts.push(mesh.vertices[i]);
        }
        let mut faces = Vec::new();
        for f in &mesh.faces {
            if f.iter().any(|i| kill.contains(i)) { continue; }
            let nf: Vec<usize> = f.iter().map(|i| map[*i]).collect();
            if nf.len() >= 3 { faces.push(nf); }
        }
        mesh.vertices = verts;
        mesh.faces = faces;
        kill.len()
    }

    /// Hapus face berdasarkan indeksnya.
    pub fn delete_faces(mesh: &mut MeshData, indices: &[usize]) -> usize {
        let kill: std::collections::HashSet<usize> = indices.iter().copied().collect();
        let before = mesh.faces.len();
        mesh.faces = mesh.faces.iter().enumerate()
            .filter(|(i, _)| !kill.contains(i))
            .map(|(_, f)| f.clone())
            .collect();
        before - mesh.faces.len()
    }

    /// Weld vertex yang posisinya sangat dekat (untuk mirror/cleanup).
    pub fn weld(mesh: &mut MeshData, eps: f32) -> usize {
        let mut map = vec![usize::MAX; mesh.vertices.len()];
        let mut uniq: Vec<Vec3> = Vec::new();
        for (i, &v) in mesh.vertices.iter().enumerate() {
            if let Some(pos) = uniq.iter().position(|u| u.distance(v) < eps) {
                map[i] = pos;
            } else {
                map[i] = uniq.len();
                uniq.push(v);
            }
        }
        let removed = mesh.vertices.len() - uniq.len();
        mesh.vertices = uniq;
        for f in &mut mesh.faces {
            for i in f.iter_mut() { *i = map[*i]; }
            f.dedup();
        }
        mesh.faces.retain(|f| f.len() >= 3);
        removed
    }
}
