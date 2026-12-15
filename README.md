# Sculta for Android

Aplikasi Android untuk membuat model 3D parametrik dengan Sculta-Pipe. Editor Java memanggil engine Sculta Rust lewat JNI. Evaluasi skrip, pratinjau, dan ekspor model berjalan lokal di perangkat.

## Fitur aplikasi

- Editor skrip Sculta-Pipe dengan contoh model siap pakai.
- Pratinjau studio isometrik dari renderer CPU Sculta.
- Ekspor GLB, STL, OBJ, 3MF, dan STEP melalui Android document picker.
- Tidak memerlukan koneksi jaringan ketika digunakan.

## Struktur

- `app/`: antarmuka Android Java dan jembatan JNI.
- `rust/src/lib.rs`: JNI untuk evaluasi skrip, render pratinjau, dan ekspor.
- `rust/crates/sculta-core`, `rust/crates/sculta-lang`: source engine Sculta yang dipakai aplikasi.

Engine Sculta dilisensikan GPL-3.0-or-later. Source engine dan lisensinya disertakan di `rust/crates`; distribusi aplikasi turunan harus memenuhi ketentuan GPL.

## Build library Rust Android

Prasyarat: Rust (minimal 1.82), Android SDK/NDK, dan `cargo-ndk`.

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi
cargo install cargo-ndk
export ANDROID_HOME=/path/ke/Android/Sdk
./scripts/build-rust.sh
```

Script menghasilkan `libsculta_android.so` untuk `arm64-v8a` dan `armeabi-v7a` di `app/src/main/jniLibs`.

## Build aplikasi

Buka folder proyek ini di Android Studio, pastikan Android SDK 35 tersedia, lalu build atau jalankan konfigurasi `app`. APK tidak dibangun oleh script Rust.

## Contoh skrip

```text
part = box(40, 30, 8)
  | bevel(vertical, 2, segs=3)
  | cut(cyl(6, 12), at=[(-12,0,0), (12,0,0)])
  | mat("aluminium", color=(0.45,0.68,0.92), metallic=0.75, roughness=0.28)
units("mm")
```

Lihat dokumentasi lengkap dan sintaks Sculta-Pipe di [repo Sculta](https://github.com/wrong-nebula/sculta).
