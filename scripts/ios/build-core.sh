#!/bin/bash
# Derived from Zeron (MIT, © 2026 Wing)
# Build the Rust mobile core for the active Xcode platform and generate its
# Swift bindings. Run by the app's "Rust core" build phase; also runnable by hand.
#
#   scripts/ios/build-core.sh [iphonesimulator|iphoneos]
#
# Outputs: target/ios-core/<platform>/libmarkhor_mobile.a and include/module.modulemap,
# and apps/ios/Markhor/Generated/markhor_core.swift (git-ignored).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
PLATFORM="${1:-${PLATFORM_NAME:-iphonesimulator}}"
case "$PLATFORM" in
  iphonesimulator) TARGET=aarch64-apple-ios-sim ;;
  iphoneos) TARGET=aarch64-apple-ios ;;
  *) echo "error: unsupported platform $PLATFORM" >&2; exit 1 ;;
esac
PROFILE=mobile
if [[ "${CONFIGURATION:-Debug}" == "Release" ]]; then PROFILE=mobile-dist; fi

OUT="$ROOT/target/ios-core/$PLATFORM"
SWIFT_OUT="$ROOT/apps/ios/Markhor/Generated/markhor_core.swift"
mkdir -p "$OUT/include" "$(dirname "$SWIFT_OUT")"

if [[ "${MARKHOR_SKIP_CORE:-${ZENRO_SKIP_CORE:-}}" == "1" && -f "$OUT/libmarkhor_mobile.a" && -f "$SWIFT_OUT" ]]; then
  echo "note: MARKHOR_SKIP_CORE=1, reusing $OUT/libmarkhor_mobile.a"
  exit 0
fi

# Xcode's SDK vars break host build scripts, so cargo runs in a clean env.
CARGO_DIRS="$HOME/.cargo/bin"
if FOUND="$(command -v cargo)"; then CARGO_DIRS="$(dirname "$FOUND"):$CARGO_DIRS"; fi
KEEP=()
for name in CARGO_HOME RUSTUP_HOME; do
  if [[ -n "${!name:-}" ]]; then KEEP+=("$name=${!name}"); fi
done
run_cargo() {
  env -i HOME="$HOME" USER="${USER:-}" TERM="${TERM:-dumb}" \
    ${KEEP[@]+"${KEEP[@]}"} \
    PATH="$CARGO_DIRS:/usr/local/bin:/opt/homebrew/bin:/usr/bin:/bin:/usr/sbin:/sbin" \
    IPHONEOS_DEPLOYMENT_TARGET=17.0 \
    CARGO_TARGET_DIR="$ROOT/target" \
    cargo "$@"
}

cd "$ROOT"
run_cargo build --locked -p markhor-mobile --lib --profile "$PROFILE" --target "$TARGET"
run_cargo build --locked -p markhor-mobile --bin uniffi-bindgen --features bindgen --profile mobile

LIB="$ROOT/target/$TARGET/$PROFILE/libmarkhor_mobile.a"
cp -p "$LIB" "$OUT/libmarkhor_mobile.a"

GEN="$OUT/gen"
"$ROOT/target/mobile/uniffi-bindgen" generate --library "$LIB" --language swift --out-dir "$GEN" >/dev/null
cp "$GEN/markhor_coreFFI.h" "$OUT/include/markhor_coreFFI.h"
cp "$GEN/markhor_coreFFI.modulemap" "$OUT/include/module.modulemap"
cmp -s "$GEN/markhor_core.swift" "$SWIFT_OUT" || cp "$GEN/markhor_core.swift" "$SWIFT_OUT"
