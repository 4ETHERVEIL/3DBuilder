package com.example.apk3d;

/** Utilitas matriks/vektor 4x4 (column-major) untuk kamera, proyeksi, dan picking. */
public final class Math3D {
    private Math3D() {}

    public static final class V3 {
        public float x, y, z;
        public V3() {}
        public V3(float x, float y, float z) { this.x = x; this.y = y; this.z = z; }
        public V3 add(V3 o) { return new V3(x + o.x, y + o.y, z + o.z); }
        public V3 sub(V3 o) { return new V3(x - o.x, y - o.y, z - o.z); }
        public V3 mul(float s) { return new V3(x * s, y * s, z * s); }
        public float dot(V3 o) { return x * o.x + y * o.y + z * o.z; }
        public V3 cross(V3 o) {
            return new V3(y * o.z - z * o.y, z * o.x - x * o.z, x * o.y - y * o.x);
        }
        public float len() { return (float) Math.sqrt(dot(this)); }
        public V3 norm() {
            float l = len();
            return l < 1e-8f ? new V3() : mul(1f / l);
        }
        public V3 lerp(V3 o, float t) {
            return new V3(x + (o.x - x) * t, y + (o.y - y) * t, z + (o.z - z) * t);
        }
    }

    public static final class M4 {
        public final float[] m = new float[16];

        public static M4 identity() {
            M4 r = new M4();
            r.m[0] = r.m[5] = r.m[10] = r.m[15] = 1f;
            return r;
        }

        public static M4 multiply(M4 a, M4 b) {
            M4 r = new M4();
            for (int c = 0; c < 4; c++) {
                for (int row = 0; row < 4; row++) {
                    r.m[c * 4 + row] =
                        a.m[0 * 4 + row] * b.m[c * 4 + 0] +
                        a.m[1 * 4 + row] * b.m[c * 4 + 1] +
                        a.m[2 * 4 + row] * b.m[c * 4 + 2] +
                        a.m[3 * 4 + row] * b.m[c * 4 + 3];
                }
            }
            return r;
        }

        public static M4 perspective(float fovyDeg, float aspect, float near, float far) {
            M4 r = new M4();
            float f = 1f / (float) Math.tan(Math.toRadians(fovyDeg) / 2f);
            float nf = 1f / (near - far);
            r.m[0] = f / aspect;
            r.m[5] = f;
            r.m[10] = (far + near) * nf;
            r.m[11] = -1f;
            r.m[14] = 2f * far * near * nf;
            return r;
        }

        public static M4 ortho(float left, float right, float bottom, float top, float near, float far) {
            M4 r = new M4();
            r.m[0] = 2f / (right - left);
            r.m[5] = 2f / (top - bottom);
            r.m[10] = -2f / (far - near);
            r.m[12] = -(right + left) / (right - left);
            r.m[13] = -(top + bottom) / (top - bottom);
            r.m[14] = -(far + near) / (far - near);
            r.m[15] = 1f;
            return r;
        }

        public static M4 lookAt(V3 eye, V3 center, V3 up) {
            V3 z = eye.sub(center).norm();
            V3 x = up.cross(z).norm();
            if (x.len() < 1e-6f) x = new V3(1, 0, 0);
            V3 y = z.cross(x);
            M4 r = new M4();
            r.m[0] = x.x; r.m[1] = y.x; r.m[2] = z.x; r.m[3] = 0;
            r.m[4] = x.y; r.m[5] = y.y; r.m[6] = z.y; r.m[7] = 0;
            r.m[8] = x.z; r.m[9] = y.z; r.m[10] = z.z; r.m[11] = 0;
            r.m[12] = -x.dot(eye); r.m[13] = -y.dot(eye); r.m[14] = -z.dot(eye); r.m[15] = 1;
            return r;
        }

        /** Transformasi titik homogen (w != 0). */
        public V3 transformPoint(V3 p) {
            float w = m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15];
            float x = m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12];
            float y = m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13];
            float z = m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14];
            if (Math.abs(w) < 1e-8f) return new V3(x, y, z);
            return new V3(x / w, y / w, z / w);
        }

        public M4 invert() {
            final float[] a = m;
            float a00 = a[0], a01 = a[1], a02 = a[2], a03 = a[3];
            float a10 = a[4], a11 = a[5], a12 = a[6], a13 = a[7];
            float a20 = a[8], a21 = a[9], a22 = a[10], a23 = a[11];
            float a30 = a[12], a31 = a[13], a32 = a[14], a33 = a[15];
            float b00 = a00 * a11 - a01 * a10, b01 = a00 * a12 - a02 * a10;
            float b02 = a00 * a13 - a03 * a10, b03 = a01 * a12 - a02 * a11;
            float b04 = a01 * a13 - a03 * a11, b05 = a02 * a13 - a03 * a12;
            float b06 = a20 * a31 - a21 * a30, b07 = a20 * a32 - a22 * a30;
            float b08 = a20 * a33 - a23 * a30, b09 = a21 * a32 - a22 * a31;
            float b10 = a21 * a33 - a23 * a31, b11 = a22 * a33 - a23 * a32;
            float det = b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06;
            M4 r = new M4();
            if (Math.abs(det) < 1e-12f) return r;
            det = 1f / det;
            r.m[0] = (a11 * b11 - a12 * b10 + a13 * b09) * det;
            r.m[1] = (a02 * b10 - a01 * b11 - a03 * b09) * det;
            r.m[2] = (a31 * b05 - a32 * b04 + a33 * b03) * det;
            r.m[3] = (a22 * b04 - a21 * b05 - a23 * b03) * det;
            r.m[4] = (a12 * b08 - a10 * b11 - a13 * b07) * det;
            r.m[5] = (a00 * b11 - a02 * b08 + a03 * b07) * det;
            r.m[6] = (a32 * b02 - a30 * b05 - a33 * b01) * det;
            r.m[7] = (a20 * b05 - a22 * b02 + a23 * b01) * det;
            r.m[8] = (a10 * b10 - a11 * b08 + a13 * b06) * det;
            r.m[9] = (a01 * b08 - a00 * b10 - a03 * b06) * det;
            r.m[10] = (a30 * b04 - a31 * b02 + a33 * b00) * det;
            r.m[11] = (a21 * b02 - a20 * b04 - a23 * b00) * det;
            r.m[12] = (a11 * b07 - a10 * b09 - a12 * b06) * det;
            r.m[13] = (a00 * b09 - a01 * b07 + a02 * b06) * det;
            r.m[14] = (a31 * b01 - a30 * b03 - a32 * b00) * det;
            r.m[15] = (a20 * b03 - a21 * b01 + a22 * b00) * det;
            return r;
        }
    }

    /** Ray dari koordinat layar (0..1) dengan matriks inverse view-projection. */
    public static V3[] screenRay(float nx, float ny, M4 invViewProj) {
        V3 near = invViewProj.transformPoint(new V3(nx * 2f - 1f, ny * 2f - 1f, -1f));
        V3 far = invViewProj.transformPoint(new V3(nx * 2f - 1f, ny * 2f - 1f, 1f));
        return new V3[]{near, far.sub(near).norm()};
    }

    /** Intersections ray-triangle (Möller-Trumbore). null jika tidak kena. */
    public static Float rayTriangle(V3 ro, V3 rd, V3 a, V3 b, V3 c) {
        V3 e1 = b.sub(a), e2 = c.sub(a);
        V3 p = rd.cross(e2);
        float det = e1.dot(p);
        if (Math.abs(det) < 1e-7f) return null;
        float inv = 1f / det;
        V3 t = ro.sub(a);
        float u = t.dot(p) * inv;
        if (u < 0f || u > 1f) return null;
        V3 q = t.cross(e1);
        float v = rd.dot(q) * inv;
        if (v < 0f || u + v > 1f) return null;
        float dist = e2.dot(q) * inv;
        return dist > 1e-5f ? dist : null;
    }
}
