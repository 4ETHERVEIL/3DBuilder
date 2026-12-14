# APK3D — Editor model 3D ala Blender + MCP (Android)

Proyek **source** Android: UI **Java** + engine **Rust** lewat **JNI**. Aplikasi ini
juga menjadi **MCP server** (JSON-RPC 2.0 lewat HTTP) sehingga AI klien bisa
mengontrol scene secara langsung.

> **Catatan penting:** sesuai permintaan, **APK tidak dibangun di sini**. Anda yang
> melakukan build APK di Android Studio. Repository ini hanya berisi source +
> konfigurasi Gradle/Cargo.

---

## Arsitektur

```
apk3d/
├── app/src/main/java/com/example/apk3d/
│   ├── MainActivity.java              toolbar, shortcut, file, panel, server
│   ├── Engine.java                    jembatan JNI -> Rust (JSON-RPC)
│   ├── Math3D.java                    matriks/vektor, ray-triangle picking
│   ├── EditorSurfaceView.java         GLSurfaceView, gesture, picking
│   ├── renderer/GlRenderer.java       OpenGL ES 3.0, grid, mesh, highlight, kamera
│   ├── ui/                            Outliner, Properties, Timeline, MCP console
│   └── server/McpHttpServer.java      MCP server HTTP di port 8765
├── rust/src/
│   ├── math.rs                        Vec3, Quat, GeometryData
│   ├── mesh.rs                        MeshData + primitif + ops (extrude/subdivide/inset/weld)
│   ├── scene.rs                       objek, mode, seleksi, keyframe, undo/redo, ekspor
│   ├── mcp.rs                         41 tool + dispatcher JSON-RPC 2.0
│   └── lib.rs                         ekspor JNI (nativeCall, nativeGeometry, ...)
├── scripts/build-rust.sh              build .so dengan cargo-ndk
├── rust/Cargo.toml
└── app/build.gradle                   Gradle Android (tanpa dependency pihak ketiga)
```

Semua aksi — tombol UI, shortcut keyboard, gesture, **dan** request MCP eksternal —
melewati **satu gerbang yang sama**: `Engine.nativeCall(String jsonRpc)` →
`mcp::dispatch` di Rust. Jadi perilakunya konsisten.

---

## Fitur

- **Object / Edit mode** (Tab), mode elemen **vertex / edge / face** (1/2/3).
- **Shortcut ala Blender**: `G` geser, `R` putar, `S` skala, `X/Y/Z` kunci sumbu,
  `Enter` konfirmasi, `Esc` batal, `E` extrude, `I` inset, `A` pilih semua,
  `Alt+A` kosongkan, `Ctrl+Z` undo, `Ctrl+Shift+Z` redo, `Space` play/pause,
  `7` view atas, `5` toggle ortho.
- **Transform**: drag satu jari di viewport saat mode transform aktif, atau lewat
  panel Properties (input angka presisi).
- **View & shading**: perspective/front/back/left/right/top/bottom, ortho toggle,
  solid/shaded/material/wireframe.
- **Tool modeling**: extrude face, inset face, subdivide, delete geometri, weld,
  duplicate, mirror.
- **Material & cahaya**: warna RGB, metalness, roughness, opacity, wireframe,
  smooth/flat shading, tambah Sun/Point/Ambient.
- **Outliner**: daftar objek, tampil/sembunyi, hapus, seleksi, collection.
- **Undo/redo** 60 langkah (disimpan sebagai snapshot JSON scene).
- **Animasi**: keyframe posisi/rotasi/skala, interpolasi linear + slerp,
  timeline scrub/play, atur frame akhir.
- **File**: simpan/muat scene JSON, ekspor **OBJ**.
- **MCP server**: `POST http://127.0.0.1:8765/mcp` dengan body JSON-RPC 2.0,
  plus `GET /health`. CORS diizinkan.

---

## Verifikasi yang sudah dilakukan

Engine Rust sudah diverifikasi di environment ini pada **2026-12-14**:

```bash
cd rust
cargo check   # lolos
cargo test    # 5/5 test lulus
```

Test mencakup: `initialize`/`tools/list`, tambah+transform objek, extrude+subdivide,
keyframe+ekspor OBJ, serta undo/redo + visibilitas. File Java/XML belum bisa
di-compile di sini (tidak ada Java/SDK Android) — Anda yang memverifikasi saat build.

---

## Build otomatis di GitHub (GitHub Actions)

Workflow sudah tersedia di `.github/workflows/build-apk.yml`. Setiap push ke `main`
atau saat tombol **Run workflow** ditekan, GitHub akan:

1. install JDK 17 + Android SDK 35 + NDK 27,
2. install Rust target Android + `cargo-ndk`,
3. build library JNI (`.so`) via `scripts/build-rust.sh`,
4. build `app-debug.apk` (sudah di-sign dengan debug key),
5. upload APK sebagai artifact.

Cara ambil APK-nya:

- Buka repo → tab **Actions** → pilih run terakhir → **Artifacts** → `apk3d-debug` → download.
- Atau lewat CLI: `gh run list`, lalu `gh run download <id> -n apk3d-debug`.
- Trigger manual: `gh workflow run "Build APK"`.

> APK debug bisa langsung di-install di HP. Untuk release/publish, Anda perlu
> keystore sendiri dan mengganti langkah Gradle ke `assembleRelease` + signing.

---

## Cara build (Anda yang lakukan)

### 1. Rust (library JNI)

Butuh Rust + Android NDK + `cargo-ndk`:

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
cargo install cargo-ndk
export ANDROID_HOME=/path/ke/Android/Sdk   # sesuaikan
./scripts/build-rust.sh
```

Hasil: `app/src/main/jniLibs/arm64-v8a/libapk3d_engine.so` dan
`app/src/main/jniLibs/armeabi-v7a/libapk3d_engine.so`.

### 2. Android Studio

1. Buka folder `apk3d/` sebagai proyek Android Studio.
2. Pastikan SDK 35 & NDK terpasang (SDK Manager).
3. **Build → Generate Signed Bundle / APK** (atau `./gradlew assembleDebug`).
4. Install APK di HP.

Tidak ada dependency Maven pihak ketiga — Gradle hanya butuh Android plugin.

---

## Terhubung ke AI (MCP)

Aplikasi menyalakan server HTTP di `127.0.0.1:8765` saat Activity dibuat.

Contoh klien yang mendukung HTTP JSON-RPC:

```json
{
  "mcpServers": {
    "apk3d": {
      "url": "http://127.0.0.1:8765/mcp"
    }
  }
}
```

Contoh request:

```bash
curl -X POST http://127.0.0.1:8765/mcp \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"add_primitive","arguments":{"type":"sphere"}}}'
```

Jika AI klien di komputer, gunakan port-forward:

```bash
adb forward tcp:8765 tcp:8765
```

Tool yang tersedia bisa dilihat dengan:

```bash
curl -s http://127.0.0.1:8765/mcp -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'
```

Di dalam aplikasi, tab **MCP** menyediakan konsol untuk mengirim request JSON-RPC
mentah dan contoh tool (`get_scene`, `add_primitive`, `export_obj`, `undo`).

> Kompatibilitas: server ini memakai HTTP JSON-RPC 2.0 "polos" (POST body). Klien
> yang mengharuskan Streamable HTTP/SSE penuh mungkin perlu sedikit adaptasi;
> dispatcher Rust-nya sudah standar JSON-RPC 2.0 (`initialize`, `tools/list`,
> `tools/call`, `ping`).

---

## Keterbatasan yang disengaja (ringan & jujur)

- Bukan Blender penuh: tidak ada sculpting, UV editor, geometry nodes, shader node,
  rigging, atau stack modifier non-destruktif. Operasi modeling bersifat destruktif
  dengan undo snapshot.
- Gizmo divisualkan sebagai outline wireframe + transform via drag/keyboard/input
  angka, bukan manipulator 3D berbentuk panah-panah seperti Blender.
- Saat klik di Edit Mode, face yang dipilih adalah aproksimasi indeks triangle hasil
  triangulasi, bukan indeks n-gon asli (picking vertex sudah akurat).
- Animasi hanya interpolasi linear (posisi/skala) dan slerp (rotasi), tanpa easing.
- Undo stack hanya di memori (hilang saat aplikasi ditutup); simpan ke JSON untuk
  menyimpan hasil.

---

## Lisensi

Bebas digunakan/dimodifikasi untuk kebutuhan Anda.
