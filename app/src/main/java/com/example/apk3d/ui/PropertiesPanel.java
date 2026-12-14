package com.example.apk3d.ui;

import android.content.Context;
import android.graphics.Color;
import android.view.Gravity;
import android.widget.Button;
import android.widget.CheckBox;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.SeekBar;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import com.example.apk3d.Engine;
import com.example.apk3d.MainActivity;

import org.json.JSONArray;
import org.json.JSONObject;

/** Panel properti: transform, material, warna, shading. */
public class PropertiesPanel extends LinearLayout {
    private final MainActivity activity;
    private final EditText nameField;
    private final EditText[] pos = new EditText[3];
    private final EditText[] rot = new EditText[3];
    private final EditText[] scale = new EditText[3];
    private final SeekBar[] rgb = new SeekBar[3];
    private final SeekBar metal, rough, opacity;
    private final CheckBox wire, smooth;
    private final TextView title;
    private int selected = -1;

    public PropertiesPanel(Context c, MainActivity a) {
        super(c);
        this.activity = a;
        setOrientation(VERTICAL);
        int pad = 12;
        ScrollView sv = new ScrollView(c);
        LinearLayout root = new LinearLayout(c);
        root.setOrientation(VERTICAL);
        root.setPadding(pad, pad, pad, pad);

        title = heading(c, "Properti objek");
        root.addView(title);

        nameField = new EditText(c);
        nameField.setSingleLine(true);
        root.addView(nameField);
        Button applyName = button(c, "Ganti Nama", v -> {
            try {
                Engine.toolText("rename_object", new JSONObject()
                    .put("target", String.valueOf(selected)).put("name", nameField.getText().toString()));
                activity.refreshAll();
            } catch (Exception ex) { toast(ex); }
        });
        root.addView(applyName);

        root.addView(heading(c, "Transform (X, Y, Z)"));
        root.addView(triple(c, "Posisi", pos));
        root.addView(triple(c, "Rotasi °", rot));
        root.addView(triple(c, "Skala", scale));
        root.addView(button(c, "Terapkan Transform", v -> applyTransform()));

        root.addView(heading(c, "Material"));
        rgb[0] = slider(c, "Merah", 255);
        rgb[1] = slider(c, "Hijau", 255);
        rgb[2] = slider(c, "Biru", 255);
        root.addView(rgbRow(c, rgb));
        metal = slider(c, "Metal", 100);
        rough = slider(c, "Rough", 100);
        opacity = slider(c, "Opacity", 100);
        root.addView(sliderRow(c, "Metal", metal));
        root.addView(sliderRow(c, "Rough", rough));
        root.addView(sliderRow(c, "Opacity", opacity));

        wire = new CheckBox(c);
        wire.setText("Wireframe");
        smooth = new CheckBox(c);
        smooth.setText("Shade Smooth");
        LinearLayout checks = new LinearLayout(c);
        checks.setOrientation(LinearLayout.HORIZONTAL);
        checks.addView(wire); checks.addView(smooth);
        root.addView(checks);
        root.addView(button(c, "Terapkan Material", v -> applyMaterial()));

        sv.addView(root);
        addView(sv, new LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT));
    }

    private void applyTransform() {
        try {
            JSONObject a = new JSONObject()
                .put("target", String.valueOf(selected))
                .put("position", arr(pos))
                .put("rotation", arr(rot))
                .put("scale", arr(scale));
            Engine.toolText("set_transform", a);
            activity.refreshAll();
        } catch (Exception ex) { toast(ex); }
    }

    private void applyMaterial() {
        try {
            JSONArray color = new JSONArray();
            color.put(rgb[0].getProgress() / 255f);
            color.put(rgb[1].getProgress() / 255f);
            color.put(rgb[2].getProgress() / 255f);
            JSONObject a = new JSONObject()
                .put("target", String.valueOf(selected))
                .put("color", color)
                .put("metalness", metal.getProgress() / 100f)
                .put("roughness", rough.getProgress() / 100f)
                .put("opacity", Math.max(0.05f, opacity.getProgress() / 100f))
                .put("wireframe", wire.isChecked())
                .put("smooth", smooth.isChecked());
            Engine.toolText("set_material", a);
            activity.refreshAll();
        } catch (Exception ex) { toast(ex); }
    }

    private static JSONArray arr(EditText[] f) {
        JSONArray a = new JSONArray();
        for (EditText e : f) {
            float v = 0f;
            try { v = Float.parseFloat(e.getText().toString()); } catch (Exception ignored) {}
            a.put((double) v); // put(double) tidak melempar JSONException
        }
        return a;
    }

    public void refresh() {
        try {
            JSONObject scene = Engine.scene();
            selected = scene.optInt("selected", -1);
            JSONArray objs = scene.optJSONArray("objects");
            if (selected < 0 || objs == null) {
                title.setText("Properti — tidak ada objek");
                return;
            }
            JSONObject o = null;
            for (int i = 0; i < objs.length(); i++) {
                JSONObject x = objs.optJSONObject(i);
                if (x != null && x.optInt("id") == selected) { o = x; break; }
            }
            if (o == null) return;
            title.setText("Properti — " + o.optString("name"));
            nameField.setText(o.optString("name"));
            fill(pos, o.optJSONArray("position"));
            fill(rot, o.optJSONArray("rotation"));
            fill(scale, o.optJSONArray("scale"));
            JSONArray c = o.optJSONArray("color");
            if (c != null) {
                for (int i = 0; i < 3; i++) rgb[i].setProgress((int) (c.optDouble(i, 0) * 255));
            }
            metal.setProgress((int) (o.optDouble("metalness", 0) * 100));
            rough.setProgress((int) (o.optDouble("roughness", 0.6) * 100));
            opacity.setProgress((int) (o.optDouble("opacity", 1.0) * 100));
        } catch (Exception ex) { toast(ex); }
    }

    private static void fill(EditText[] fields, JSONArray a) {
        if (a == null) return;
        for (int i = 0; i < 3 && i < a.length(); i++) fields[i].setText(fmt(a.optDouble(i, 0)));
    }

    private static String fmt(double v) { return String.format(java.util.Locale.US, "%.3f", v); }

    private static TextView heading(Context c, String text) {
        TextView t = new TextView(c);
        t.setText(text);
        t.setTextColor(Color.rgb(120, 200, 255));
        t.setTextSize(14f);
        t.setPadding(0, 12, 0, 4);
        return t;
    }

    private static Button button(Context c, String text, OnClickListener l) {
        Button b = new Button(c);
        b.setText(text);
        b.setAllCaps(false);
        b.setOnClickListener(l);
        return b;
    }

    private static SeekBar slider(Context c, String label, int max) {
        SeekBar s = new SeekBar(c);
        s.setMax(max);
        return s;
    }

    private static LinearLayout triple(Context c, String label, EditText[] f) {
        LinearLayout row = new LinearLayout(c);
        row.setOrientation(LinearLayout.HORIZONTAL);
        TextView t = new TextView(c);
        t.setText(label);
        t.setMinimumWidth(90);
        row.addView(t);
        for (int i = 0; i < 3; i++) {
            f[i] = new EditText(c);
            f[i].setInputType(android.text.InputType.TYPE_CLASS_NUMBER |
                              android.text.InputType.TYPE_NUMBER_FLAG_DECIMAL |
                              android.text.InputType.TYPE_NUMBER_FLAG_SIGNED);
            f[i].setText("0");
            f[i].setLayoutParams(new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
            row.addView(f[i]);
        }
        return row;
    }

    private static LinearLayout sliderRow(Context c, String label, SeekBar s) {
        LinearLayout row = new LinearLayout(c);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        TextView t = new TextView(c);
        t.setText(label);
        t.setMinimumWidth(90);
        row.addView(t);
        s.setLayoutParams(new LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f));
        row.addView(s);
        return row;
    }

    private static LinearLayout rgbRow(Context c, SeekBar[] bars) {
        LinearLayout row = new LinearLayout(c);
        row.setOrientation(LinearLayout.VERTICAL);
        row.addView(sliderRow(c, "Merah", bars[0]));
        row.addView(sliderRow(c, "Hijau", bars[1]));
        row.addView(sliderRow(c, "Biru", bars[2]));
        return row;
    }

    private void toast(Exception e) {
        Toast.makeText(getContext(), e.getMessage(), Toast.LENGTH_SHORT).show();
    }
}
