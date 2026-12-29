#!/usr/bin/env bash
# Build the gallery as an app for iPhone and iPad (mobile-gallery@v1), on a Mac with Xcode.
#
# It uses the packaging script of the pinned Rune revision, installs no tools and writes only under
# target/. It works with the bash 3.2 that macOS ships.
set -uo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd) || exit 1
cd -- "$root" || exit 1
manifest="$root/examples/mobile/Cargo.toml"
bundle="work.projectious.runekitextended.gallery"
target_dir="$root/target/mobile"

usage() {
  cat <<'USAGE'
usage: scripts/build-ios.sh <command>
  simulator   build the app, install it in the booted simulator and start it
  device --sign <identity> --profile <file.mobileprovision> --entitlements <file>
              build a signed target/gallery/ios/device/Gallery.app for a connected device
USAGE
}

fail() {
  printf 'build-ios: %s\n' "$1" >&2
  exit 1
}

# The folder of the pinned Rune revision, which Cargo has fetched.
rune_root() {
  cargo metadata --locked --format-version 1 --manifest-path "$manifest" | python3 -c '
import json, os, sys
packages = json.load(sys.stdin)["packages"]
path = next(p["manifest_path"] for p in packages if p["name"] == "rune")
print(os.path.dirname(os.path.dirname(os.path.dirname(path))))'
}

need() {
  [ "$(uname -s)" = "Darwin" ] || fail "iOS apps can be built on a Mac only"
  xcrun --sdk iphoneos --show-sdk-path >/dev/null 2>&1 ||
    fail "Xcode with the iOS SDK is missing: install Xcode, then: sudo xcode-select -s /Applications/Xcode.app"
  command -v python3 >/dev/null 2>&1 || fail "python3 is missing: xcode-select --install"
  command -v cargo >/dev/null 2>&1 || fail "cargo is missing: see scripts/build-macos.sh check"
  local installed
  installed=$(rustup target list --installed)
  case "$installed" in
    *"$1"*) ;;
    *) fail "the Rust target is missing: rustup target add $1" ;;
  esac
}

# Builds the app with the options of Rune's own script.
app() {
  local place=$1 rune
  shift
  rune=$(rune_root) || fail "cargo cannot read examples/mobile/Cargo.toml"
  [ -f "$rune/scripts/ios-app" ] || fail "the Rune revision has no scripts/ios-app"
  CARGO_TARGET_DIR="$target_dir" bash "$rune/scripts/ios-app" --manifest-path "$manifest" \
    --package gallery-mobile --bin gallery-mobile --name Gallery --display-name "Kit Gallery" \
    --bundle-id "$bundle" --release --out "$root/target/gallery/ios/$place" "$@"
}

device() {
  local sign="" profile="" entitlements=""
  while [ "$#" -gt 0 ]; do
    [ "$#" -ge 2 ] || { usage >&2; exit 2; }
    case "$1" in
      --sign) sign=$2 ;;
      --profile) profile=$2 ;;
      --entitlements) entitlements=$2 ;;
      *) usage >&2; exit 2 ;;
    esac
    shift 2
  done
  if [ -z "$sign" ] || [ -z "$profile" ] || [ -z "$entitlements" ]; then
    usage >&2
    exit 2
  fi
  need aarch64-apple-ios
  app device --target device --sign "$sign" --provisioning-profile "$profile" \
    --entitlements "$entitlements" || exit 1
  echo "Install it with: xcrun devicectl device install app --device <name> target/gallery/ios/device/Gallery.app"
}

case "${1:-}" in
  simulator)
    [ "$#" -eq 1 ] || { usage >&2; exit 2; }
    need aarch64-apple-ios-sim
    app simulator --target sim --install
    ;;
  device)
    shift
    device "$@"
    ;;
  -h | --help) usage ;;
  *)
    usage >&2
    exit 2
    ;;
esac
