#!/usr/bin/env bash
# Builds a universal macOS release of the server and web UI, and with --publish uploads it to the public
# releases repo that https://markhor.cc/install downloads from.
#   scripts/macos/release.sh [--publish]
set -euo pipefail

releases_repo="zainzafar90/markhor-releases"
asset="markhor-macos-universal.tar.gz"
publish=false

case "${1:-}" in
  "") ;;
  --publish) publish=true ;;
  *) echo "usage: scripts/macos/release.sh [--publish]" >&2; exit 2 ;;
esac

fail() { echo "release: $*" >&2; exit 1; }

cd "$(git rev-parse --show-toplevel)"
[[ "$(uname -s)" == "Darwin" ]] || fail "build macOS releases on a Mac"
[[ -z "$(git status --porcelain --untracked-files=no)" ]] || fail "commit or stash your changes first"

version="$(git describe --tags --always)"
target_dir="${CARGO_TARGET_DIR:-target}"
out_dir="$target_dir/macos-release"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT

for triple in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release -p markhor-server --target "$triple"
done
(cd apps/web && pnpm install --frozen-lockfile && pnpm build)

pkg="$stage/markhor"
mkdir -p "$pkg" "$out_dir"
lipo -create -output "$pkg/markhor" \
  "$target_dir/aarch64-apple-darwin/release/markhor" \
  "$target_dir/x86_64-apple-darwin/release/markhor"
# arm64 refuses to run unsigned code
codesign --force --sign - "$pkg/markhor"
cp -R apps/web/dist "$pkg/web"
cp deploy/macos/install.sh deploy/macos/markhor-plist.sh "$pkg/"
printf '%s\n' "$version" > "$pkg/VERSION"

tar -czf "$out_dir/$asset" -C "$stage" markhor
(cd "$out_dir" && shasum -a 256 "$asset" > "$asset.sha256")
echo "built $out_dir/$asset ($version)"

[[ "$publish" == true ]] || exit 0

gh release create "$version" "$out_dir/$asset" "$out_dir/$asset.sha256" \
  --repo "$releases_repo" \
  --title "Markhor $version" \
  --notes "macOS, Apple silicon and Intel. Built from $(git rev-parse --short HEAD).

Install: \`curl -fsSL https://markhor.cc/install | sh\`"
echo "published $version to https://github.com/$releases_repo/releases/tag/$version"
