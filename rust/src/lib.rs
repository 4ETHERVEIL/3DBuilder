use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;
use sculta_core::Scene;
use sculta_lang::{eval_script, Dialect};
use serde_json::json;
use std::sync::{Mutex, OnceLock};

static SCENE: OnceLock<Mutex<Scene>> = OnceLock::new();
fn scene() -> &'static Mutex<Scene> {
    SCENE.get_or_init(|| Mutex::new(Scene::new()))
}
fn input(env: &mut JNIEnv, value: JString) -> String {
    env.get_string(&value).map(|s| s.into()).unwrap_or_default()
}
fn ret(env: &mut JNIEnv, value: String) -> jstring {
    env.new_string(value)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_example_apk3d_Engine_nativeEval(
    mut env: JNIEnv,
    _: JClass,
    code: JString,
) -> jstring {
    let src = input(&mut env, code);
    let mut sc = scene().lock().unwrap_or_else(|e| e.into_inner());
    let result = eval_script(&mut sc, Dialect::Pipe, &src);
    let out = match result {
        Ok(obs) => {
            let preview = sc
                .render_preview_scene_view_bytes(512, "iso")
                .unwrap_or_default();
            json!({"ok":true,"observation":obs,"preview":base64(&preview)}).to_string()
        }
        Err(error) => json!({"ok":false,"error":error.to_string()}).to_string(),
    };
    ret(&mut env, out)
}

#[no_mangle]
pub extern "system" fn Java_com_example_apk3d_Engine_nativeExport(
    mut env: JNIEnv,
    _: JClass,
    ext: JString,
) -> jstring {
    let extension = input(&mut env, ext);
    let sc = scene().lock().unwrap_or_else(|e| e.into_inner());
    let output = sc.export_scene_bytes(&extension);
    let out = match output {
        Ok(bytes) => json!({"ok":true,"data":base64(&bytes)}).to_string(),
        Err(error) => json!({"ok":false,"error":error.to_string()}).to_string(),
    };
    ret(&mut env, out)
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = ((chunk[0] as u32) << 16)
            | ((chunk.get(1).copied().unwrap_or(0) as u32) << 8)
            | chunk.get(2).copied().unwrap_or(0) as u32;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}
