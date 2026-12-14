#!/usr/bin/env bash
# Build library Rust (JNI) untuk Android. TIDAK membangun APK — itu dilakukan di Android Studio.
# Prasyarat: Rust, Android NDK terpasang, cargo-ndk.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/rust"

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo tidak ditemukan. Install Rust: https://rustup.rs" >&2
  exit 1
fi
if ! cargo ndk --version >/dev/null 2>&1; then
  echo "cargo-ndk belum terpasang. Jalankan: cargo install cargo-ndk" >&2
  exit 1
fi

# Pastikan ANDROID_HOME / ANDROID_SDK_ROOT mengarah ke Android SDK Anda.
mkdir -p "$ROOT/app/src/main/jniLibs"

cargo ndk \
  -t arm64-v8a \
  -t armeabi-v7a \
  -o "$ROOT/app/src/main/jniLibs" \
  build --release

echo "Selesai. File .so ada di app/src/main/jniLibs/"
echo "Selanjutnya buka folder proyek ini di Android Studio dan build APK Anda sendiri."
