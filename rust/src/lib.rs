#![recursion_limit = "256"]

//! apk3d-engine — library Rust yang dipanggil dari UI Java lewat JNI.
//! Seluruh operasi masuk lewat satu gerbang JSON-RPC (nativeCall),
//! sehingga UI, shortcut keyboard, dan MCP server eksternal memakai jalur yang sama.

mod math;
mod mcp;
mod mesh;
mod scene;

use jni::objects::{JClass, JString};
use jni::sys::{jint, jlong, jstring};
use jni::JNIEnv;
use scene::Scene;
use serde_json::json;
use std::sync::{Mutex, OnceLock};

static ENGINE: OnceLock<Mutex<Scene>> = OnceLock::new();

fn engine() -> &'static Mutex<Scene> {
    ENGINE.get_or_init(|| Mutex::new(Scene::new()))
}

fn ret(env: &JNIEnv, value: String) -> jstring {
    match env.new_string(value) {
        Ok(s) => s.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

fn input(env: &mut JNIEnv, s: jstring) -> String {
    if s.is_null() { return String::new(); }
    match unsafe { JString::from_raw(s) } {
        j => match env.get_string(&j) {
            Ok(v) => v.into(),
            Err(_) => String::new(),
        },
    }
}

fn tool_text(scene: &mut Scene, name: &str, args: serde_json::Value) -> String {
    let v = mcp::call(scene, name, &args);
    v.get("content").and_then(|c| c.get(0))
        .and_then(|c| c.get("text")).and_then(|t| t.as_str())
        .unwrap_or("").to_string()
}

#[no_mangle]
pub extern "system" fn Java_com_example_apk3d_Engine_nativeInit(
    env: JNIEnv, _class: JClass,
) -> jstring {
    let scene = engine().lock().unwrap();
    let tools: i64 = mcp::tool_defs().as_array().map(|a| a.len() as i64).unwrap_or(0);
    let out = json!({
        "ok": true,
        "engine": "apk3d-engine",
        "version": "1.0.0",
        "tools": tools,
        "objects": scene.objects.len(),
        "revision": scene.revision
    }).to_string();
    drop(scene);
    ret(&env, out)
}

/// Gerbang utama: terima request JSON-RPC 2.0, kembalikan response JSON.
#[no_mangle]
pub extern "system" fn Java_com_example_apk3d_Engine_nativeCall(
    mut env: JNIEnv, _class: JClass, request: jstring,
) -> jstring {
    let req = input(&mut env, request);
    let mut scene = engine().lock().unwrap();
    let out = mcp::dispatch(&mut scene, &req);
    drop(scene);
    ret(&env, out)
}

/// Ringkasan scene untuk outliner & UI (JSON).
#[no_mangle]
pub extern "system" fn Java_com_example_apk3d_Engine_nativeSceneJson(
    env: JNIEnv, _class: JClass,
) -> jstring {
    let mut scene = engine().lock().unwrap();
    let out = tool_text(&mut scene, "get_scene", json!({}));
    drop(scene);
    ret(&env, out)
}

/// Scene lengkap untuk disimpan ke file / dibagikan ke AI (JSON).
#[no_mangle]
pub extern "system" fn Java_com_example_apk3d_Engine_nativeSceneFull(
    env: JNIEnv, _class: JClass,
) -> jstring {
    let scene = engine().lock().unwrap();
    let out = scene.to_json();
    drop(scene);
    ret(&env, out)
}

/// Geometri dunia (sudah_iterasi & transformasi) untuk di-upload ke GPU.
/// Kembalikan JSON: {"positions":[...],"normals":[...],"indices":[...]}
#[no_mangle]
pub extern "system" fn Java_com_example_apk3d_Engine_nativeGeometry(
    env: JNIEnv, _class: JClass, id: jint,
) -> jstring {
    let scene = engine().lock().unwrap();
    let g = scene.geometry_of(id as i64, None);
    let out = match g {
        Some(g) => json!({
            "positions": g.positions,
            "normals": g.normals,
            "indices": g.indices
        }).to_string(),
        None => json!({ "positions": [], "normals": [], "indices": [] }).to_string(),
    };
    drop(scene);
    ret(&env, out)
}

/// Data material objek (JSON) untuk renderer.
#[no_mangle]
pub extern "system" fn Java_com_example_apk3d_Engine_nativeMaterial(
    env: JNIEnv, _class: JClass, id: jint,
) -> jstring {
    let scene = engine().lock().unwrap();
    let out = match scene.objects.iter().find(|o| o.id == id as i64) {
        Some(o) => json!({
            "color": o.color,
            "metalness": o.metalness,
            "roughness": o.roughness,
            "opacity": o.opacity,
            "wireframe": o.wireframe,
            "visible": o.visible,
            "smooth": o.smooth,
            "kind": format!("{:?}", o.kind).to_lowercase(),
            "intensity": o.intensity
        }).to_string(),
        None => json!({}).to_string(),
    };
    drop(scene);
    ret(&env, out)
}

/// Keadaan viewport (shading, view, grid, warna latar, frame) untuk renderer.
#[no_mangle]
pub extern "system" fn Java_com_example_apk3d_Engine_nativeViewState(
    env: JNIEnv, _class: JClass,
) -> jstring {
    let scene = engine().lock().unwrap();
    let out = json!({
        "shading": format!("{:?}", scene.shading).to_lowercase(),
        "view": format!("{:?}", scene.view).to_lowercase(),
        "ortho": scene.ortho,
        "grid": scene.grid,
        "background": scene.background,
        "mode": format!("{:?}", scene.mode).to_lowercase(),
        "element": format!("{:?}", scene.element).to_lowercase(),
        "frame": scene.frame,
        "playing": scene.playing
    }).to_string();
    drop(scene);
    ret(&env, out)
}

/// Seleksi geometri saat ini (untuk highlight di renderer).
#[no_mangle]
pub extern "system" fn Java_com_example_apk3d_Engine_nativeSelection(
    env: JNIEnv, _class: JClass,
) -> jstring {
    let scene = engine().lock().unwrap();
    let out = json!({
        "vertices": scene.sel_vertices,
        "edges": scene.sel_edges,
        "faces": scene.sel_faces,
        "mode": format!("{:?}", scene.mode).to_lowercase(),
        "element": format!("{:?}", scene.element).to_lowercase()
    }).to_string();
    drop(scene);
    ret(&env, out)
}

#[no_mangle]
pub extern "system" fn Java_com_example_apk3d_Engine_nativeRevision(
    _env: JNIEnv, _class: JClass,
) -> jlong {
    let scene = engine().lock().unwrap();
    scene.revision as jlong
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn call(scene: &mut Scene, name: &str, args: Value) -> Value {
        let req = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": args }
        }).to_string();
        let raw = mcp::dispatch(scene, &req);
        let resp: Value = serde_json::from_str(&raw).expect("response harus JSON");
        let result = resp.get("result").expect("harus punya result").clone();
        if result.get("isError").and_then(Value::as_bool).unwrap_or(false) {
            panic!("tool error: {}", result);
        }
        let text = result["content"][0]["text"].as_str().unwrap_or("").to_string();
        serde_json::from_str(&text).unwrap_or(json!({ "text": text }))
    }

    fn rpc(scene: &mut Scene, method: &str) -> Value {
        let req = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": {} }).to_string();
        let raw = mcp::dispatch(scene, &req);
        serde_json::from_str(&raw).expect("response JSON")
    }

    #[test]
    fn initialize_and_tools_list() {
        let mut s = Scene::new();
        let init = rpc(&mut s, "initialize");
        assert_eq!(init["result"]["serverInfo"]["name"], "apk3d-engine");
        let list = rpc(&mut s, "tools/list");
        let tools = list["result"]["tools"].as_array().unwrap();
        assert!(tools.len() >= 35, "jumlah tool: {}", tools.len());
    }

    #[test]
    fn add_transform_and_scene() {
        let mut s = Scene::new();
        let before = s.objects.len();
        call(&mut s, "add_primitive", json!({"type": "sphere", "position": [1, 2, 3]}));
        assert_eq!(s.objects.len(), before + 1);
        let scene = call(&mut s, "get_scene", json!({}));
        assert_eq!(scene["objects"].as_array().unwrap().len(), before + 1);
        call(&mut s, "transform_selection", json!({"mode": "translate", "delta": [1, 0, 0]}));
        let id = s.selected.unwrap();
        let obj = s.objects.iter().find(|o| o.id == id).unwrap();
        assert!((obj.transform.position.x - 2.0).abs() < 1e-5);
    }

    #[test]
    fn modeling_ops_change_geometry() {
        let mut s = Scene::new();
        let id = s.selected.unwrap();
        let f0 = s.objects.iter().find(|o| o.id == id).unwrap().mesh.as_ref().unwrap().faces.len();
        call(&mut s, "select_geometry", json!({"indices": [0]}));
        call(&mut s, "extrude_faces", json!({"distance": 0.3}));
        let f1 = s.objects.iter().find(|o| o.id == id).unwrap().mesh.as_ref().unwrap().faces.len();
        assert!(f1 > f0, "extrude harus menambah face");
        call(&mut s, "subdivide", json!({}));
        let f2 = s.objects.iter().find(|o| o.id == id).unwrap().mesh.as_ref().unwrap().faces.len();
        assert!(f2 > f1, "subdivide harus menambah face");
    }

    #[test]
    fn animation_and_export() {
        let mut s = Scene::new();
        call(&mut s, "insert_keyframe", json!({}));
        assert!(!s.tracks.is_empty());
        call(&mut s, "set_frame", json!({"frame": 10}));
        assert_eq!(s.frame, 10);
        call(&mut s, "set_frame", json!({"frame": 1}));
        let obj = call(&mut s, "get_object", json!({}));
        assert!(obj.get("keyframes").is_some());
        let raw = mcp::dispatch(&mut s,
            &json!({"jsonrpc":"2.0","id":1,"method":"tools/call",
                    "params":{"name":"export_obj","arguments":{}}}).to_string());
        let v: Value = serde_json::from_str(&raw).unwrap();
        let obj_text = v["result"]["content"][0]["text"].as_str().unwrap();
        assert!(obj_text.contains("v ") && obj_text.contains("f "));
    }

    #[test]
    fn undo_redo_and_visibility() {
        let mut s = Scene::new();
        let n = s.objects.len();
        call(&mut s, "add_primitive", json!({"type": "cube"}));
        assert_eq!(s.objects.len(), n + 1);
        call(&mut s, "undo", json!({}));
        assert_eq!(s.objects.len(), n);
        call(&mut s, "redo", json!({}));
        assert_eq!(s.objects.len(), n + 1);
        let id = s.selected.unwrap();
        call(&mut s, "set_visible", json!({"target": id, "visible": false}));
        assert!(!s.objects.iter().find(|o| o.id == id).unwrap().visible);
    }
}
