package com.example.apk3d;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

/**
 * Jembatan JNI ke engine Rust. Semua aksi (UI, shortcut, MCP eksternal)
 * lewat satu gerbang JSON-RPC yang sama.
 */
public final class Engine {
    static {
        System.loadLibrary("apk3d_engine");
    }

    private Engine() {}

    public static native String nativeInit();
    public static native String nativeCall(String request);
    public static native String nativeSceneJson();
    public static native String nativeSceneFull();
    public static native String nativeGeometry(int id);
    public static native String nativeMaterial(int id);
    public static native String nativeViewState();
    public static native String nativeSelection();
    public static native long nativeRevision();

    private static int requestId = 1;

    /** Kirim request JSON-RPC 2.0 penuh, kembalikan objek "result". */
    public static JSONObject rpc(String method, JSONObject params) {
        try {
            JSONObject req = new JSONObject();
            req.put("jsonrpc", "2.0");
            req.put("id", requestId++);
            req.put("method", method);
            if (params != null) req.put("params", params);
            String raw = nativeCall(req.toString());
            if (raw == null || raw.isEmpty()) return new JSONObject();
            JSONObject resp = new JSONObject(raw);
            if (resp.has("error")) {
                throw new RuntimeException(resp.getJSONObject("error").optString("message", "RPC error"));
            }
            return resp.optJSONObject("result");
        } catch (JSONException e) {
            throw new RuntimeException("RPC parse error: " + e.getMessage(), e);
        }
    }

    /** Panggil tool MCP dan kembalikan teks hasilnya. */
    public static String toolText(String name, JSONObject args) {
        JSONObject params = new JSONObject();
        try {
            params.put("name", name);
            params.put("arguments", args == null ? new JSONObject() : args);
        } catch (JSONException e) {
            throw new RuntimeException(e);
        }
        JSONObject result = rpc("tools/call", params);
        JSONArray content = result == null ? null : result.optJSONArray("content");
        String text = (content != null && content.length() > 0)
            ? content.optJSONObject(0).optString("text", "")
            : "";
        if (result != null && result.optBoolean("isError", false)) {
            throw new RuntimeException(text.isEmpty() ? "Tool error" : text);
        }
        return text;
    }

    public static JSONObject toolJson(String name, JSONObject args) {
        try {
            return new JSONObject(toolText(name, args));
        } catch (JSONException e) {
            throw new RuntimeException("Tool JSON parse error: " + e.getMessage(), e);
        }
    }

    public static JSONObject tool(String name) { return toolJson(name, new JSONObject()); }

    /** Ringkasan scene untuk outliner / panel. */
    public static JSONObject scene() {
        try {
            return new JSONObject(nativeSceneJson());
        } catch (JSONException e) {
            throw new RuntimeException(e);
        }
    }

    public static JSONObject viewState() {
        try {
            return new JSONObject(nativeViewState());
        } catch (JSONException e) {
            throw new RuntimeException(e);
        }
    }

    public static JSONObject selection() {
        try {
            return new JSONObject(nativeSelection());
        } catch (JSONException e) {
            throw new RuntimeException(e);
        }
    }

    public static JSONObject geometry(int id) {
        try {
            return new JSONObject(nativeGeometry(id));
        } catch (JSONException e) {
            throw new RuntimeException(e);
        }
    }

    public static JSONObject material(int id) {
        try {
            return new JSONObject(nativeMaterial(id));
        } catch (JSONException e) {
            throw new RuntimeException(e);
        }
    }

    /** Kirim request JSON-RPC mentah (dipakai konsol MCP & server HTTP). */
    public static String rawCall(String request) {
        return nativeCall(request);
    }

    public static JSONObject info() {
        try {
            return new JSONObject(nativeInit());
        } catch (JSONException e) {
            throw new RuntimeException(e);
        }
    }
}
