#!/usr/bin/env bash
#   scripts/release/release.sh [--publish]
# needs: brew install zig cargo-zigbuild
# publishing needs MARKHOR_UPDATE_KEY, MARKHOR_UPDATE_SIGNING_KEY and the
# MARKHOR_DESKTOP_UPDATE_URL/_KEY pair (docs/mac.md)
set -euo pipefail

releases_repo="zainzafar90/markhor-releases"
publish=false

case "${1:-}" in
  "") ;;
  --publish) publish=true ;;
  *) echo "usage: scripts/release/release.sh [--publish]" >&2; exit 2 ;;
esac

fail() { echo "release: $*" >&2; exit 1; }

cd "$(git rev-parse --show-toplevel)"
[[ "$(uname -s)" == "Darwin" ]] || fail "build releases on a Mac"
command -v cargo-zigbuild >/dev/null || fail "Linux builds need cargo-zigbuild: brew install zig cargo-zigbuild"
[[ -z "$(git status --porcelain --untracked-files=no)" ]] || fail "commit or stash your changes first"

version="$(git describe --tags --always)"
[[ "$version" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9]+-g[0-9a-f]+)?$ ]] || fail "release tag $version is not vX.Y.Z[-N-gHASH]; tag a commit vX.Y.Z first"
export MARKHOR_RELEASE_TAG="$version"
target_dir="${CARGO_TARGET_DIR:-$PWD/target}"
mkdir -p "$target_dir"
target_dir="$(cd "$target_dir" && pwd)"
out_dir="$target_dir/release-packages"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
rm -rf "$out_dir"
mkdir -p "$out_dir"

update_key="${MARKHOR_UPDATE_KEY:-}"
signing_key="${MARKHOR_UPDATE_SIGNING_KEY:-}"
[[ "$publish" == false || ( -n "$update_key" && -n "$signing_key" ) ]] ||
  fail "publishing needs MARKHOR_UPDATE_KEY and MARKHOR_UPDATE_SIGNING_KEY; see docs/mac.md"
[[ "$publish" == false || ( -n "${MARKHOR_DESKTOP_UPDATE_URL:-}" && -n "${MARKHOR_DESKTOP_UPDATE_KEY:-}" ) ]] ||
  fail "publishing needs MARKHOR_DESKTOP_UPDATE_URL and MARKHOR_DESKTOP_UPDATE_KEY; see docs/mac.md"
[[ -z "${MARKHOR_DESKTOP_UPDATE_URL:-}" || "$MARKHOR_DESKTOP_UPDATE_URL" == https://* ]] || fail "MARKHOR_DESKTOP_UPDATE_URL must start with https://"
[[ -z "${MARKHOR_UPDATE_URL:-}" || "$MARKHOR_UPDATE_URL" == https://* ]] || fail "MARKHOR_UPDATE_URL must start with https://"
if [[ -n "$update_key" ]]; then
  key_text="$(printf '%s' "$update_key" | openssl base64 -d -A | openssl pkey -pubin -inform DER -noout -text)" ||
    fail "MARKHOR_UPDATE_KEY is not a base64 public key"
  [[ "$key_text" == *prime256v1* ]] || fail "MARKHOR_UPDATE_KEY is not a P-256 key"
fi
if [[ -n "$signing_key" ]]; then
  [[ "$(openssl pkey -in "$signing_key" -pubout -outform DER | openssl base64 -A)" == "$update_key" ]] ||
    fail "MARKHOR_UPDATE_SIGNING_KEY does not match MARKHOR_UPDATE_KEY"
fi

(cd apps/web && pnpm install --frozen-lockfile && pnpm build)

# pack NAME BINARY FILE... -> tarball and .sha256
pack() {
  local name="$1" binary="$2" pkg="$stage/$1/markhor"
  shift 2
  mkdir -p "$pkg"
  cp "$binary" "$pkg/markhor"
  cp -R apps/web/dist "$pkg/web"
  cp -R "$@" "$pkg/"
  printf '%s\n' "$version" > "$pkg/VERSION"
  # no Apple metadata, or Linux tar warns
  COPYFILE_DISABLE=1 tar --no-mac-metadata --no-xattrs -czf "$out_dir/markhor-$name.tar.gz" -C "$stage/$name" markhor
  (cd "$out_dir" && shasum -a 256 "markhor-$name.tar.gz" > "markhor-$name.tar.gz.sha256")
  echo "built markhor-$name.tar.gz"
}

for triple in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release -p markhor-server --target "$triple"
done
lipo -create -output "$stage/markhor-universal" \
  "$target_dir/aarch64-apple-darwin/release/markhor" \
  "$target_dir/x86_64-apple-darwin/release/markhor"
# arm64 refuses to run unsigned code
codesign --force --sign - "$stage/markhor-universal"
(cd apps/desktop && pnpm install --frozen-lockfile &&
  CARGO_TARGET_DIR="$target_dir/desktop" pnpm tauri build --bundles app --target universal-apple-darwin)
cp -R "$target_dir/desktop/universal-apple-darwin/release/bundle/macos/Markhor.app" "$stage/Markhor.app"
codesign --force --deep --sign - --entitlements apps/desktop/src-tauri/Entitlements.plist "$stage/Markhor.app"
pack macos-universal "$stage/markhor-universal" deploy/macos/install.sh deploy/macos/markhor-plist.sh \
  deploy/macos/markhor-settings.sh deploy/macos/markhor-backup-plist.sh "$stage/Markhor.app"

linux_files=(deploy/linux/install.sh deploy/linux/install-env.sh deploy/linux/markhor-offsite.sh
  deploy/linux/markhor.service deploy/linux/markhor-backup.service deploy/linux/markhor-backup.timer)
for arch in x86_64 aarch64; do
  cargo zigbuild --release -p markhor-server --target "$arch-unknown-linux-musl"
  pack "linux-$arch" "$target_dir/$arch-unknown-linux-musl/release/markhor" "${linux_files[@]}"
done

if [[ -n "$signing_key" ]]; then
  deploy/release/update-sign.sh "$signing_key" "$out_dir"/markhor-*.tar.gz.sha256
fi

echo "built $version in $out_dir"
[[ "$publish" == true ]] || exit 0

gh release create "$version" "$out_dir"/markhor-*.tar.gz "$out_dir"/markhor-*.tar.gz.sha256 \
  "$out_dir"/markhor-*.tar.gz.sha256.sig \
  --repo "$releases_repo" \
  --title "Markhor $version" \
  --notes "macOS (Apple silicon and Intel) and Linux (x86_64 and arm64). Built from $(git rev-parse --short HEAD).

Install: \`curl -fsSL https://markhor.cc/install | sh\`"
echo "published $version to https://github.com/$releases_repo/releases/tag/$version"
