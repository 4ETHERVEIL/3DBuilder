package com.example.apk3d.ui;

import android.content.Context;
import android.graphics.Color;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.SeekBar;
import android.widget.TextView;
import android.widget.Toast;

import com.example.apk3d.Engine;
import com.example.apk3d.MainActivity;

import org.json.JSONObject;

/** Timeline/keyframe sederhana. */
public class TimelinePanel extends LinearLayout {
    private final MainActivity activity;
    private final TextView label;
    private final SeekBar frameBar;
    private final EditText endField;
    private final Button playBtn;

    public TimelinePanel(Context c, MainActivity a) {
        super(c);
        this.activity = a;
        setOrientation(VERTICAL);
        setPadding(12, 12, 12, 12);

        label = new TextView(c);
        label.setTextColor(Color.WHITE);
        label.setText("Frame 1 / 100");
        addView(label);

        frameBar = new SeekBar(c);
        frameBar.setMax(100);
        frameBar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            public void onProgressChanged(SeekBar s, int p, boolean fromUser) {
                if (!fromUser) return;
                label.setText("Frame " + p + " / " + frameBar.getMax());
            }
            public void onStartTrackingTouch(SeekBar s) {}
            public void onStopTrackingTouch(SeekBar s) {
                try {
                    Engine.toolText("set_frame", new JSONObject().put("frame", s.getProgress()));
                    activity.refreshAll();
                } catch (Exception ex) { toast(ex); }
            }
        });
        addView(frameBar);

        LinearLayout row = new LinearLayout(c);
        row.setOrientation(LinearLayout.HORIZONTAL);
        playBtn = btn(c, "▶ Putar", v -> {
            try {
                JSONObject v2 = Engine.viewState();
                Engine.toolText("play_animation", new JSONObject().put("playing", !v2.optBoolean("playing")));
                activity.refreshAll();
            } catch (Exception ex) { toast(ex); }
        });
        row.addView(playBtn);
        row.addView(btn(c, "+ Keyframe", v -> run("insert_keyframe")));
        row.addView(btn(c, "− Keyframe", v -> run("delete_keyframe")));
        row.addView(btn(c, "◀", v -> step(-1)));
        row.addView(btn(c, "▶|", v -> step(1)));
        addView(row);

        LinearLayout row2 = new LinearLayout(c);
        row2.setOrientation(LinearLayout.HORIZONTAL);
        TextView t = new TextView(c);
        t.setText("Akhir frame:");
        row2.addView(t);
        endField = new EditText(c);
        endField.setInputType(android.text.InputType.TYPE_CLASS_NUMBER);
        endField.setText("100");
        row2.addView(endField);
        row2.addView(btn(c, "Set", v -> {
            try {
                int f = Integer.parseInt(endField.getText().toString());
                Engine.toolText("set_end_frame", new JSONObject().put("frame", f));
                frameBar.setMax(f);
                activity.refreshAll();
            } catch (Exception ex) { toast(ex); }
        }));
        addView(row2);
    }

    private void run(String tool) {
        try { Engine.toolText(tool, new JSONObject()); activity.refreshAll(); }
        catch (Exception ex) { toast(ex); }
    }

    private void step(int d) {
        try {
            JSONObject s = Engine.viewState();
            Engine.toolText("set_frame", new JSONObject().put("frame", s.optInt("frame", 1) + d));
            activity.refreshAll();
        } catch (Exception ex) { toast(ex); }
    }

    public void refresh() {
        try {
            JSONObject s = Engine.viewState();
            int frame = s.optInt("frame", 1);
            int end = Engine.toolJson("get_scene", new JSONObject()).optInt("end_frame", 100);
            frameBar.setMax(end);
            frameBar.setProgress(frame);
            endField.setText(String.valueOf(end));
            label.setText("Frame " + frame + " / " + end +
                (s.optBoolean("playing") ? "  (playing)" : ""));
            playBtn.setText(s.optBoolean("playing") ? "❚❚ Jeda" : "▶ Putar");
        } catch (Exception ex) { toast(ex); }
    }

    private static Button btn(Context c, String text, OnClickListener l) {
        Button b = new Button(c);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextSize(12f);
        b.setOnClickListener(l);
        return b;
    }

    private void toast(Exception e) {
        Toast.makeText(getContext(), e.getMessage(), Toast.LENGTH_SHORT).show();
    }
}
