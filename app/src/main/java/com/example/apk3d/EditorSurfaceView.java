package com.example.apk3d;

import android.content.Context;
import android.util.AttributeSet;
import android.view.MotionEvent;

import com.example.apk3d.renderer.GlRenderer;

import org.json.JSONArray;
import org.json.JSONObject;

/** Viewport 3D: orbit/zoom/pan, picking objek & elemen, drag transform. */
public class EditorSurfaceView extends android.opengl.GLSurfaceView {

    private final MainActivity activity;
    private final GlRenderer renderer;

    private float lastX, lastY;
    private float pinchStart = -1f;
    private boolean moved;

    public EditorSurfaceView(Context c, MainActivity a) {
        super(c);
        this.activity = a;
        setEGLContextClientVersion(3);
        renderer = new GlRenderer();
        setRenderer(renderer);
        setRenderMode(RENDERMODE_CONTINUOUSLY);
    }

    public EditorSurfaceView(Context c, AttributeSet attrs, MainActivity a) {
        this(c, a);
    }

    @Override
    public boolean onTouchEvent(MotionEvent e) {
        int action = e.getActionMasked();
        int count = e.getPointerCount();

        if (action == MotionEvent.ACTION_DOWN) {
            lastX = e.getX(0); lastY = e.getY(0);
            pinchStart = -1f;
            moved = false;
            return true;
        }

        if (action == MotionEvent.ACTION_MOVE) {
            if (count >= 2) {
                float dx = e.getX(0) - e.getX(1);
                float dy = e.getY(0) - e.getY(1);
                float d = (float) Math.hypot(dx, dy);
                if (pinchStart > 0f) renderer.zoom(pinchStart / Math.max(d, 1f));
                pinchStart = d;
                moved = true;
            } else {
                float dx = e.getX(0) - lastX;
                float dy = e.getY(0) - lastY;
                if (activity != null && activity.isTransformMode()) {
                    activity.applyTransformDrag(dx, dy);
                } else if (e.getPointerCount() > 0 && e.isButtonPressed(MotionEvent.BUTTON_SECONDARY)) {
                    renderer.pan(dx, dy);
                } else {
                    renderer.orbit(-dx * 0.008f, -dy * 0.008f);
                }
                moved = true;
            }
            lastX = e.getX(0); lastY = e.getY(0);
            return true;
        }

        if (action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_POINTER_UP) {
            if (!moved && count == 1) pick(e.getX(0), e.getY(0));
            pinchStart = -1f;
            return true;
        }
        return super.onTouchEvent(e);
    }

    /** Klik: raycast untuk memilih objek / elemen geometri. */
    private void pick(float x, float y) {
        try {
            Math3D.M4 inv = renderer.getViewProj().invert();
            float nx = x / Math.max(1f, (float) getWidth());
            float ny = 1f - y / Math.max(1f, (float) getHeight());
            Math3D.V3[] ray = Math3D.screenRay(nx, ny, inv);
            Math3D.V3 ro = ray[0], rd = ray[1];

            JSONObject scene = Engine.scene();
            JSONArray objects = scene.optJSONArray("objects");
            if (objects == null) return;

            float best = Float.MAX_VALUE;
            int bestId = -1;
            int[] bestTri = null;

            for (int i = 0; i < objects.length(); i++) {
                JSONObject o = objects.optJSONObject(i);
                if (o == null || !"mesh".equals(o.optString("type", ""))) continue;
                if (!o.optBoolean("visible", true)) continue;
                int id = o.optInt("id", -1);
                JSONObject g = Engine.geometry(id);
                JSONArray pos = g.optJSONArray("positions");
                JSONArray idx = g.optJSONArray("indices");
                if (pos == null || idx == null) continue;
                for (int t = 0; t + 2 < idx.length(); t += 3) {
                    int ia = idx.optInt(t), ib = idx.optInt(t + 1), ic = idx.optInt(t + 2);
                    Math3D.V3 a = vertex(pos, ia), b = vertex(pos, ib), c = vertex(pos, ic);
                    Float dist = Math3D.rayTriangle(ro, rd, a, b, c);
                    if (dist != null && dist < best) {
                        best = dist; bestId = id; bestTri = new int[]{ia, ib, ic};
                    }
                }
            }

            if (bestId < 0) {
                Engine.tool("clear_selection");
                activity.refreshAll();
                return;
            }

            Engine.toolText("select_object", new JSONObject().put("target", String.valueOf(bestId)));
            JSONObject view = Engine.viewState();
            if ("edit".equals(view.optString("mode")) && bestTri != null) {
                String el = view.optString("element", "face");
                JSONArray sel = new JSONArray();
                if ("vertex".equals(el)) {
                    // Vertex terdekat ke titik impact
                    Math3D.V3 hit = ro.add(rd.mul(best));
                    int nearest = bestTri[0];
                    float nd = vertex(Engine.geometry(bestId).optJSONArray("positions"), nearest).sub(hit).len();
                    for (int v : bestTri) {
                        float d = vertex(Engine.geometry(bestId).optJSONArray("positions"), v).sub(hit).len();
                        if (d < nd) { nd = d; nearest = v; }
                    }
                    sel.put(nearest);
                } else if ("edge".equals(el)) {
                    sel.put(0); // edge pertama; disempurnakan dengan gesture drag
                } else {
                    // Indeks triangle sebagai aproksimasi face (lihat README).
                    sel.put(bestTri[0]);
                }
                Engine.toolText("select_geometry", new JSONObject().put("indices", sel));
            }
            activity.refreshAll();
        } catch (Exception ex) {
            android.util.Log.e("APK3D", "pick failed", ex);
        }
    }

    private static Math3D.V3 vertex(JSONArray p, int i) {
        return new Math3D.V3((float) p.optDouble(i * 3, 0),
                             (float) p.optDouble(i * 3 + 1, 0),
                             (float) p.optDouble(i * 3 + 2, 0));
    }
}
