#!/bin/bash
# Build the app for a connected iPhone, stamped with its commit, and install it.
#
#   scripts/ios/install-device.sh <device-id>
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
DEVICE="${1:?usage: install-device.sh <device-id>}"
OUT="$ROOT/apps/ios/build-device"
COMMIT="$(git -C "$ROOT" rev-parse --short HEAD)"

if [[ -n "$(git -C "$ROOT" status --short)" ]]; then
  COMMIT="$COMMIT-dirty"
fi

trap 'rm -rf "$OUT"' EXIT

xcodebuild -project "$ROOT/apps/ios/Markhor.xcodeproj" -scheme Markhor -configuration Debug \
  -destination "id=$DEVICE" -derivedDataPath "$OUT" -allowProvisioningUpdates \
  MARKHOR_COMMIT="$COMMIT" build | grep -E 'error:|BUILD (SUCCEEDED|FAILED)'
xcrun devicectl device install app --device "$DEVICE" \
  "$OUT/Build/Products/Debug-iphoneos/Markhor.app" | grep -E 'App installed|bundleID|ERROR'
echo "installed $COMMIT"
