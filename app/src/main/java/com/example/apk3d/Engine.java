package com.example.apk3d;

import org.json.JSONObject;

public final class Engine {
    static { System.loadLibrary("sculta_android"); }
    private Engine() {}
    public static native String nativeEval(String source);
    public static native String nativeExport(String extension);
    public static JSONObject evaluate(String source) {
        try { return new JSONObject(nativeEval(source)); }
        catch (Exception e) { throw new RuntimeException(e); }
    }
    public static JSONObject export(String extension) {
        try { return new JSONObject(nativeExport(extension)); }
        catch (Exception e) { throw new RuntimeException(e); }
    }
}
