package com.example.apk3d.ui;

import android.content.Context;
import android.graphics.Color;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import com.example.apk3d.Engine;
import com.example.apk3d.MainActivity;

import org.json.JSONArray;
import org.json.JSONObject;

/** Daftar objek + tombol tambah/duplikat/mirror/hapus. */
public class OutlinerPanel extends LinearLayout {
    private final MainActivity activity;
    private final LinearLayout rows;

    public OutlinerPanel(Context c, MainActivity a) {
        super(c);
        this.activity = a;
        setOrientation(VERTICAL);

        LinearLayout actions = new LinearLayout(c);
        actions.setOrientation(HORIZONTAL);
        actions.setGravity(Gravity.CENTER_VERTICAL);
        addButton(actions, "Kubus", v -> add("cube"));
        addButton(actions, "Bola", v -> add("sphere"));
        addButton(actions, "Tabung", v -> add("cylinder"));
        addButton(actions, "Piramid", v -> add("pyramid"));
        addButton(actions, "Sun", v -> light("sun"));
        addButton(actions, "Point", v -> light("point"));
        addButton(actions, "Duplikat", v -> runTool("duplicate_object"));
        addButton(actions, "Mirror X", v -> {
            try {
                JSONObject a1 = new JSONObject().put("axis", "x");
                Engine.toolText("mirror_object", a1);
                activity.refreshAll();
            } catch (Exception ex) { toast(ex); }
        });
        addView(actions);

        rows = new LinearLayout(c);
        rows.setOrientation(VERTICAL);
        ScrollView sv = new ScrollView(c);
        sv.addView(rows);
        LayoutParams lp = new LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f);
        addView(sv, lp);
    }

    private void addButton(LinearLayout parent, String label, OnClickListener l) {
        Button b = new Button(getContext());
        b.setText(label);
        b.setTextSize(12f);
        b.setAllCaps(false);
        LinearLayout.LayoutParams p = new LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT);
        p.setMargins(4, 4, 4, 4);
        b.setLayoutParams(p);
        b.setOnClickListener(l);
        parent.addView(b);
    }

    private void add(String type) {
        try {
            Engine.toolText("add_primitive", new JSONObject().put("type", type));
            activity.refreshAll();
        } catch (Exception ex) { toast(ex); }
    }

    private void light(String kind) {
        try {
            Engine.toolText("add_light", new JSONObject().put("kind", kind));
            activity.refreshAll();
        } catch (Exception ex) { toast(ex); }
    }

    private void runTool(String name) {
        try {
            Engine.toolText(name, new JSONObject());
            activity.refreshAll();
        } catch (Exception ex) { toast(ex); }
    }

    public void refresh() {
        rows.removeAllViews();
        try {
            JSONObject scene = Engine.scene();
            JSONArray objs = scene.optJSONArray("objects");
            int selected = scene.optInt("selected", -1);
            if (objs == null || objs.length() == 0) {
                TextView t = new TextView(getContext());
                t.setText("Belum ada objek.");
                t.setPadding(16, 16, 16, 16);
                rows.addView(t);
                return;
            }
            for (int i = 0; i < objs.length(); i++) {
                JSONObject o = objs.optJSONObject(i);
                if (o == null) continue;
                rows.addView(row(o, selected));
            }
        } catch (Exception ex) { toast(ex); }
    }

    private View row(JSONObject o, int selected) {
        final int id = o.optInt("id", -1);
        LinearLayout r = new LinearLayout(getContext());
        r.setOrientation(HORIZONTAL);
        r.setGravity(Gravity.CENTER_VERTICAL);
        r.setBackgroundColor(id == selected ? Color.rgb(45, 78, 110) : Color.TRANSPARENT);
        r.setPadding(8, 6, 8, 6);

        TextView name = new TextView(getContext());
        String icon = "mesh".equals(o.optString("type", "")) ? "◆ " : "☀ ";
        name.setText(icon + o.optString("name", "?") + "  #" + id);
        name.setTextColor(Color.WHITE);
        name.setLayoutParams(new LayoutParams(0, LayoutParams.WRAP_CONTENT, 1f));
        r.addView(name);

        Button eye = new Button(getContext());
        eye.setText(o.optBoolean("visible", true) ? "◉" : "○");
        eye.setTextSize(12f);
        eye.setAllCaps(false);
        eye.setOnClickListener(v -> {
            try {
                Engine.toolText("set_visible", new JSONObject()
                    .put("target", String.valueOf(id))
                    .put("visible", !o.optBoolean("visible", true)));
                activity.refreshAll();
            } catch (Exception ex) { toast(ex); }
        });
        r.addView(eye);

        Button del = new Button(getContext());
        del.setText("✕");
        del.setTextSize(12f);
        del.setAllCaps(false);
        del.setOnClickListener(v -> {
            try {
                Engine.toolText("delete_object", new JSONObject().put("target", String.valueOf(id)));
                activity.refreshAll();
            } catch (Exception ex) { toast(ex); }
        });
        r.addView(del);

        r.setOnClickListener(v -> {
            try {
                Engine.toolText("select_object", new JSONObject().put("target", String.valueOf(id)));
                activity.refreshAll();
            } catch (Exception ex) { toast(ex); }
        });
        return r;
    }

    private void toast(Exception e) {
        Toast.makeText(getContext(), e.getMessage(), Toast.LENGTH_SHORT).show();
    }
}
