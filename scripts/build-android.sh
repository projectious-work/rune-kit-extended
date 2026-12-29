#!/usr/bin/env bash
# Build the gallery as an app for Android phones and tablets (mobile-gallery@v1), on Linux or a Mac.
#
# It uses the command line tool of the pinned Rune revision, installs no tools and writes only
# under target/. The app is signed with a debug key: it is for trying, not for a store.
set -uo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd) || exit 1
cd -- "$root" || exit 1
manifest="$root/examples/mobile/Cargo.toml"
target_dir="$root/target/mobile"

usage() {
  cat <<'USAGE'
usage: scripts/build-android.sh <command> [--abi arm64-v8a|x86_64]
  check   show what is missing
  build   build the app into target/gallery/android/
  run     build it, install it on the connected device or emulator and start it
Phones and tablets have arm64-v8a, which is the default; most emulators on a PC have x86_64.
USAGE
}

missing=0
need() {
  if [ "$1" = yes ]; then
    printf '  ok       %s\n' "$2"
  else
    missing=1
    printf '  MISSING  %s\n           Fix: %s\n' "$2" "$3"
  fi
}

found() { if command -v "$1" >/dev/null 2>&1; then echo yes; else echo no; fi; }
has() {
  local match
  match=$(compgen -G "$1" 2>/dev/null)
  if [ -n "$match" ]; then echo yes; else echo no; fi
}

check() {
  local sdk=${ANDROID_HOME:-/nowhere} ndk=no installed
  installed=$(rustup target list --installed 2>/dev/null)
  need "$(found cargo)" "cargo" "install Rust with rustup"
  case "$installed" in
    *"$1"*) need yes "the Rust target $1" "" ;;
    *) need no "the Rust target $1" "rustup target add $1" ;;
  esac
  need "$(found keytool)" "a Java development kit" "install JDK 17 or later"
  need "$(found kotlinc)" "kotlinc" "install the Kotlin command line compiler"
  need "$(has "$sdk/platforms/android-*")" "an Android platform in ANDROID_HOME" \
    'sdkmanager "platforms;android-35"'
  need "$(has "$sdk/build-tools/*")" "the Android build tools" 'sdkmanager "build-tools;35.0.0"'
  if [ -n "${ANDROID_NDK_LATEST_HOME:-}" ]; then ndk=yes; else ndk=$(has "$sdk/ndk/*"); fi
  need "$ndk" "the Android NDK" 'sdkmanager "ndk;27.2.12479018"'
}

# The folder of the pinned Rune revision, which Cargo has fetched.
rune_root() {
  cargo metadata --locked --format-version 1 --manifest-path "$manifest" | python3 -c '
import json, os, sys
packages = json.load(sys.stdin)["packages"]
path = next(p["manifest_path"] for p in packages if p["name"] == "rune")
print(os.path.dirname(os.path.dirname(os.path.dirname(path))))'
}

rune() {
  local rune
  rune=$(rune_root) || return 1
  cargo run --quiet --release --locked --manifest-path "$rune/Cargo.toml" \
    --target-dir "$root/target/rune-cli" --package rune-cli --bin rune -- "$@"
}

command=${1:-}
case "$command" in
  check | build | run) shift ;;
  -h | --help) usage; exit 0 ;;
  *) usage >&2; exit 2 ;;
esac
abi="arm64-v8a"
if [ "$#" -eq 2 ] && [ "$1" = "--abi" ]; then
  abi=$2
elif [ "$#" -ne 0 ]; then
  usage >&2
  exit 2
fi
case "$abi" in
  arm64-v8a) triple="aarch64-linux-android" ;;
  x86_64) triple="x86_64-linux-android" ;;
  *) usage >&2; exit 2 ;;
esac

check "$triple"
[ "$missing" -eq 0 ] || exit 1
[ "$command" != check ] || exit 0
rune android "$command" --manifest-path "$manifest" --release --abi "$abi" \
  --target-dir "$target_dir" --out-dir "$root/target/gallery/android" || exit 1
