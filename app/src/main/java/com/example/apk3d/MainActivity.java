package com.example.apk3d;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.view.KeyEvent;
import android.view.View;
import android.widget.Button;
import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.Spinner;
import android.widget.Toast;

import com.example.apk3d.server.McpHttpServer;
import com.example.apk3d.ui.McpConsolePanel;
import com.example.apk3d.ui.OutlinerPanel;
import com.example.apk3d.ui.PropertiesPanel;
import com.example.apk3d.ui.TimelinePanel;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.util.Arrays;
import java.util.List;

/** Activity utama: toolbar, viewport, panel, shortcut keyboard, MCP server. */
public class MainActivity extends Activity {

    private static final int REQ_SAVE = 101, REQ_OPEN = 102, REQ_OBJ = 103;
    private static final List<String> VIEWS =
        Arrays.asList("perspective", "front", "right", "top", "back", "left", "bottom");
    private static final List<String> SHADES =
        Arrays.asList("shaded", "solid", "material", "wireframe");

    private EditorSurfaceView viewport;
    private final LinearLayout[] panels = new LinearLayout[4];
    private McpHttpServer mcpServer;
    private final Handler handler = new Handler();
    private final Runnable animTick = new Runnable() {
        public void run() {
            try {
                JSONObject v = Engine.viewState();
                if (v.optBoolean("playing", false)) {
                    int next = v.optInt("frame", 1) + 1;
                    int end = Engine.toolJson("get_scene", new JSONObject()).optInt("end_frame", 100);
                    Engine.toolText("set_frame", new JSONObject().put("frame", next > end ? 0 : next));
                }
            } catch (Exception ignored) {}
            handler.postDelayed(this, 60);
        }
    };

    private String transformMode; // translate | rotate | scale | null
    private Character axisLock;
    private int viewIndex = 0, shadeIndex = 0;
    private Spinner primitiveSpinner;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.activity_main);

        FrameLayout viewportHolder = findViewById(R.id.viewport_holder);
        viewport = new EditorSurfaceView(this, this);
        viewportHolder.addView(viewport);

        FrameLayout panelHolder = findViewById(R.id.panel_holder);
        panels[0] = new OutlinerPanel(this, this);
        panels[1] = new PropertiesPanel(this, this);
        panels[2] = new TimelinePanel(this, this);
        panels[3] = new McpConsolePanel(this, this);
        for (LinearLayout p : panels) {
            p.setVisibility(View.GONE);
            panelHolder.addView(p);
        }
        showPanel(0);

        bind(R.id.btn_mode, v -> toggleEditMode());
        bind(R.id.btn_move, v -> setTransformMode("translate"));
        bind(R.id.btn_rotate, v -> setTransformMode("rotate"));
        bind(R.id.btn_scale, v -> setTransformMode("scale"));
        bind(R.id.btn_axis_x, v -> toggleAxis('x'));
        bind(R.id.btn_axis_y, v -> toggleAxis('y'));
        bind(R.id.btn_axis_z, v -> toggleAxis('z'));
        bind(R.id.btn_view, v -> cycleView());
        bind(R.id.btn_shade, v -> cycleShade());
        bind(R.id.btn_undo, v -> runTool("undo"));
        bind(R.id.btn_redo, v -> runTool("redo"));
        bind(R.id.btn_delete, v -> deleteSelected());
        bind(R.id.btn_save, v -> saveScene());
        bind(R.id.btn_open, v -> openScene());
        bind(R.id.btn_obj, v -> exportObj());
        bind(R.id.btn_tab_outliner, v -> showPanel(0));
        bind(R.id.btn_tab_props, v -> showPanel(1));
        bind(R.id.btn_tab_anim, v -> showPanel(2));
        bind(R.id.btn_tab_mcp, v -> showPanel(3));

        try {
            JSONObject info = Engine.info();
            Toast.makeText(this, "APK3D siap — " + info.optInt("tools") + " tool MCP", Toast.LENGTH_SHORT).show();
        } catch (Exception e) {
            Toast.makeText(this, "Engine gagal: " + e.getMessage(), Toast.LENGTH_LONG).show();
        }

        mcpServer = new McpHttpServer(8765);
        mcpServer.start();
        handler.post(animTick);
    }

    private void bind(int id, View.OnClickListener l) {
        View v = findViewById(id);
        if (v != null) v.setOnClickListener(l);
    }

    /** JSONObject.put melempar JSONException (checked); bungkus di sini. */
    private static JSONObject args(String key, Object value) {
        JSONObject o = new JSONObject();
        try { o.put(key, value); } catch (Exception ignored) {}
        return o;
    }

    private void showPanel(int index) {
        for (int i = 0; i < panels.length; i++) panels[i].setVisibility(i == index ? View.VISIBLE : View.GONE);
    }

    public void refreshAll() {
        runOnUiThread(() -> {
            for (LinearLayout p : panels) {
                if (p instanceof OutlinerPanel) ((OutlinerPanel) p).refresh();
                else if (p instanceof PropertiesPanel) ((PropertiesPanel) p).refresh();
                else if (p instanceof TimelinePanel) ((TimelinePanel) p).refresh();
                else if (p instanceof McpConsolePanel) ((McpConsolePanel) p).refresh();
            }
        });
    }

    private void runTool(String name) {
        try { Engine.toolText(name, new JSONObject()); refreshAll(); }
        catch (Exception e) { Toast.makeText(this, e.getMessage(), Toast.LENGTH_SHORT).show(); }
    }

    private void tool(String name, JSONObject args) {
        try { Engine.toolText(name, args); refreshAll(); }
        catch (Exception e) { Toast.makeText(this, e.getMessage(), Toast.LENGTH_SHORT).show(); }
    }

    private void toggleEditMode() {
        try {
            JSONObject v = Engine.viewState();
            boolean edit = "edit".equals(v.optString("mode"));
            Engine.toolText("set_edit_mode", new JSONObject().put("enabled", !edit));
            transformMode = null; axisLock = null;
            refreshAll();
        } catch (Exception e) { Toast.makeText(this, e.getMessage(), Toast.LENGTH_SHORT).show(); }
    }

    private void setTransformMode(String mode) {
        transformMode = mode;
        Toast.makeText(this, "Mode: " + mode + " — geser jari / tombol X,Y,Z, Enter=OK, Esc=batal",
            Toast.LENGTH_SHORT).show();
    }

    private void toggleAxis(char a) {
        axisLock = (axisLock != null && axisLock == a) ? null : a;
        Toast.makeText(this, axisLock == null ? "Axis: bebas" : "Axis: " + Character.toUpperCase(a),
            Toast.LENGTH_SHORT).show();
    }

    public boolean isTransformMode() { return transformMode != null; }

    public void applyTransformDrag(float dx, float dy) {
        if (transformMode == null) return;
        float k = "translate".equals(transformMode) ? 0.01f
                : "rotate".equals(transformMode) ? 0.4f : 0.004f;
        try {
            JSONArray delta = new JSONArray();
            delta.put(dx * k);
            delta.put(-dy * k);
            delta.put(0f);
            JSONObject args = new JSONObject()
                .put("mode", transformMode)
                .put("delta", delta);
            if (axisLock != null) args.put("axis", String.valueOf(axisLock));
            Engine.toolText("transform_selection", args);
        } catch (Exception ignored) {}
    }

    private void deleteSelected() {
        try {
            JSONObject v = Engine.viewState();
            if ("edit".equals(v.optString("mode"))) runTool("delete_geometry");
            else {
                JSONObject s = Engine.scene();
                int id = s.optInt("selected", -1);
                if (id >= 0) tool("delete_object", new JSONObject().put("target", String.valueOf(id)));
            }
        } catch (Exception e) { Toast.makeText(this, e.getMessage(), Toast.LENGTH_SHORT).show(); }
    }

    private void cycleView() {
        viewIndex = (viewIndex + 1) % VIEWS.size();
        tool("set_view", args("preset", VIEWS.get(viewIndex)));
    }

    private void cycleShade() {
        shadeIndex = (shadeIndex + 1) % SHADES.size();
        tool("set_shading", args("mode", SHADES.get(shadeIndex)));
    }

    // ---------- Shortcut keyboard ----------

    @Override
    public boolean dispatchKeyEvent(KeyEvent e) {
        if (e.getAction() != KeyEvent.ACTION_DOWN) return super.dispatchKeyEvent(e);
        int code = e.getKeyCode();
        boolean ctrl = e.isCtrlPressed(), shift = e.isShiftPressed(), alt = e.isAltPressed();

        if (ctrl && code == KeyEvent.KEYCODE_Z) { runTool(shift ? "redo" : "undo"); return true; }
        if (code == KeyEvent.KEYCODE_TAB) { toggleEditMode(); return true; }
        if (code == KeyEvent.KEYCODE_G) { setTransformMode("translate"); return true; }
        if (code == KeyEvent.KEYCODE_R) { setTransformMode("rotate"); return true; }
        if (code == KeyEvent.KEYCODE_S) { setTransformMode("scale"); return true; }
        if (code == KeyEvent.KEYCODE_X) {
            if (transformMode != null) toggleAxis('x'); else deleteSelected();
            return true;
        }
        if (code == KeyEvent.KEYCODE_Y) { if (transformMode != null) toggleAxis('y'); return true; }
        if (code == KeyEvent.KEYCODE_Z && !ctrl) { if (transformMode != null) toggleAxis('z'); return true; }
        if (code == KeyEvent.KEYCODE_E) { runTool("extrude_faces"); return true; }
        if (code == KeyEvent.KEYCODE_I) { runTool("inset_faces"); return true; }
        if (code == KeyEvent.KEYCODE_A) { runTool(alt ? "clear_selection" : "select_all_geometry"); return true; }
        if (code == KeyEvent.KEYCODE_DEL) { deleteSelected(); return true; }
        if (code == KeyEvent.KEYCODE_ENTER) {
            transformMode = null; axisLock = null;
            Toast.makeText(this, "Transform diterapkan", Toast.LENGTH_SHORT).show();
            return true;
        }
        if (code == KeyEvent.KEYCODE_ESCAPE) {
            if (transformMode != null) runTool("undo");
            transformMode = null; axisLock = null;
            return true;
        }
        if (code == KeyEvent.KEYCODE_SPACE) {
            try {
                boolean p = !Engine.viewState().optBoolean("playing", false);
                tool("play_animation", new JSONObject().put("playing", p));
            } catch (Exception ignored) {}
            return true;
        }
        if (code == KeyEvent.KEYCODE_1 || code == KeyEvent.KEYCODE_2 || code == KeyEvent.KEYCODE_3) {
            String[] modes = {"vertex", "edge", "face"};
            tool("set_element_mode", args("mode", modes[code - KeyEvent.KEYCODE_1]));
            return true;
        }
        if (code == KeyEvent.KEYCODE_7) { tool("set_view", args("preset", "top")); return true; }
        if (code == KeyEvent.KEYCODE_5) {
            try {
                tool("set_view", new JSONObject().put("ortho", !Engine.viewState().optBoolean("ortho", false))
                    .put("preset", Engine.viewState().optString("view", "perspective")));
            } catch (Exception ignored) {}
            return true;
        }
        return super.dispatchKeyEvent(e);
    }

    // ---------- File ----------

    private void saveScene() {
        Intent i = new Intent(Intent.ACTION_CREATE_DOCUMENT);
        i.setType("application/json");
        i.putExtra(Intent.EXTRA_TITLE, "scene.apk3d.json");
        startActivityForResult(i, REQ_SAVE);
    }

    private void exportObj() {
        Intent i = new Intent(Intent.ACTION_CREATE_DOCUMENT);
        i.setType("text/plain");
        i.putExtra(Intent.EXTRA_TITLE, "scene.obj");
        startActivityForResult(i, REQ_OBJ);
    }

    private void openScene() {
        Intent i = new Intent(Intent.ACTION_OPEN_DOCUMENT);
        i.setType("*/*");
        startActivityForResult(i, REQ_OPEN);
    }

    @Override
    protected void onActivityResult(int req, int res, Intent data) {
        super.onActivityResult(req, res, data);
        if (res != Activity.RESULT_OK || data == null || data.getData() == null) return;
        Uri uri = data.getData();
        try {
            if (req == REQ_SAVE) write(uri, Engine.nativeSceneFull());
            else if (req == REQ_OBJ) {
                String obj = Engine.toolText("export_obj", new JSONObject());
                write(uri, obj);
            } else if (req == REQ_OPEN) {
                StringBuilder sb = new StringBuilder();
                BufferedReader br = new BufferedReader(new InputStreamReader(getContentResolver().openInputStream(uri)));
                String line;
                while ((line = br.readLine()) != null) sb.append(line).append('\n');
                br.close();
                tool("load_scene", new JSONObject().put("json", sb.toString()));
            }
            Toast.makeText(this, "Selesai", Toast.LENGTH_SHORT).show();
        } catch (Exception e) {
            Toast.makeText(this, "Gagal: " + e.getMessage(), Toast.LENGTH_LONG).show();
        }
    }

    private void write(Uri uri, String text) throws Exception {
        OutputStream os = getContentResolver().openOutputStream(uri);
        if (os == null) throw new Exception("Tidak bisa menulis file");
        os.write(text.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        os.close();
    }

    @Override
    protected void onDestroy() {
        if (mcpServer != null) mcpServer.stop();
        handler.removeCallbacks(animTick);
        super.onDestroy();
    }
}
