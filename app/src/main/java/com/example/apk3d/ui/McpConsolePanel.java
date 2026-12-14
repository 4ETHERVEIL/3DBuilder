package com.example.apk3d.ui;

import android.content.Context;
import android.graphics.Color;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;

import com.example.apk3d.Engine;
import com.example.apk3d.MainActivity;

import org.json.JSONObject;

/** Konsol MCP: kirim JSON-RPC mentah + contoh tool + alamat server HTTP. */
public class McpConsolePanel extends LinearLayout {
    private final MainActivity activity;
    private final EditText request;
    private final TextView response;
    private final TextView endpoint;

    public McpConsolePanel(Context c, MainActivity a) {
        super(c);
        this.activity = a;
        setOrientation(VERTICAL);

        endpoint = new TextView(c);
        endpoint.setTextColor(Color.rgb(120, 220, 160));
        endpoint.setTextSize(12f);
        endpoint.setText("MCP server: http://127.0.0.1:8765/mcp");
        setPadding(12, 12, 12, 12);
        addView(endpoint);

        request = new EditText(c);
        request.setText("{ \"jsonrpc\":\"2.0\", \"id\":1, \"method\":\"tools/list\", \"params\":{} }");
        request.setMinLines(5);
        request.setGravity(android.view.Gravity.TOP);
        request.setTextSize(12f);
        addView(request);

        LinearLayout row = new LinearLayout(c);
        row.setOrientation(LinearLayout.HORIZONTAL);
        Button send = btn(c, "Kirim", v -> send());
        row.addView(send);
        row.addView(btn(c, "Get Scene", v -> quick("get_scene")));
        row.addView(btn(c, "Tambah Kubus", v -> quick("add_primitive")));
        row.addView(btn(c, "Export OBJ", v -> quick("export_obj")));
        row.addView(btn(c, "Undo", v -> quick("undo")));
        addView(row);

        response = new TextView(c);
        response.setTextSize(11f);
        response.setTextColor(Color.rgb(200, 220, 240));
        ScrollView sv = new ScrollView(c);
        sv.addView(response);
        addView(sv, new LayoutParams(LayoutParams.MATCH_PARENT, 0, 1f));
    }

    private void quick(String tool) {
        JSONObject args = new JSONObject();
        if ("add_primitive".equals(tool)) {
            try { args.put("type", "cube"); } catch (Exception ignored) {}
        }
        try {
            String text = Engine.toolText(tool, args);
            response.setText(text);
            activity.refreshAll();
        } catch (Exception ex) {
            response.setText("Error: " + ex.getMessage());
        }
    }

    private void send() {
        try {
            String raw = Engine.rawCall(request.getText().toString());
            response.setText(pretty(raw));
        } catch (Exception ex) {
            response.setText("Error: " + ex.getMessage());
        }
    }

    private static String pretty(String s) {
        if (s == null) return "(tidak ada response — notifikasi)";
        if (s.length() > 6000) return s.substring(0, 6000) + "\n… (dipotong)";
        return s;
    }

    public void refresh() {
        // Endpoint statis; tidak perlu update.
    }

    private static Button btn(Context c, String text, OnClickListener l) {
        Button b = new Button(c);
        b.setText(text);
        b.setAllCaps(false);
        b.setTextSize(11f);
        b.setOnClickListener(l);
        return b;
    }
}
