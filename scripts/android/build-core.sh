#!/bin/bash
# Derived from Zeron (MIT, © 2026 Wing)
# Build the Rust mobile core for Android and generate its Kotlin bindings.
#
#   scripts/android/build-core.sh [out_dir]
#
# Needs the NDK and cargo-ndk (`cargo install cargo-ndk --locked`) and the
# Rust targets aarch64-linux-android, x86_64-linux-android.
# MARKHOR_ANDROID_ABIS picks ABIs (default arm64-v8a x86_64);
# MARKHOR_ANDROID_PROFILE the Cargo profile (default mobile).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OUT="${1:-$ROOT/target/android-core}"
ABI_LIST="${MARKHOR_ANDROID_ABIS:-${ZENRO_ANDROID_ABIS:-arm64-v8a x86_64}}"
mkdir -p "$OUT/kotlin" "$OUT/jniLibs"
cd "$ROOT"

if ! command -v cargo-ndk >/dev/null || [[ -z "${ANDROID_NDK_HOME:-}" ]]; then
  echo "error: cargo-ndk and ANDROID_NDK_HOME are required" >&2
  exit 1
fi

ABIS=()
for abi in $ABI_LIST; do ABIS+=(-t "$abi"); done
cargo ndk "${ABIS[@]}" -o "$OUT/jniLibs" \
  build --locked -p markhor-mobile --lib --profile "${MARKHOR_ANDROID_PROFILE:-${ZENRO_ANDROID_PROFILE:-mobile}}"

first="${ABI_LIST%% *}"
cargo build --locked -p markhor-mobile --bin uniffi-bindgen --features bindgen --profile mobile
"$ROOT/target/mobile/uniffi-bindgen" generate --library "$OUT/jniLibs/$first/libmarkhor_mobile.so" \
  --language kotlin --no-format --out-dir "$OUT/kotlin"
echo "jniLibs: $OUT/jniLibs"
echo "kotlin bindings: $OUT/kotlin"
