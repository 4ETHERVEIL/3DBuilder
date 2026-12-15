package com.example.apk3d;

import android.app.Activity;
import android.content.Intent;
import android.graphics.BitmapFactory;
import android.graphics.Color;
import android.graphics.Typeface;
import android.net.Uri;
import android.os.Bundle;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.EditText;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import android.widget.Toast;
import org.json.JSONObject;
import java.io.OutputStream;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public class MainActivity extends Activity {
    private static final int SAVE_MODEL = 42;
    private static final String SAMPLE = "# Buat bentuk dan lihat pratinjaunya\npart = box(40, 30, 8)\n  | bevel(vertical, 2, segs=3)\n  | cut(cyl(6, 12), at=[(-12,0,0), (12,0,0)])\n  | mat(\"aluminium\", color=(0.45,0.68,0.92), metallic=0.75, roughness=0.28)\nunits(\"mm\")";
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private EditText source;
    private ImageView preview;
    private TextView status;
    private String pendingData;
    private String pendingExtension = "glb";

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        getWindow().setStatusBarColor(Color.rgb(15, 22, 32));
        getWindow().setNavigationBarColor(Color.rgb(15, 22, 32));
        buildUi();
        source.setText(SAMPLE);
        runScript();
    }

    private void buildUi() {
        LinearLayout root = new LinearLayout(this); root.setOrientation(LinearLayout.VERTICAL); root.setBackgroundColor(Color.rgb(15,22,32));
        TextView title = label("SCULTA  /  ANDROID", 18, Color.WHITE); title.setTypeface(null, Typeface.BOLD); title.setPadding(18,18,12,4); root.addView(title);
        TextView subtitle = label("Parametric 3D modeling · Sculta-Pipe", 12, Color.rgb(155,171,190)); subtitle.setPadding(18,0,12,12); root.addView(subtitle);
        preview = new ImageView(this); preview.setBackgroundColor(Color.rgb(25,34,47)); preview.setScaleType(ImageView.ScaleType.FIT_CENTER);
        root.addView(preview, new LinearLayout.LayoutParams(-1, 0, 1.0f));
        TextView codeLabel = label("SCRIPT", 11, Color.rgb(130,156,185)); codeLabel.setPadding(16,12,8,4); root.addView(codeLabel);
        source = new EditText(this); source.setTextColor(Color.rgb(225,235,246)); source.setHintTextColor(Color.GRAY); source.setTextSize(13); source.setTypeface(Typeface.MONOSPACE); source.setGravity(Gravity.TOP|Gravity.START); source.setPadding(14,12,14,12); source.setBackgroundColor(Color.rgb(25,34,47)); source.setMinLines(7); source.setMaxLines(12); source.setInputType(0x00080001|0x00020000);
        LinearLayout.LayoutParams editorParams = new LinearLayout.LayoutParams(-1, 0, 0.9f); editorParams.setMargins(12,0,12,8); root.addView(source,editorParams);
        status = label("Siap", 12, Color.rgb(160,180,202)); status.setPadding(16,4,16,6); root.addView(status);
        LinearLayout actions = new LinearLayout(this); actions.setPadding(10,4,10,12); actions.setOrientation(LinearLayout.HORIZONTAL);
        Button example = button("Contoh"); example.setOnClickListener(v -> source.setText(SAMPLE)); actions.addView(example,weight());
        Button export = button("Ekspor"); export.setOnClickListener(v -> chooseExport()); actions.addView(export,weight());
        Button run = button("Jalankan ▶"); run.setTextColor(Color.WHITE); run.setBackgroundTintList(android.content.res.ColorStateList.valueOf(Color.rgb(44,115,213))); run.setOnClickListener(v -> runScript()); actions.addView(run,weight());
        root.addView(actions); setContentView(root);
    }
    private LinearLayout.LayoutParams weight() { LinearLayout.LayoutParams p = new LinearLayout.LayoutParams(0,52,1); p.setMargins(4,0,4,0); return p; }
    private TextView label(String text,int size,int color) { TextView t=new TextView(this); t.setText(text); t.setTextSize(size); t.setTextColor(color); return t; }
    private Button button(String text) { Button b=new Button(this); b.setText(text); b.setTextSize(12); return b; }

    private void runScript() {
        final String code=source.getText().toString(); status.setText("Membangun model…");
        worker.execute(() -> {
            try {
                JSONObject result=Engine.evaluate(code);
                runOnUiThread(() -> {
                    if (!result.optBoolean("ok")) { status.setText(result.optString("error","Skrip gagal")); return; }
                    byte[] png=android.util.Base64.decode(result.optString("preview"),android.util.Base64.DEFAULT);
                    preview.setImageBitmap(BitmapFactory.decodeByteArray(png,0,png.length));
                    JSONObject obs=result.optJSONObject("observation");
                    status.setText(obs == null ? "Model berhasil dibuat" : obs.toString());
                });
            } catch (Exception e) { runOnUiThread(() -> status.setText("Error: "+e.getMessage())); }
        });
    }
    private void chooseExport() {
        final String[] formats={"GLB (untuk 3D/viewer)","STL (untuk 3D print)","OBJ","3MF","STEP (CAD)"};
        final String[] exts={"glb","stl","obj","3mf","step"};
        new android.app.AlertDialog.Builder(this).setTitle("Ekspor model").setItems(formats,(d,which)->prepareExport(exts[which])).show();
    }
    private void prepareExport(String ext) {
        status.setText("Menyiapkan ."+ext+"…");
        worker.execute(() -> {
            try {
                JSONObject result=Engine.export(ext);
                if (!result.optBoolean("ok")) throw new IllegalStateException(result.optString("error"));
                pendingData=result.getString("data"); pendingExtension=ext;
                runOnUiThread(() -> { Intent i=new Intent(Intent.ACTION_CREATE_DOCUMENT); i.setType(mime(ext)); i.putExtra(Intent.EXTRA_TITLE,"sculta-model."+ext); startActivityForResult(i,SAVE_MODEL); });
            } catch(Exception e) { runOnUiThread(()->status.setText("Ekspor gagal: "+e.getMessage())); }
        });
    }
    private String mime(String ext) { if(ext.equals("glb"))return "model/gltf-binary"; if(ext.equals("stl"))return "model/stl"; if(ext.equals("obj"))return "text/plain"; if(ext.equals("3mf"))return "application/vnd.ms-3mfdocument"; return "application/step"; }
    @Override protected void onActivityResult(int request,int result,Intent data) {
        super.onActivityResult(request,result,data);
        if(request==SAVE_MODEL && result==RESULT_OK && data!=null && pendingData!=null) {
            try(OutputStream out=getContentResolver().openOutputStream(data.getData())) { out.write(android.util.Base64.decode(pendingData,android.util.Base64.DEFAULT)); status.setText("Tersimpan sebagai ."+pendingExtension); }
            catch(Exception e) { status.setText("Gagal menyimpan: "+e.getMessage()); }
        }
    }
}
