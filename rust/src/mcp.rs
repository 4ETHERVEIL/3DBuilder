//! mcp.rs — mesin MCP (JSON-RPC 2.0) yang di-host di dalam aplikasi.
use crate::math::Vec3;
use crate::scene::{ElementMode, Mode, ObjectKind, Scene, Shading, TransformMode, ViewPreset};
use serde_json::{json, Value};

pub fn server_info() -> Value {
    json!({ "name": "apk3d-engine", "version": "1.0.0" })
}

pub fn tool_defs() -> Value {
    json!([
      {"name":"get_scene","description":"Ringkasan scene, objek, mode, frame, dan seleksi saat ini.","inputSchema":{"type":"object","properties":{}}},
      {"name":"get_object","description":"Detail lengkap satu objek.","inputSchema":{"type":"object","properties":{"target":{"type":"string","description":"id atau nama objek"}},"required":["target"]}},
      {"name":"add_primitive","description":"Tambah objek primitif (cube/sphere/cylinder/plane/pyramid/cone/torus).","inputSchema":{"type":"object","properties":{"type":{"type":"string"},"name":{"type":"string"},"position":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3}},"required":["type"]}},
      {"name":"delete_object","description":"Hapus objek.","inputSchema":{"type":"object","properties":{"target":{"type":"string"}},"required":["target"]}},
      {"name":"rename_object","description":"Ganti nama objek.","inputSchema":{"type":"object","properties":{"target":{"type":"string"},"name":{"type":"string"}},"required":["target","name"]}},
      {"name":"set_visible","description":"Tampilkan/sembunyikan objek.","inputSchema":{"type":"object","properties":{"target":{"type":"string"},"visible":{"type":"boolean"}},"required":["target","visible"]}},
      {"name":"set_collection","description":"Pindahkan objek ke collection.","inputSchema":{"type":"object","properties":{"target":{"type":"string"},"collection":{"type":"string"}},"required":["target","collection"]}},
      {"name":"duplicate_object","description":"Duplikat objek terseleksi.","inputSchema":{"type":"object","properties":{"target":{"type":"string"}}}},
      {"name":"mirror_object","description":"Mirror objek pada sumbu x/y/z.","inputSchema":{"type":"object","properties":{"target":{"type":"string"},"axis":{"type":"string"}}}},
      {"name":"select_object","description":"Pilih objek aktif.","inputSchema":{"type":"object","properties":{"target":{"type":"string"}},"required":["target"]}},
      {"name":"set_transform","description":"Set posisi/rotasi/skala absolut objek.","inputSchema":{"type":"object","properties":{"target":{"type":"string"},"position":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3},"rotation":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3},"scale":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3}},"required":["target"]}},
      {"name":"transform_selection","description":"Geser/putar/skala objek atau geometri terseleksi (shortcut G/R/S).","inputSchema":{"type":"object","properties":{"mode":{"type":"string","enum":["translate","rotate","scale"]},"delta":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3},"axis":{"type":"string","enum":["x","y","z"]}},"required":["mode","delta"]}},
      {"name":"set_material","description":"Ubah warna/material objek.","inputSchema":{"type":"object","properties":{"target":{"type":"string"},"color":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3},"metalness":{"type":"number"},"roughness":{"type":"number"},"opacity":{"type":"number"},"wireframe":{"type":"boolean"},"smooth":{"type":"boolean"}},"required":["target"]}},
      {"name":"add_light","description":"Tambah cahaya sun/point/ambient.","inputSchema":{"type":"object","properties":{"kind":{"type":"string","enum":["sun","point","ambient"]}},"required":["kind"]}},
      {"name":"set_light","description":"Ubah intensitas warna cahaya.","inputSchema":{"type":"object","properties":{"target":{"type":"string"},"intensity":{"type":"number"},"color":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3}},"required":["target"]}},
      {"name":"set_edit_mode","description":"Masuk/keluar Edit Mode (Tab).","inputSchema":{"type":"object","properties":{"enabled":{"type":"boolean"}},"required":["enabled"]}},
      {"name":"set_element_mode","description":"Pilih mode elemen vertex/edge/face (1/2/3 saat Edit Mode).","inputSchema":{"type":"object","properties":{"mode":{"type":"string","enum":["vertex","edge","face"]}},"required":["mode"]}},
      {"name":"select_geometry","description":"Pilih indeks vertex/edge/face pada objek aktif.","inputSchema":{"type":"object","properties":{"indices":{"type":"array","items":{"type":"integer"}}},"required":["indices"]}},
      {"name":"select_all_geometry","description":"Pilih semua elemen geometri (A).","inputSchema":{"type":"object","properties":{}}},
      {"name":"clear_selection","description":"Kosongkan seleksi geometri (Alt+A).","inputSchema":{"type":"object","properties":{}}},
      {"name":"extrude_faces","description":"Extrude face terseleksi (E).","inputSchema":{"type":"object","properties":{"distance":{"type":"number"}}}},
      {"name":"inset_faces","description":"Inset face terseleksi (I).","inputSchema":{"type":"object","properties":{"amount":{"type":"number"}}}},
      {"name":"subdivide","description":"Subdivide mesh aktif.","inputSchema":{"type":"object","properties":{}}},
      {"name":"delete_geometry","description":"Hapus vertex/edge/face terseleksi (X/Delete).","inputSchema":{"type":"object","properties":{}}},
      {"name":"weld_geometry","description":"Weld vertex yang bertumpukan.","inputSchema":{"type":"object","properties":{}}},
      {"name":"set_view","description":"Ubah preset kamera front/back/left/right/top/bottom/perspective.","inputSchema":{"type":"object","properties":{"preset":{"type":"string","enum":["front","back","left","right","top","bottom","perspective"]},"ortho":{"type":"boolean"}},"required":["preset"]}},
      {"name":"set_shading","description":"Ubah mode shading solid/shaded/wireframe/material.","inputSchema":{"type":"object","properties":{"mode":{"type":"string","enum":["solid","shaded","wireframe","material"]}},"required":["mode"]}},
      {"name":"set_grid","description":"Tampilkan/sembunyikan grid.","inputSchema":{"type":"object","properties":{"visible":{"type":"boolean"}},"required":["visible"]}},
      {"name":"set_background","description":"Ubah warna latar viewport.","inputSchema":{"type":"object","properties":{"color":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3}},"required":["color"]}},
      {"name":"set_frame","description":"Pindah frame timeline.","inputSchema":{"type":"object","properties":{"frame":{"type":"integer"}},"required":["frame"]}},
      {"name":"set_end_frame","description":"Set panjang animasi.","inputSchema":{"type":"object","properties":{"frame":{"type":"integer"}},"required":["frame"]}},
      {"name":"insert_keyframe","description":"Simpan keyframe transformasi di frame saat ini (I).","inputSchema":{"type":"object","properties":{"target":{"type":"string"},"frame":{"type":"integer"}}}},
      {"name":"delete_keyframe","description":"Hapus keyframe di frame saat ini.","inputSchema":{"type":"object","properties":{"target":{"type":"string"},"frame":{"type":"integer"}}}},
      {"name":"play_animation","description":"Putar animasi.","inputSchema":{"type":"object","properties":{"playing":{"type":"boolean"}}}},
      {"name":"undo","description":"Undo aksi terakhir (Ctrl+Z).","inputSchema":{"type":"object","properties":{}}},
      {"name":"redo","description":"Redo (Ctrl+Shift+Z).","inputSchema":{"type":"object","properties":{}}},
      {"name":"export_obj","description":"Ekspor scene ke format OBJ (teks).","inputSchema":{"type":"object","properties":{}}},
      {"name":"export_scene","description":"Ekspor scene ke JSON proyek.","inputSchema":{"type":"object","properties":{}}},
      {"name":"load_scene","description":"Muat scene dari JSON proyek.","inputSchema":{"type":"object","properties":{"json":{"type":"string"}},"required":["json"]}},
      {"name":"clear_scene","description":"Hapus semua objek.","inputSchema":{"type":"object","properties":{}}},
      {"name":"ping","description":"Cek koneksi.","inputSchema":{"type":"object","properties":{}}}
    ])
}

fn text(value: impl Into<String>) -> Value {
    json!({ "content": [{"type": "text", "text": value.into()}] })
}
fn fail(msg: impl Into<String>) -> Value {
    json!({ "content": [{"type": "text", "text": msg.into()}], "isError": true })
}

fn val_str(v: &Value, k: &str) -> Option<String> {
    v.get(k).and_then(Value::as_str).map(str::to_string)
}

/// Target objek bisa berupa nama (string) maupun id (angka).
fn val_target(v: &Value, k: &str) -> Option<String> {
    if let Some(s) = v.get(k).and_then(Value::as_str) { return Some(s.to_string()); }
    if let Some(n) = v.get(k).and_then(Value::as_i64) { return Some(n.to_string()); }
    None
}
fn val_f32(v: &Value, k: &str) -> Option<f32> {
    v.get(k).and_then(Value::as_f64).map(|x| x as f32)
}
fn val_i32(v: &Value, k: &str) -> Option<i32> {
    v.get(k).and_then(Value::as_i64).map(|x| x as i32)
}
fn val_bool(v: &Value, k: &str) -> Option<bool> {
    v.get(k).and_then(Value::as_bool)
}
fn val_vec3(v: &Value, k: &str) -> Option<Vec3> {
    let a = v.get(k)?.as_array()?;
    if a.len() < 3 { return None; }
    Some(Vec3::new(a[0].as_f64()? as f32, a[1].as_f64()? as f32, a[2].as_f64()? as f32))
}
fn val_color(v: &Value, k: &str) -> Option<[f32; 3]> {
    let a = v.get(k)?.as_array()?;
    if a.len() < 3 { return None; }
    Some([a[0].as_f64()? as f32, a[1].as_f64()? as f32, a[2].as_f64()? as f32])
}

pub fn call(scene: &mut Scene, name: &str, a: &Value) -> Value {
    match name {
        "ping" => text("pong"),

        "get_scene" => {
            let objects: Vec<Value> = scene.objects.iter().map(|o| json!({
                "id": o.id,
                "name": o.name,
                "type": format!("{:?}", o.kind).to_lowercase(),
                "visible": o.visible,
                "collection": o.collection,
                "position": o.transform.position.to_array(),
                "rotation": o.transform.rotation.to_array(),
                "scale": o.transform.scale.to_array(),
                "color": o.color,
                "metalness": o.metalness,
                "roughness": o.roughness,
                "vertices": o.mesh.as_ref().map(|m| m.vertices.len()).unwrap_or(0),
                "faces": o.mesh.as_ref().map(|m| m.faces.len()).unwrap_or(0)
            })).collect();
            text(json!({
                "objects": objects,
                "selected": scene.selected,
                "mode": format!("{:?}", scene.mode).to_lowercase(),
                "element": format!("{:?}", scene.element).to_lowercase(),
                "selected_vertices": scene.sel_vertices.len(),
                "selected_edges": scene.sel_edges.len(),
                "selected_faces": scene.sel_faces.len(),
                "frame": scene.frame,
                "end_frame": scene.end_frame,
                "shading": format!("{:?}", scene.shading).to_lowercase(),
                "view": format!("{:?}", scene.view).to_lowercase(),
                "revision": scene.revision
            }).to_string())
        }

        "get_object" => {
            let target = val_target(a, "target").unwrap_or_default();
            match scene.index_of(&target) {
                Some(i) => {
                    let o = &scene.objects[i];
                    let extra = o.mesh.as_ref().map(|m| json!({
                        "vertex_count": m.vertices.len(),
                        "face_count": m.faces.len(),
                        "edge_count": m.edges().len(),
                        "vertices": m.vertices.iter().map(|v| v.to_array()).collect::<Vec<_>>(),
                        "faces": m.faces
                    }));
                    text(json!({
                        "id": o.id, "name": o.name,
                        "type": format!("{:?}", o.kind).to_lowercase(),
                        "transform": {
                            "position": o.transform.position.to_array(),
                            "rotation": o.transform.rotation.to_array(),
                            "scale": o.transform.scale.to_array()
                        },
                        "material": {
                            "color": o.color, "metalness": o.metalness,
                            "roughness": o.roughness, "opacity": o.opacity,
                            "wireframe": o.wireframe, "smooth": o.smooth
                        },
                        "mesh": extra,
                        "keyframes": scene.tracks.get(&o.id)
                    }).to_string())
                }
                None => fail("Objek tidak ditemukan: ".to_string() + &target),
            }
        }

        "add_primitive" => {
            let kind = val_str(a, "type").unwrap_or_else(|| "cube".into());
            let name = val_str(a, "name");
            let pos = val_vec3(a, "position");
            let id = scene.add_primitive(&kind, name, pos);
            text(format!("Ditambahkan objek #{} ({})", id, kind))
        }

        "delete_object" => {
            let t = val_target(a, "target").unwrap_or_default();
            if scene.delete(&t) { text("Objek dihapus") } else { fail("Objek tidak ditemukan") }
        }

        "rename_object" => {
            let t = val_target(a, "target").unwrap_or_default();
            let n = val_str(a, "name").unwrap_or_default();
            if scene.rename(&t, &n) { text("Nama diperbarui") } else { fail("Objek tidak ditemukan") }
        }

        "set_visible" => {
            let t = val_target(a, "target").unwrap_or_default();
            let v = val_bool(a, "visible").unwrap_or(true);
            if scene.set_visible(&t, v) { text("Visibilitas diperbarui") }
            else { fail("Objek tidak ditemukan") }
        }

        "set_collection" => {
            let t = val_target(a, "target").unwrap_or_default();
            let c = val_str(a, "collection").unwrap_or_else(|| "Collection".into());
            if scene.set_collection(&t, &c) { text("Collection diperbarui") }
            else { fail("Objek tidak ditemukan") }
        }

        "duplicate_object" => match scene.duplicate(val_target(a, "target").as_deref()) {
            Some(id) => text(format!("Duplikat dibuat: #{}", id)),
            None => fail("Tidak ada objek untuk diduplikat"),
        },

        "mirror_object" => {
            let axis = val_str(a, "axis").unwrap_or_else(|| "x".into());
            match scene.mirror(val_target(a, "target").as_deref(), axis.chars().next().unwrap_or('x')) {
                Some(id) => text(format!("Mirror dibuat: #{}", id)),
                None => fail("Tidak ada objek untuk di-mirror"),
            }
        }

        "select_object" => {
            let t = val_target(a, "target").unwrap_or_default();
            if scene.select(&t) { text("Objek dipilih") } else { fail("Objek tidak ditemukan") }
        }

        "set_transform" => {
            let t = val_target(a, "target").unwrap_or_default();
            if scene.set_transform(&t, val_vec3(a, "position"), val_vec3(a, "rotation"), val_vec3(a, "scale")) {
                text("Transform diperbarui")
            } else { fail("Objek tidak ditemukan") }
        }

        "transform_selection" => {
            let mode = match val_str(a, "mode").unwrap_or_default().as_str() {
                "rotate" => TransformMode::Rotate,
                "scale" => TransformMode::Scale,
                _ => TransformMode::Translate,
            };
            let mut d = val_vec3(a, "delta").unwrap_or(Vec3::ZERO);
            if let Some(axis) = val_str(a, "axis") {
                d = match axis.as_str() {
                    "x" => Vec3::new(d.x, 0.0, 0.0),
                    "y" => Vec3::new(0.0, d.y, 0.0),
                    "z" => Vec3::new(0.0, 0.0, d.z),
                    _ => d,
                };
            }
            if scene.transform_selection(mode, d) { text("Transform diterapkan") }
            else { fail("Tidak ada seleksi yang bisa ditransform") }
        }

        "set_material" => {
            let t = val_target(a, "target").unwrap_or_default();
            if scene.set_material(&t, val_color(a, "color"), val_f32(a, "metalness"),
                val_f32(a, "roughness"), val_f32(a, "opacity"),
                val_bool(a, "wireframe"), val_bool(a, "smooth")) {
                text("Material diperbarui")
            } else { fail("Objek tidak ditemukan") }
        }

        "add_light" => {
            let kind = match val_str(a, "kind").unwrap_or_default().as_str() {
                "point" => ObjectKind::Point,
                "ambient" => ObjectKind::Ambient,
                _ => ObjectKind::Sun,
            };
            let id = scene.add_light(kind);
            text(format!("Cahaya ditambahkan: #{}", id))
        }

        "set_light" => {
            let t = val_target(a, "target").unwrap_or_default();
            let idx = match scene.index_of(&t) { Some(i) => i, None => return fail("Objek tidak ditemukan") };
            scene.push_undo();
            if let Some(v) = val_f32(a, "intensity") { scene.objects[idx].intensity = v.max(0.0); }
            if let Some(c) = val_color(a, "color") { scene.objects[idx].color = c; }
            text("Cahaya diperbarui")
        }

        "set_edit_mode" => {
            let on = val_bool(a, "enabled").unwrap_or(true);
            scene.set_mode(if on { Mode::Edit } else { Mode::Object });
            text(if on { "Edit Mode aktif" } else { "Object Mode aktif" })
        }

        "set_element_mode" => {
            let m = match val_str(a, "mode").unwrap_or_default().as_str() {
                "vertex" => ElementMode::Vertex,
                "edge" => ElementMode::Edge,
                _ => ElementMode::Face,
            };
            scene.set_element(m);
            text("Mode elemen diperbarui")
        }

        "select_geometry" => {
            let idx: Vec<usize> = a.get("indices").and_then(Value::as_array)
                .map(|v| v.iter().filter_map(|x| x.as_u64().map(|n| n as usize)).collect())
                .unwrap_or_default();
            let n = scene.select_geometry(&idx);
            text(format!("{} elemen dipilih", n))
        }

        "select_all_geometry" => text(format!("{} elemen dipilih", scene.select_all_geometry())),

        "clear_selection" => { scene.clear_selection(); text("Seleksi dikosongkan") }

        "extrude_faces" => {
            let d = val_f32(a, "distance").unwrap_or(0.2);
            let n = scene.extrude_selected(d);
            if n > 0 { text(format!("{} face di-extrude", n)) } else { fail("Tidak ada face terseleksi (Edit Mode / Face)") }
        }

        "inset_faces" => {
            let amount = val_f32(a, "amount").unwrap_or(0.2);
            let n = scene.inset_selected(amount);
            if n > 0 { text(format!("{} face di-inset", n)) } else { fail("Tidak ada face terseleksi") }
        }

        "subdivide" => {
            let n = scene.subdivide_selected();
            if n > 0 { text(format!("{} face disubdivide", n)) } else { fail("Tidak ada mesh aktif") }
        }

        "delete_geometry" => {
            let n = scene.delete_geometry();
            if n > 0 { text(format!("{} elemen dihapus", n)) } else { fail("Tidak ada geometri terseleksi") }
        }

        "weld_geometry" => {
            let n = scene.weld_selected();
            text(format!("{} vertex di-weld", n))
        }

        "set_view" => {
            let p = match val_str(a, "preset").unwrap_or_default().as_str() {
                "front" => ViewPreset::Front, "back" => ViewPreset::Back,
                "left" => ViewPreset::Left, "right" => ViewPreset::Right,
                "top" => ViewPreset::Top, "bottom" => ViewPreset::Bottom,
                _ => ViewPreset::Perspective,
            };
            scene.view = p;
            if let Some(o) = val_bool(a, "ortho") { scene.ortho = o; }
            text("View diperbarui")
        }

        "set_shading" => {
            scene.shading = match val_str(a, "mode").unwrap_or_default().as_str() {
                "solid" => Shading::Solid,
                "wireframe" => Shading::Wireframe,
                "material" => Shading::Material,
                _ => Shading::Shaded,
            };
            scene.revision();
            text("Shading diperbarui")
        }

        "set_grid" => {
            scene.grid = val_bool(a, "visible").unwrap_or(true);
            text("Grid diperbarui")
        }

        "set_background" => {
            if let Some(c) = val_color(a, "color") { scene.background = c; }
            text("Latar diperbarui")
        }

        "set_frame" => {
            let f = val_i32(a, "frame").unwrap_or(scene.frame);
            scene.set_frame(f);
            text(format!("Frame {}", scene.frame))
        }

        "set_end_frame" => {
            let f = val_i32(a, "frame").unwrap_or(100).max(1);
            scene.push_undo();
            scene.end_frame = f;
            if scene.frame > f { scene.frame = f; }
            text(format!("End frame {}", f))
        }

        "insert_keyframe" => {
            if scene.insert_keyframe(val_target(a, "target").as_deref(), val_i32(a, "frame")) {
                text("Keyframe disimpan")
            } else { fail("Tidak ada objek untuk di-keyframe") }
        }

        "delete_keyframe" => {
            if scene.delete_keyframe(val_target(a, "target").as_deref(), val_i32(a, "frame")) {
                text("Keyframe dihapus")
            } else { fail("Keyframe tidak ditemukan") }
        }

        "play_animation" => {
            scene.playing = val_bool(a, "playing").unwrap_or(!scene.playing);
            text(if scene.playing { "Animasi diputar" } else { "Animasi dijeda" })
        }

        "undo" => if scene.undo() { text("Undo") } else { fail("Tidak ada riwayat undo") },
        "redo" => if scene.redo() { text("Redo") } else { fail("Tidak ada riwayat redo") },

        "export_obj" => text(scene.export_obj()),
        "export_scene" => text(scene.to_json()),

        "load_scene" => {
            let j = val_str(a, "json").unwrap_or_default();
            match scene.load_json(&j) {
                Ok(n) => text(format!("Scene dimuat: {} objek", n)),
                Err(e) => fail("Gagal memuat scene: ".to_string() + &e),
            }
        }

        "clear_scene" => { scene.clear(); text("Scene dikosongkan") }

        _ => fail("Tool tidak dikenal: ".to_string() + name),
    }
}

/// Tangani request JSON-RPC 2.0 penuh. Mengembalikan string response JSON
/// (atau string kosong untuk notifikasi).
pub fn dispatch(scene: &mut Scene, request: &str) -> String {
    let req: Value = match serde_json::from_str(request) {
        Ok(v) => v,
        Err(e) => {
            return json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":e.to_string()}}).to_string();
        }
    };
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");

    let result = match method {
        "initialize" => json!({
            "protocolVersion": "2024-11-05",
            "capabilities": { "tools": { "listChanged": false } },
            "serverInfo": server_info()
        }),
        "notifications/initialized" | "notifications/cancelled" => return String::new(),
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tool_defs() }),
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or(json!({}));
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            call(scene, name, &args)
        }
        "resources/list" => json!({ "resources": [] }),
        "prompts/list" => json!({ "prompts": [] }),
        _ => {
            return json!({
                "jsonrpc": "2.0", "id": id,
                "error": { "code": -32601, "message": "Method not found" }
            }).to_string();
        }
    };

    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}
