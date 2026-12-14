//! scene.rs — state aplikasi: objek, mode, seleksi, animasi, undo/redo.
use crate::math::{GeometryData, Quat, Vec3};
use crate::mesh::{self, MeshData};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectKind { Mesh, Sun, Point, Ambient }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode { Object, Edit }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ElementMode { Vertex, Edge, Face }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shading { Solid, Shaded, Wireframe, Material }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewPreset { Perspective, Front, Back, Left, Right, Top, Bottom }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransformMode { Translate, Rotate, Scale }

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Transform {
    pub position: Vec3,
    /// Rotasi Euler derajat.
    pub rotation: Vec3,
    pub scale: Vec3,
}
impl Default for Transform {
    fn default() -> Self {
        Self { position: Vec3::ZERO, rotation: Vec3::ZERO, scale: Vec3::ONE }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Object {
    pub id: i64,
    pub name: String,
    pub kind: ObjectKind,
    pub mesh: Option<MeshData>,
    pub transform: Transform,
    pub color: [f32; 3],
    pub metalness: f32,
    pub roughness: f32,
    pub opacity: f32,
    pub intensity: f32,
    pub wireframe: bool,
    pub visible: bool,
    pub locked: bool,
    pub smooth: bool,
    pub collection: String,
}

impl Object {
    pub fn new_mesh(id: i64, name: String, kind: &str) -> Self {
        Self {
            id,
            name,
            kind: ObjectKind::Mesh,
            mesh: Some(mesh::primitive(kind)),
            transform: Transform::default(),
            color: [0.35, 0.68, 0.95],
            metalness: 0.1,
            roughness: 0.6,
            opacity: 1.0,
            intensity: 1.0,
            wireframe: false,
            visible: true,
            locked: false,
            smooth: false,
            collection: "Collection".into(),
        }
    }

    pub fn new_light(id: i64, name: String, kind: ObjectKind) -> Self {
        let color = match kind {
            ObjectKind::Sun => [1.0, 0.96, 0.88],
            ObjectKind::Point => [1.0, 0.85, 0.6],
            ObjectKind::Ambient => [0.55, 0.65, 0.8],
            ObjectKind::Mesh => [1.0, 1.0, 1.0],
        };
        Self {
            id, name, kind, mesh: None,
            transform: Transform::default(),
            color, metalness: 0.0, roughness: 1.0, opacity: 1.0,
            intensity: if kind == ObjectKind::Ambient { 0.4 } else { 1.2 },
            wireframe: false, visible: true, locked: false, smooth: false,
            collection: "Lights".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Keyframe {
    pub frame: i32,
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Tracks {
    pub position: Vec<Keyframe>,
    pub rotation: Vec<Keyframe>,
    pub scale: Vec<Keyframe>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scene {
    pub objects: Vec<Object>,
    pub next_id: i64,
    pub selected: Option<i64>,
    pub mode: Mode,
    pub element: ElementMode,
    pub sel_vertices: Vec<usize>,
    pub sel_edges: Vec<(usize, usize)>,
    pub sel_faces: Vec<usize>,
    pub frame: i32,
    pub end_frame: i32,
    pub playing: bool,
    pub tracks: HashMap<i64, Tracks>,
    pub shading: Shading,
    pub view: ViewPreset,
    pub ortho: bool,
    pub grid: bool,
    pub background: [f32; 3],
    pub undo_stack: Vec<String>,
    pub redo_stack: Vec<String>,
    /// Berubah tiap kali geometri/material berubah (untuk cache GPU di Java).
    pub revision: u64,
}

impl Default for Scene {
    fn default() -> Self { Self::new() }
}

impl Scene {
    pub fn new() -> Self {
        let mut s = Self {
            objects: Vec::new(), next_id: 1, selected: None,
            mode: Mode::Object, element: ElementMode::Face,
            sel_vertices: Vec::new(), sel_edges: Vec::new(), sel_faces: Vec::new(),
            frame: 1, end_frame: 100, playing: false,
            tracks: HashMap::new(),
            shading: Shading::Shaded, view: ViewPreset::Perspective, ortho: false,
            grid: true, background: [0.08, 0.09, 0.12],
            undo_stack: Vec::new(), redo_stack: Vec::new(), revision: 1,
        };
        let cube = s.add_primitive("cube", None, None);
        s.selected = Some(cube);
        s
    }

    pub fn revision(&mut self) -> u64 { self.revision += 1; self.revision }

    fn snapshot(&self) -> String {
        // Jangan simpan stack undo di dalam snapshot (mencegah pertumbuhan tak terbatas).
        let mut clone = self.clone();
        clone.undo_stack.clear();
        clone.redo_stack.clear();
        serde_json::to_string(&clone).unwrap_or_default()
    }

    pub fn push_undo(&mut self) {
        self.undo_stack.push(self.snapshot());
        if self.undo_stack.len() > 60 { self.undo_stack.remove(0); }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> bool {
        let snap = match self.undo_stack.pop() { Some(s) => s, None => return false };
        self.redo_stack.push(self.snapshot());
        self.restore(&snap)
    }

    pub fn redo(&mut self) -> bool {
        let snap = match self.redo_stack.pop() { Some(s) => s, None => return false };
        self.undo_stack.push(self.snapshot());
        self.restore(&snap)
    }

    fn restore(&mut self, snap: &str) -> bool {
        match serde_json::from_str::<Scene>(snap) {
            Ok(mut s) => {
                s.undo_stack = std::mem::take(&mut self.undo_stack);
                s.redo_stack = std::mem::take(&mut self.redo_stack);
                s.revision = self.revision + 1;
                *self = s;
                true
            }
            Err(_) => false,
        }
    }

    pub fn index_of(&self, target: &str) -> Option<usize> {
        let s = target.trim().to_lowercase();
        self.objects.iter().position(|o| {
            o.id.to_string() == s || o.name.to_lowercase() == s || o.name.to_lowercase().contains(&s)
        })
    }

    pub fn selected_object(&self) -> Option<&Object> {
        self.selected.and_then(|id| self.objects.iter().find(|o| o.id == id))
    }

    pub fn selected_object_mut(&mut self) -> Option<&mut Object> {
        let id = self.selected?;
        self.objects.iter_mut().find(|o| o.id == id)
    }

    pub fn add_primitive(&mut self, kind: &str, name: Option<String>, position: Option<Vec3>) -> i64 {
        self.push_undo();
        let count = self.objects.iter().filter(|o| o.kind == ObjectKind::Mesh).count() + 1;
        let label = mesh_label(kind);
        let id = self.next_id;
        self.next_id += 1;
        let mut obj = Object::new_mesh(id, name.unwrap_or_else(|| format!("{} {}", label, count)), kind);
        if let Some(p) = position { obj.transform.position = p; }
        self.objects.push(obj);
        self.selected = Some(id);
        self.revision();
        id
    }

    pub fn add_light(&mut self, kind: ObjectKind) -> i64 {
        self.push_undo();
        let id = self.next_id;
        self.next_id += 1;
        let name = match kind {
            ObjectKind::Sun => "Sun".to_string(),
            ObjectKind::Point => "Point Light".to_string(),
            ObjectKind::Ambient => "Ambient Light".to_string(),
            ObjectKind::Mesh => "Mesh".to_string(),
        };
        self.objects.push(Object::new_light(id, name, kind));
        self.selected = Some(id);
        self.revision();
        id
    }

    pub fn delete(&mut self, target: &str) -> bool {
        let idx = match self.index_of(target) { Some(i) => i, None => return false };
        self.push_undo();
        let id = self.objects[idx].id;
        self.objects.remove(idx);
        self.tracks.remove(&id);
        if self.selected == Some(id) { self.selected = self.objects.last().map(|o| o.id); }
        self.revision();
        true
    }

    pub fn rename(&mut self, target: &str, name: &str) -> bool {
        let idx = match self.index_of(target) { Some(i) => i, None => return false };
        self.push_undo();
        self.objects[idx].name = name.to_string();
        true
    }

    pub fn duplicate(&mut self, target: Option<&str>) -> Option<i64> {
        let idx = match target {
            Some(t) => self.index_of(t),
            None => self.selected.and_then(|id| self.objects.iter().position(|o| o.id == id)),
        }?;
        self.push_undo();
        let mut obj = self.objects[idx].clone();
        let id = self.next_id; self.next_id += 1;
        obj.id = id;
        obj.name = format!("{} copy", obj.name);
        obj.transform.position = obj.transform.position.add(Vec3::new(0.5, 0.0, 0.0));
        self.objects.push(obj);
        self.selected = Some(id);
        self.revision();
        Some(id)
    }

    pub fn mirror(&mut self, target: Option<&str>, axis: char) -> Option<i64> {
        let idx = match target {
            Some(t) => self.index_of(t),
            None => self.selected.and_then(|id| self.objects.iter().position(|o| o.id == id)),
        }?;
        self.push_undo();
        let mut obj = self.objects[idx].clone();
        let id = self.next_id; self.next_id += 1;
        obj.id = id;
        obj.name = format!("{} mirror", obj.name);
        match axis.to_ascii_lowercase() {
            'x' => obj.transform.scale.x *= -1.0,
            'y' => obj.transform.scale.y *= -1.0,
            'z' => obj.transform.scale.z *= -1.0,
            _ => obj.transform.scale.x *= -1.0,
        }
        self.objects.push(obj);
        self.selected = Some(id);
        self.revision();
        Some(id)
    }

    pub fn set_transform(&mut self, target: &str, pos: Option<Vec3>, rot: Option<Vec3>, scale: Option<Vec3>) -> bool {
        let idx = match self.index_of(target) { Some(i) => i, None => return false };
        self.push_undo();
        let t = &mut self.objects[idx].transform;
        if let Some(v) = pos { t.position = v; }
        if let Some(v) = rot { t.rotation = v; }
        if let Some(v) = scale { t.scale = v; }
        true
    }

    pub fn set_material(
        &mut self, target: &str, color: Option<[f32; 3]>, metal: Option<f32>,
        rough: Option<f32>, opacity: Option<f32>, wireframe: Option<bool>, smooth: Option<bool>,
    ) -> bool {
        let idx = match self.index_of(target) { Some(i) => i, None => return false };
        self.push_undo();
        let o = &mut self.objects[idx];
        if let Some(c) = color { o.color = c; }
        if let Some(v) = metal { o.metalness = v.clamp(0.0, 1.0); }
        if let Some(v) = rough { o.roughness = v.clamp(0.0, 1.0); }
        if let Some(v) = opacity { o.opacity = v.clamp(0.05, 1.0); }
        if let Some(v) = wireframe { o.wireframe = v; }
        if let Some(v) = smooth { o.smooth = v; }
        self.revision();
        true
    }

    pub fn set_visible(&mut self, target: &str, visible: bool) -> bool {
        let idx = match self.index_of(target) { Some(i) => i, None => return false };
        self.push_undo();
        self.objects[idx].visible = visible;
        true
    }

    pub fn set_collection(&mut self, target: &str, collection: &str) -> bool {
        let idx = match self.index_of(target) { Some(i) => i, None => return false };
        self.push_undo();
        self.objects[idx].collection = collection.to_string();
        true
    }

    pub fn select(&mut self, target: &str) -> bool {
        match self.index_of(target) {
            Some(i) => { self.selected = Some(self.objects[i].id); true }
            None => false,
        }
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.push_undo();
        self.mode = mode;
        self.sel_vertices.clear();
        self.sel_edges.clear();
        self.sel_faces.clear();
        self.revision();
    }

    pub fn set_element(&mut self, mode: ElementMode) {
        self.element = mode;
        self.sel_vertices.clear();
        self.sel_edges.clear();
        self.sel_faces.clear();
        self.revision();
    }

    /// Seleksi elemen geometri berdasarkan mode saat ini.
    pub fn select_geometry(&mut self, indices: &[usize]) -> usize {
        self.push_undo();
        match self.element {
            ElementMode::Vertex => {
                self.sel_vertices = indices.to_vec();
                self.sel_vertices.len()
            }
            ElementMode::Edge => {
                let edges: Vec<(usize, usize)> = match self.selected_object().and_then(|o| o.mesh.as_ref()) {
                    Some(m) => m.edges(),
                    None => Vec::new(),
                };
                self.sel_edges = indices.iter().filter_map(|&i| edges.get(i).copied()).collect();
                self.sel_edges.len()
            }
            ElementMode::Face => {
                self.sel_faces = indices.to_vec();
                self.sel_faces.len()
            }
        }
    }

    pub fn select_all_geometry(&mut self) -> usize {
        let ids: Vec<usize> = match self.element {
            ElementMode::Vertex => self.selected_object()
                .and_then(|o| o.mesh.as_ref()).map(|m| (0..m.vertices.len()).collect()).unwrap_or_default(),
            ElementMode::Face => self.selected_object()
                .and_then(|o| o.mesh.as_ref()).map(|m| (0..m.faces.len()).collect()).unwrap_or_default(),
            ElementMode::Edge => self.selected_object()
                .and_then(|o| o.mesh.as_ref()).map(|m| (0..m.edges().len()).collect()).unwrap_or_default(),
        };
        self.select_geometry(&ids)
    }

    pub fn clear_selection(&mut self) {
        self.sel_vertices.clear();
        self.sel_edges.clear();
        self.sel_faces.clear();
    }

    /// Transform (G/R/S) pada objek atau elemen yang terseleksi.
    pub fn transform_selection(&mut self, mode: TransformMode, delta: Vec3) -> bool {
        if self.mode == Mode::Object {
            let idx = match self.selected.and_then(|id| self.objects.iter().position(|o| o.id == id)) {
                Some(i) => i, None => return false,
            };
            self.push_undo();
            let t = &mut self.objects[idx].transform;
            match mode {
                TransformMode::Translate => t.position = t.position.add(delta),
                TransformMode::Rotate => t.rotation = t.rotation.add(delta),
                TransformMode::Scale => {
                    t.scale.x = (t.scale.x * (1.0 + delta.x)).max(0.01);
                    t.scale.y = (t.scale.y * (1.0 + delta.y)).max(0.01);
                    t.scale.z = (t.scale.z * (1.0 + delta.z)).max(0.01);
                }
            }
            return true;
        }

        // Edit mode: transform vertex terseleksi relatif terhadap centroid.
        let idx = match self.selected.and_then(|id| self.objects.iter().position(|o| o.id == id)) {
            Some(i) => i, None => return false,
        };
        self.push_undo();
        let verts: Vec<usize> = {
            let mesh = match &self.objects[idx].mesh { Some(m) => m, None => return false };
            if !self.sel_vertices.is_empty() {
                self.sel_vertices.clone()
            } else {
                self.expand_selection_to_vertices(mesh)
            }
        };
        if verts.is_empty() { return false; }
        let mesh = match &mut self.objects[idx].mesh { Some(m) => m, None => return false };
        let mut center = Vec3::ZERO;
        for &i in &verts { center = center.add(mesh.vertices[i]); }
        center = center.mul(1.0 / verts.len() as f32);
        match mode {
            TransformMode::Translate => {
                for &i in &verts { mesh.vertices[i] = mesh.vertices[i].add(delta); }
            }
            TransformMode::Rotate => {
                let q = Quat::from_euler_deg(delta.x, delta.y, delta.z);
                for &i in &verts {
                    let rel = mesh.vertices[i].sub(center);
                    mesh.vertices[i] = center.add(rotate_by_quat(rel, q));
                }
            }
            TransformMode::Scale => {
                for &i in &verts {
                    let rel = mesh.vertices[i].sub(center);
                    mesh.vertices[i] = center.add(Vec3::new(
                        rel.x * (1.0 + delta.x), rel.y * (1.0 + delta.y), rel.z * (1.0 + delta.z),
                    ));
                }
            }
        }
        self.revision();
        true
    }

    fn expand_selection_to_vertices(&self, mesh: &MeshData) -> Vec<usize> {
        let mut set = std::collections::HashSet::new();
        if !self.sel_faces.is_empty() {
            for &fi in &self.sel_faces {
                if let Some(f) = mesh.faces.get(fi) { for &v in f { set.insert(v); } }
            }
        } else if !self.sel_edges.is_empty() {
            // sel_edges menyimpan pasangan vertex (a, b), bukan indeks edge.
            for &(a, b) in &self.sel_edges { set.insert(a); set.insert(b); }
        }
        set.into_iter().collect()
    }

    pub fn extrude_selected(&mut self, distance: f32) -> usize {
        let idx = match self.selected.and_then(|id| self.objects.iter().position(|o| o.id == id)) {
            Some(i) => i, None => return 0,
        };
        self.push_undo();
        let faces = self.sel_faces.clone();
        let n = match &mut self.objects[idx].mesh {
            Some(m) => mesh::ops::extrude(m, &faces, distance),
            None => 0,
        };
        if n > 0 { self.revision(); }
        n
    }

    pub fn inset_selected(&mut self, amount: f32) -> usize {
        let idx = match self.selected.and_then(|id| self.objects.iter().position(|o| o.id == id)) {
            Some(i) => i, None => return 0,
        };
        self.push_undo();
        let faces = self.sel_faces.clone();
        let n = match &mut self.objects[idx].mesh {
            Some(m) => mesh::ops::inset(m, &faces, amount),
            None => 0,
        };
        if n > 0 { self.revision(); }
        n
    }

    pub fn subdivide_selected(&mut self) -> usize {
        let idx = match self.selected.and_then(|id| self.objects.iter().position(|o| o.id == id)) {
            Some(i) => i, None => return 0,
        };
        self.push_undo();
        let n = match &mut self.objects[idx].mesh {
            Some(m) => mesh::ops::subdivide(m),
            None => 0,
        };
        self.clear_selection();
        self.revision();
        n
    }

    pub fn delete_geometry(&mut self) -> usize {
        let idx = match self.selected.and_then(|id| self.objects.iter().position(|o| o.id == id)) {
            Some(i) => i, None => return 0,
        };
        self.push_undo();
        let n = {
            let m = match &mut self.objects[idx].mesh { Some(m) => m, None => return 0 };
            match self.element {
                ElementMode::Vertex => mesh::ops::delete_vertices(m, &self.sel_vertices),
                ElementMode::Face => mesh::ops::delete_faces(m, &self.sel_faces),
                ElementMode::Edge => {
                    let mut verts = Vec::new();
                    for &(a, b) in &self.sel_edges { verts.push(a); verts.push(b); }
                    mesh::ops::delete_vertices(m, &verts)
                }
            }
        };
        self.clear_selection();
        self.revision();
        n
    }

    pub fn weld_selected(&mut self) -> usize {
        let idx = match self.selected.and_then(|id| self.objects.iter().position(|o| o.id == id)) {
            Some(i) => i, None => return 0,
        };
        self.push_undo();
        let n = match &mut self.objects[idx].mesh {
            Some(m) => mesh::ops::weld(m, 1e-4),
            None => 0,
        };
        self.clear_selection();
        self.revision();
        n
    }

    // ---- Animasi ----

    pub fn insert_keyframe(&mut self, target: Option<&str>, frame: Option<i32>) -> bool {
        let idx = match target {
            Some(t) => match self.index_of(t) { Some(i) => i, None => return false },
            None => match self.selected.and_then(|id| self.objects.iter().position(|o| o.id == id)) {
                Some(i) => i, None => return false,
            },
        };
        let f = frame.unwrap_or(self.frame);
        self.push_undo();
        let o = &self.objects[idx];
        let kf = Keyframe {
            frame: f,
            position: o.transform.position,
            rotation: Quat::from_euler_deg(o.transform.rotation.x, o.transform.rotation.y, o.transform.rotation.z),
            scale: o.transform.scale,
        };
        let tracks = self.tracks.entry(o.id).or_insert_with(Tracks::default);
        upsert_key(&mut tracks.position, kf.clone());
        upsert_key(&mut tracks.rotation, kf.clone());
        upsert_key(&mut tracks.scale, kf);
        true
    }

    pub fn delete_keyframe(&mut self, target: Option<&str>, frame: Option<i32>) -> bool {
        let id = match target {
            Some(t) => match self.index_of(t).map(|i| self.objects[i].id) { Some(id) => id, None => return false },
            None => match self.selected { Some(id) => id, None => return false },
        };
        let f = frame.unwrap_or(self.frame);
        self.push_undo();
        if let Some(t) = self.tracks.get_mut(&id) {
            t.position.retain(|k| k.frame != f);
            t.rotation.retain(|k| k.frame != f);
            t.scale.retain(|k| k.frame != f);
            return true;
        }
        false
    }

    /// Terapkan interpolasi keyframe pada frame tertentu (tanpa mengubah keyframe).
    pub fn evaluate(&mut self, frame: i32) {
        self.frame = frame;
        let ids: Vec<i64> = self.tracks.keys().copied().collect();
        for id in ids {
            let tracks = match self.tracks.get(&id) { Some(t) => t.clone(), None => continue };
            let obj_idx = match self.objects.iter().position(|o| o.id == id) { Some(i) => i, None => continue };
            let o = &mut self.objects[obj_idx];
            if let Some(v) = sample(&tracks.position, frame, |k| k.position, |a, b, t| a.lerp(b, t)) {
                o.transform.position = v;
            }
            if let Some(v) = sample(&tracks.rotation, frame, |k| k.rotation, |a, b, t| a.slerp(b, t)) {
                o.transform.rotation = Vec3::from_array(v.to_euler_deg());
            }
            if let Some(v) = sample(&tracks.scale, frame, |k| k.scale, |a, b, t| a.lerp(b, t)) {
                o.transform.scale = v;
            }
        }
    }

    pub fn set_frame(&mut self, frame: i32) {
        let f = frame.max(0).min(self.end_frame);
        self.evaluate(f);
    }

    // ---- Ekspor / impor ----

    pub fn to_json(&self) -> String { self.snapshot() }

    pub fn load_json(&mut self, text: &str) -> Result<usize, String> {
        let mut s: Scene = serde_json::from_str(text).map_err(|e| e.to_string())?;
        s.push_undo();
        s.undo_stack = std::mem::take(&mut self.undo_stack);
        s.redo_stack.clear();
        s.revision = self.revision + 1;
        *self = s;
        Ok(self.objects.len())
    }

    pub fn clear(&mut self) {
        self.push_undo();
        self.objects.clear();
        self.tracks.clear();
        self.selected = None;
        self.clear_selection();
        self.revision();
    }

    pub fn export_obj(&self) -> String {
        let mut out = String::from("# APK3D export\n");
        let mut v_off: u32 = 0;
        for o in &self.objects {
            if o.kind != ObjectKind::Mesh { continue; }
            let m = match &o.mesh { Some(m) => m, None => continue };
            let g = transform_geometry(m, &o.transform, o.smooth);
            out.push_str(&format!("o {}\n", o.name.replace(' ', "_")));
            for chunk in g.positions.chunks(3) {
                out.push_str(&format!("v {:.5} {:.5} {:.5}\n", chunk[0], chunk[1], chunk[2]));
            }
            for chunk in g.normals.chunks(3) {
                out.push_str(&format!("vn {:.5} {:.5} {:.5}\n", chunk[0], chunk[1], chunk[2]));
            }
            for chunk in g.indices.chunks(3) {
                let a = chunk[0] + v_off + 1;
                let b = chunk[1] + v_off + 1;
                let c = chunk[2] + v_off + 1;
                out.push_str(&format!("f {}//{} {}//{} {}//{}\n", a, a, b, b, c, c));
            }
            v_off += (g.positions.len() / 3) as u32;
        }
        out
    }

    pub fn geometry_of(&self, id: i64, smooth: Option<bool>) -> Option<GeometryData> {
        let o = self.objects.iter().find(|o| o.id == id)?;
        if o.kind != ObjectKind::Mesh { return None; }
        let m = o.mesh.as_ref()?;
        Some(transform_geometry(m, &o.transform, smooth.unwrap_or(o.smooth)))
    }
}

fn mesh_label(kind: &str) -> &'static str {
    match kind.to_lowercase().as_str() {
        "cube" | "box" | "kubus" => "Cube",
        "sphere" | "ball" | "bola" => "Sphere",
        "cylinder" | "silinder" => "Cylinder",
        "plane" | "bidang" => "Plane",
        "pyramid" | "piramida" => "Pyramid",
        "cone" | "kerucut" => "Cone",
        "torus" => "Torus",
        _ => "Mesh",
    }
}

fn upsert_key(list: &mut Vec<Keyframe>, kf: Keyframe) {
    if let Some(k) = list.iter_mut().find(|k| k.frame == kf.frame) { *k = kf; }
    else { list.push(kf); list.sort_by_key(|k| k.frame); }
}

fn sample<T: Copy, F: Fn(&Keyframe) -> T, L: Fn(T, T, f32) -> T>(
    list: &[Keyframe], frame: i32, get: F, lerp: L,
) -> Option<T> {
    if list.is_empty() { return None; }
    if list.len() == 1 { return Some(get(&list[0])); }
    if frame <= list[0].frame { return Some(get(&list[0])); }
    if frame >= list[list.len() - 1].frame { return Some(get(&list[list.len() - 1])); }
    for i in 0..list.len() - 1 {
        let a = &list[i]; let b = &list[i + 1];
        if frame >= a.frame && frame <= b.frame {
            let t = (frame - a.frame) as f32 / (b.frame - a.frame) as f32;
            return Some(lerp(get(a), get(b), t));
        }
    }
    None
}

pub fn rotate_by_quat(v: Vec3, q: Quat) -> Vec3 {
    // v' = v + 2*cross(q.xyz, cross(q.xyz, v) + q.w*v)
    let u = Vec3::new(q.x, q.y, q.z);
    let t = u.cross(v).mul(2.0);
    v.add(t.mul(q.w)).add(u.cross(t))
}

/// Transformasi geometri lokal ke world + normal (di) untuk dirender / diekspor.
pub fn transform_geometry(mesh: &MeshData, t: &Transform, smooth: bool) -> GeometryData {
    let mut g = mesh.to_geometry(smooth);
    let q = Quat::from_euler_deg(t.rotation.x, t.rotation.y, t.rotation.z);
    for chunk in g.positions.chunks_exact_mut(3) {
        let p = Vec3::new(chunk[0], chunk[1], chunk[2]);
        let p = Vec3::new(p.x * t.scale.x, p.y * t.scale.y, p.z * t.scale.z);
        let p = rotate_by_quat(p, q).add(t.position);
        chunk[0] = p.x; chunk[1] = p.y; chunk[2] = p.z;
    }
    for chunk in g.normals.chunks_exact_mut(3) {
        let n = Vec3::new(chunk[0], chunk[1], chunk[2]);
        let n = Vec3::new(n.x / t.scale.x, n.y / t.scale.y, n.z / t.scale.z);
        let n = rotate_by_quat(n.normalize(), q);
        chunk[0] = n.x; chunk[1] = n.y; chunk[2] = n.z;
    }
    g
}
