package com.example.apk3d.renderer;

import android.opengl.GLES30;
import android.opengl.GLSurfaceView;

import com.example.apk3d.Engine;
import com.example.apk3d.Math3D;

import org.json.JSONArray;
import org.json.JSONException;
import org.json.JSONObject;

import java.nio.FloatBuffer;
import java.nio.IntBuffer;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.List;
import java.util.Map;
import java.util.Set;

/** Renderer OpenGL ES 3.0: grid, mesh, highlight, kamera orbit/ortho. */
public class GlRenderer implements GLSurfaceView.Renderer {

    private static final String VS =
        "#version 300 es\n" +
        "in vec3 aPosition;\n" +
        "in vec3 aNormal;\n" +
        "uniform mat4 uViewProj;\n" +
        "out vec3 vNormal;\n" +
        "out vec3 vWorld;\n" +
        "void main() {\n" +
        "  vNormal = aNormal;\n" +
        "  vWorld = aPosition;\n" +
        "  gl_Position = uViewProj * vec4(aPosition, 1.0);\n" +
        "}\n";

    private static final String FS =
        "#version 300 es\n" +
        "precision mediump float;\n" +
        "in vec3 vNormal;\n" +
        "in vec3 vWorld;\n" +
        "uniform vec3 uColor;\n" +
        "uniform float uMetal;\n" +
        "uniform float uRough;\n" +
        "uniform float uOpacity;\n" +
        "uniform vec3 uLightDir;\n" +
        "uniform vec3 uLightColor;\n" +
        "uniform vec3 uAmbient;\n" +
        "uniform float uFlat;\n" +
        "out vec4 fragColor;\n" +
        "void main() {\n" +
        "  vec3 n = normalize(vNormal);\n" +
        "  if (!gl_FrontFacing) n = -n;\n" +
        "  if (uFlat > 0.5) n = normalize(cross(dFdx(vWorld), dFdy(vWorld)));\n" +
        "  vec3 l = normalize(uLightDir);\n" +
        "  float diff = max(dot(n, l), 0.0);\n" +
        "  vec3 viewDir = vec3(0.0, 0.0, 1.0);\n" +
        "  vec3 h = normalize(l + viewDir);\n" +
        "  float shininess = mix(6.0, 120.0, 1.0 - uRough);\n" +
        "  float spec = pow(max(dot(n, h), 0.0), shininess) * mix(0.05, 0.85, uMetal);\n" +
        "  vec3 col = uColor * (uAmbient + diff * uLightColor) + vec3(spec) * uLightColor;\n" +
        "  fragColor = vec4(col, uOpacity);\n" +
        "}\n";

    private static final class GpuMesh {
        int pos, norm, idx, lineIdx;
        int indexCount, lineCount;
        long revision;
    }

    private int program;
    private int aPosition, aNormal;
    private int uViewProj, uColor, uMetal, uRough, uOpacity;
    private int uLightDir, uLightColor, uAmbient, uFlat;

    private final Map<Integer, GpuMesh> cache = new HashMap<>();
    private GpuMesh gridMesh;
    private long lastRevision = -1;

    private String shading = "shaded";
    private String view = "perspective";
    private String lastView = "";
    private boolean ortho = false;
    private boolean showGrid = true;
    private float[] background = {0.08f, 0.09f, 0.12f};

    private float yaw = 0.65f, pitch = 0.5f, distance = 4.8f;
    private final Math3D.V3 target = new Math3D.V3(0, 0, 0);
    private float aspect = 1f;
    private volatile Math3D.M4 viewProjMatrix = Math3D.M4.identity();

    private int selectedId = -1;
    private JSONObject selection = new JSONObject();
    private final float[] lightColor = {1f, 0.96f, 0.9f};
    private float lightIntensity = 1f;
    private final float[] ambient = {0.32f, 0.34f, 0.4f};

    // ---------- Inisialisasi ----------

    @Override
    public void onSurfaceCreated(javax.microedition.khronos.egl.EGLConfig config,
                                 javax.microedition.khronos.opengles.GL10 gl) {
        GLES30.glClearColor(background[0], background[1], background[2], 1f);
        program = buildProgram(VS, FS);
        aPosition = GLES30.glGetAttribLocation(program, "aPosition");
        aNormal = GLES30.glGetAttribLocation(program, "aNormal");
        uViewProj = GLES30.glGetUniformLocation(program, "uViewProj");
        uColor = GLES30.glGetUniformLocation(program, "uColor");
        uMetal = GLES30.glGetUniformLocation(program, "uMetal");
        uRough = GLES30.glGetUniformLocation(program, "uRough");
        uOpacity = GLES30.glGetUniformLocation(program, "uOpacity");
        uLightDir = GLES30.glGetUniformLocation(program, "uLightDir");
        uLightColor = GLES30.glGetUniformLocation(program, "uLightColor");
        uAmbient = GLES30.glGetUniformLocation(program, "uAmbient");
        uFlat = GLES30.glGetUniformLocation(program, "uFlat");

        GLES30.glEnable(GLES30.GL_DEPTH_TEST);
        GLES30.glDisable(GLES30.GL_CULL_FACE);
        GLES30.glEnable(GLES30.GL_BLEND);
        GLES30.glBlendFunc(GLES30.GL_SRC_ALPHA, GLES30.GL_ONE_MINUS_SRC_ALPHA);

        gridMesh = buildGrid();
    }

    @Override
    public void onSurfaceChanged(javax.microedition.khronos.opengles.GL10 gl, int w, int h) {
        GLES30.glViewport(0, 0, w, h);
        aspect = h == 0 ? 1f : (float) w / h;
    }

    private static int compile(int type, String src) {
        int shader = GLES30.glCreateShader(type);
        GLES30.glShaderSource(shader, src);
        GLES30.glCompileShader(shader);
        int[] ok = new int[1];
        GLES30.glGetShaderiv(shader, GLES30.GL_COMPILE_STATUS, ok, 0);
        if (ok[0] == 0) {
            String log = GLES30.glGetShaderInfoLog(shader);
            GLES30.glDeleteShader(shader);
            throw new RuntimeException("Shader compile error: " + log);
        }
        return shader;
    }

    private static int buildProgram(String vs, String fs) {
        int v = compile(GLES30.GL_VERTEX_SHADER, vs);
        int f = compile(GLES30.GL_FRAGMENT_SHADER, fs);
        int p = GLES30.glCreateProgram();
        GLES30.glAttachShader(p, v);
        GLES30.glAttachShader(p, f);
        GLES30.glLinkProgram(p);
        int[] ok = new int[1];
        GLES30.glGetProgramiv(p, GLES30.GL_LINK_STATUS, ok, 0);
        if (ok[0] == 0) throw new RuntimeException("Program link error: " + GLES30.glGetProgramInfoLog(p));
        GLES30.glDeleteShader(v);
        GLES30.glDeleteShader(f);
        return p;
    }

    // ---------- Upload geometry ----------

    private static int buffer(FloatBuffer data, int target) {
        int[] out = new int[1];
        GLES30.glGenBuffers(1, out, 0);
        GLES30.glBindBuffer(target, out[0]);
        GLES30.glBufferData(target, data.capacity() * 4, data, GLES30.GL_STATIC_DRAW);
        return out[0];
    }

    private static int ibuffer(IntBuffer data) {
        int[] out = new int[1];
        GLES30.glGenBuffers(1, out, 0);
        GLES30.glBindBuffer(GLES30.GL_ELEMENT_ARRAY_BUFFER, out[0]);
        GLES30.glBufferData(GLES30.GL_ELEMENT_ARRAY_BUFFER, data.capacity() * 4, data, GLES30.GL_STATIC_DRAW);
        return out[0];
    }

    private static float[] floats(JSONArray a) throws JSONException {
        float[] r = new float[a.length()];
        for (int i = 0; i < a.length(); i++) r[i] = (float) a.optDouble(i, 0.0);
        return r;
    }

    private static int[] ints(JSONArray a) throws JSONException {
        int[] r = new int[a.length()];
        for (int i = 0; i < a.length(); i++) r[i] = a.optInt(i, 0);
        return r;
    }

    private static int[] lineIndices(int[] tri) {
        Set<Long> seen = new HashSet<>();
        List<Integer> out = new ArrayList<>();
        for (int i = 0; i + 2 < tri.length; i += 3) {
            int a = tri[i], b = tri[i + 1], c = tri[i + 2];
            addEdge(seen, out, a, b);
            addEdge(seen, out, b, c);
            addEdge(seen, out, c, a);
        }
        int[] r = new int[out.size()];
        for (int i = 0; i < r.length; i++) r[i] = out.get(i);
        return r;
    }

    private static void addEdge(Set<Long> seen, List<Integer> out, int a, int b) {
        if (a == b) return;
        int lo = Math.min(a, b), hi = Math.max(a, b);
        long key = ((long) lo << 32) | (hi & 0xffffffffL);
        if (seen.add(key)) { out.add(lo); out.add(hi); }
    }

    private GpuMesh upload(JSONObject g, long revision) {
        try {
            GpuMesh m = new GpuMesh();
            float[] pos = floats(g.getJSONArray("positions"));
            float[] nor = floats(g.getJSONArray("normals"));
            int[] idx = ints(g.getJSONArray("indices"));
            if (nor.length != pos.length) nor = new float[pos.length];
            m.pos = buffer(FloatBuffer.wrap(pos), GLES30.GL_ARRAY_BUFFER);
            m.norm = buffer(FloatBuffer.wrap(nor), GLES30.GL_ARRAY_BUFFER);
            m.idx = ibuffer(IntBuffer.wrap(idx));
            m.indexCount = idx.length;
            int[] lines = lineIndices(idx);
            m.lineIdx = ibuffer(IntBuffer.wrap(lines));
            m.lineCount = lines.length;
            m.revision = revision;
            return m;
        } catch (JSONException e) {
            throw new RuntimeException("Geometry parse error", e);
        }
    }

    private GpuMesh buildGrid() {
        List<Float> p = new ArrayList<>();
        List<Float> n = new ArrayList<>();
        final int half = 10;
        for (int i = -half; i <= half; i++) {
            p.add((float) i); p.add(0f); p.add((float) -half);
            p.add((float) i); p.add(0f); p.add((float) half);
            p.add((float) -half); p.add(0f); p.add((float) i);
            p.add((float) half); p.add(0f); p.add((float) i);
            for (int k = 0; k < 4; k++) { n.add(0f); n.add(1f); n.add(0f); }
        }
        float[] pa = new float[p.size()], na = new float[n.size()];
        for (int i = 0; i < pa.length; i++) pa[i] = p.get(i);
        for (int i = 0; i < na.length; i++) na[i] = n.get(i);
        GpuMesh g = new GpuMesh();
        g.pos = buffer(FloatBuffer.wrap(pa), GLES30.GL_ARRAY_BUFFER);
        g.norm = buffer(FloatBuffer.wrap(na), GLES30.GL_ARRAY_BUFFER);
        g.indexCount = pa.length / 3;
        g.revision = 0;
        return g;
    }

    // ---------- Frame ----------

    @Override
    public void onDrawFrame(javax.microedition.khronos.opengles.GL10 gl) {
        syncState();

        GLES30.glClearColor(background[0], background[1], background[2], 1f);
        GLES30.glClear(GLES30.GL_COLOR_BUFFER_BIT | GLES30.GL_DEPTH_BUFFER_BIT);
        GLES30.glUseProgram(program);
        computeCamera();
        GLES30.glUniformMatrix4fv(uViewProj, 1, false, viewProjMatrix.m, 0);
        GLES30.glUniform3f(uLightDir, 0.4f, 1f, 0.3f);
        GLES30.glUniform3f(uLightColor,
            lightColor[0] * lightIntensity, lightColor[1] * lightIntensity, lightColor[2] * lightIntensity);
        GLES30.glUniform3f(uAmbient, ambient[0], ambient[1], ambient[2]);

        if (showGrid) drawGrid();

        boolean wireOnly = "wireframe".equals(shading);
        JSONObject scene = Engine.scene();
        JSONArray objects = scene.optJSONArray("objects");
        if (objects != null) {
            for (int i = 0; i < objects.length(); i++) {
                JSONObject o = objects.optJSONObject(i);
                if (o == null) continue;
                String kind = o.optString("type", "mesh");
                if (!"mesh".equals(kind) || !o.optBoolean("visible", true)) continue;
                int id = o.optInt("id", -1);
                GpuMesh m = getMesh(id);
                if (m == null) continue;
                JSONObject mat = Engine.material(id);
                float[] col = toFloats(mat.optJSONArray("color"), new float[]{0.35f, 0.68f, 0.95f});
                float metal = (float) mat.optDouble("metalness", 0.1);
                float rough = (float) mat.optDouble("roughness", 0.6);
                float opacity = (float) mat.optDouble("opacity", 1.0);
                boolean wire = mat.optBoolean("wireframe", false);
                setMaterialUniforms(col, metal, rough, opacity, false);
                if (wireOnly || wire) {
                    drawElements(m, GLES30.GL_LINES, m.lineIdx, m.lineCount);
                } else {
                    drawElements(m, GLES30.GL_TRIANGLES, m.idx, m.indexCount);
                }
            }
        }

        drawHighlight();
    }

    private void syncState() {
        try {
            JSONObject s = Engine.viewState();
            shading = s.optString("shading", "shaded");
            String newView = s.optString("view", "perspective");
            if (!newView.equals(lastView)) { applyViewPreset(newView); lastView = newView; }
            ortho = s.optBoolean("ortho", false);
            showGrid = s.optBoolean("grid", true);
            JSONArray bg = s.optJSONArray("background");
            if (bg != null && bg.length() >= 3) {
                background[0] = (float) bg.optDouble(0, 0.08);
                background[1] = (float) bg.optDouble(1, 0.09);
                background[2] = (float) bg.optDouble(2, 0.12);
            }
            selection = Engine.selection();
            JSONObject scene = Engine.scene();
            selectedId = scene.optInt("selected", -1);

            // Cahaya dari scene (sun/ambient pertama)
            JSONArray objs = scene.optJSONArray("objects");
            lightIntensity = 1f;
            if (objs != null) {
                for (int i = 0; i < objs.length(); i++) {
                    JSONObject o = objs.optJSONObject(i);
                    if (o == null) continue;
                    String k = o.optString("type", "");
                    if ("sun".equals(k)) {
                        float[] c = toFloats(o.optJSONArray("color"), lightColor);
                        System.arraycopy(c, 0, lightColor, 0, 3);
                        break;
                    }
                }
            }
            long rev = Engine.nativeRevision();
            if (rev != lastRevision) { cache.clear(); lastRevision = rev; }
        } catch (Exception ignored) {
            // Render tetap jalan walau state gagal dibaca.
        }
    }

    private GpuMesh getMesh(int id) {
        GpuMesh m = cache.get(id);
        if (m != null) return m;
        m = upload(Engine.geometry(id), Engine.nativeRevision());
        cache.put(id, m);
        return m;
    }

    private void setMaterialUniforms(float[] c, float metal, float rough, float opacity, boolean flat) {
        GLES30.glUniform3f(uColor, c[0], c[1], c[2]);
        GLES30.glUniform1f(uMetal, metal);
        GLES30.glUniform1f(uRough, rough);
        GLES30.glUniform1f(uOpacity, opacity);
        GLES30.glUniform1f(uFlat, flat ? 1f : 0f);
    }

    private void bindMesh(GpuMesh m) {
        GLES30.glBindBuffer(GLES30.GL_ARRAY_BUFFER, m.pos);
        GLES30.glEnableVertexAttribArray(aPosition);
        GLES30.glVertexAttribPointer(aPosition, 3, GLES30.GL_FLOAT, false, 0, 0);
        GLES30.glBindBuffer(GLES30.GL_ARRAY_BUFFER, m.norm);
        GLES30.glEnableVertexAttribArray(aNormal);
        GLES30.glVertexAttribPointer(aNormal, 3, GLES30.GL_FLOAT, false, 0, 0);
    }

    private void drawElements(GpuMesh m, int mode, int idxBuf, int count) {
        if (count == 0) return;
        bindMesh(m);
        GLES30.glBindBuffer(GLES30.GL_ELEMENT_ARRAY_BUFFER, idxBuf);
        GLES30.glDrawElements(mode, count, GLES30.GL_UNSIGNED_INT, 0);
    }

    private void drawGrid() {
        setMaterialUniforms(new float[]{0.28f, 0.30f, 0.36f}, 0f, 1f, 0.55f, false);
        bindMesh(gridMesh);
        GLES30.glDisable(GLES30.GL_DEPTH_TEST);
        GLES30.glDrawArrays(GLES30.GL_LINES, 0, gridMesh.indexCount);
        GLES30.glEnable(GLES30.GL_DEPTH_TEST);
    }

    private void drawHighlight() {
        if (selectedId < 0) return;
        GpuMesh m = getMesh(selectedId);
        if (m == null) return;
        GLES30.glDisable(GLES30.GL_DEPTH_TEST);
        String mode = selection.optString("mode", "object");
        if ("edit".equals(mode)) {
            // Vertex
            JSONArray verts = selection.optJSONArray("vertices");
            if (verts != null && verts.length() > 0) {
                setMaterialUniforms(new float[]{1f, 0.85f, 0.2f}, 0f, 1f, 1f, false);
                bindMesh(m);
                GLES30.glBindBuffer(GLES30.GL_ARRAY_BUFFER, m.pos);
                GLES30.glVertexAttribPointer(aPosition, 3, GLES30.GL_FLOAT, false, 0, 0);
                for (int i = 0; i < verts.length(); i++) {
                    int v = verts.optInt(i, -1);
                    if (v >= 0) GLES30.glDrawArrays(GLES30.GL_POINTS, v, 1);
                }
            }
            // Face / edge: wireframe kuning
            JSONArray faces = selection.optJSONArray("faces");
            JSONArray edges = selection.optJSONArray("edges");
            boolean has = (faces != null && faces.length() > 0) || (edges != null && edges.length() > 0);
            if (has) {
                setMaterialUniforms(new float[]{1f, 0.82f, 0.15f}, 0f, 1f, 1f, false);
                drawElements(m, GLES30.GL_LINES, m.lineIdx, m.lineCount);
            }
        } else {
            setMaterialUniforms(new float[]{0.2f, 1f, 0.85f}, 0f, 1f, 0.9f, false);
            drawElements(m, GLES30.GL_LINES, m.lineIdx, m.lineCount);
        }
        GLES30.glEnable(GLES30.GL_DEPTH_TEST);
    }

    // ---------- Kamera ----------

    private void computeCamera() {
        float cp = (float) Math.cos(pitch), sp = (float) Math.sin(pitch);
        float cy = (float) Math.cos(yaw), sy = (float) Math.sin(yaw);
        Math3D.V3 eye = new Math3D.V3(
            target.x + distance * sy * cp,
            target.y + distance * sp,
            target.z + distance * cy * cp
        );
        Math3D.M4 proj = ortho
            ? Math3D.M4.ortho(-distance * 0.5f * aspect, distance * 0.5f * aspect,
                              -distance * 0.5f, distance * 0.5f, 0.1f, 100f)
            : Math3D.M4.perspective(45f, aspect, 0.1f, 100f);
        Math3D.M4 view = Math3D.M4.lookAt(eye, target, new Math3D.V3(0, 1, 0));
        viewProjMatrix = Math3D.M4.multiply(proj, view);
    }

    private void applyViewPreset(String v) {
        switch (v) {
            case "front": yaw = 0f; pitch = 0f; break;
            case "back": yaw = (float) Math.PI; pitch = 0f; break;
            case "right": yaw = (float) (Math.PI / 2); pitch = 0f; break;
            case "left": yaw = (float) (-Math.PI / 2); pitch = 0f; break;
            case "top": yaw = 0f; pitch = (float) (Math.PI / 2 - 0.001); break;
            case "bottom": yaw = 0f; pitch = (float) (-Math.PI / 2 + 0.001); break;
            default: yaw = 0.65f; pitch = 0.5f; break;
        }
    }

    public void orbit(float dyaw, float dpitch) {
        yaw += dyaw;
        pitch = Math.max(-1.55f, Math.min(1.55f, pitch + dpitch));
    }

    public void zoom(float factor) {
        distance = Math.max(1f, Math.min(40f, distance * factor));
    }

    public void pan(float dx, float dy) {
        float s = distance * 0.002f;
        target.x -= dx * s;
        target.y += dy * s;
    }

    public Math3D.M4 getViewProj() {
        computeCamera();
        return viewProjMatrix;
    }

    private static float[] toFloats(JSONArray a, float[] fallback) {
        if (a == null || a.length() < 3) return fallback;
        return new float[]{(float) a.optDouble(0, 0), (float) a.optDouble(1, 0), (float) a.optDouble(2, 0)};
    }
}
