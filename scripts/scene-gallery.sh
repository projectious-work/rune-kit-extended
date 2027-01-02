#!/usr/bin/env bash
# Build and show the scenes of rune-kit-extended (crates/scene), also for the trial of F-58.
#
#   scripts/scene-gallery.sh run     build it for this computer and open its window
#   scripts/scene-gallery.sh scans   load the scans of the page Forest (100 MB, once; "run" does it too)
#   scripts/scene-gallery.sh web     build the browser version into target/scene-gallery/web
#   scripts/scene-gallery.sh serve   show the browser version at http://localhost:8001
#   scripts/scene-gallery.sh speed   measure all scenes without a window, into target/scene-speed.txt
#
# The scans come from Poly Haven (CC0, https://polyhaven.com/license). Without a connection the page
# Forest makes its own pictures. It installs nothing and writes only under target/. It works with the bash 3.2 of macOS.
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd -- "$root"

package="rune-kit-extended-scene"
example="scene-gallery"
out="target/scene-gallery/web"

fail() {
  printf 'scene-gallery: %s\n' "$1" >&2
  printf '  Install: %s\n' "$2" >&2
  exit 1
}

web() {
  local version found builder
  version=$(sed -n '/^name = "wasm-bindgen"$/{n;s/^version = "\(.*\)"$/\1/p;}' Cargo.lock)
  found=$(wasm-bindgen --version 2>/dev/null || true)
  [[ "$found" == "wasm-bindgen $version" ]] ||
    fail "wasm-bindgen $version is missing (found: ${found:-none})" \
      "cargo install wasm-bindgen-cli --version $version --locked"
  [[ -d "$(rustc --print target-libdir --target wasm32-unknown-unknown 2>/dev/null || true)" ]] ||
    fail "the Rust target wasm32-unknown-unknown is missing" "rustup target add wasm32-unknown-unknown"
  # The builder is the script of the pinned Rune revision.
  builder=$(cargo metadata --format-version 1 --locked | python3 -c 'import json, pathlib, sys
packages = json.load(sys.stdin)["packages"]
rune = next(p for p in packages if p["name"] == "rune")
print(pathlib.Path(rune["manifest_path"]).parents[2] / "scripts" / "web-build.sh")')
  bash "$builder" "$package" --example "$example" --out "$out"
  sed "s|<title>Rune</title>|<title>rune-kit-extended scenes</title>|" "$out/index.html" >"$out/index.new"
  mv -- "$out/index.new" "$out/index.html"
  printf 'web ok: %s\n' "$out"
}

# Loads what is missing and keeps a file only if it is the expected one.
scans() {
  local into="target/scene-gallery/scans" sum file url said=""
  mkdir -p -- "$into"
  while read -r sum file url; do
    if [[ -f "$into/$file" ]]; then
      continue
    fi
    if [[ -z "$said" ]]; then
      printf 'Loading the scans of the page Forest from Poly Haven (100 MB, only once) ...\n'
      said=yes
    fi
    if ! curl --fail --silent --show-error --location --proto '=https' --max-time 300 \
      --output "$into/$file.new" "$url"; then
      rm -f -- "$into/$file.new"
      printf 'scene-gallery: %s is missing; the page Forest makes its own picture instead\n' "$file" >&2
      return 0
    fi
    if [[ "$(shasum -a 256 "$into/$file.new" | cut -d ' ' -f 1)" != "$sum" ]]; then
      rm -f -- "$into/$file.new"
      printf 'scene-gallery: %s is not the expected file and was removed\n' "$file" >&2
      continue
    fi
    mv -- "$into/$file.new" "$into/$file"
  done <crates/scene/examples/scene-gallery/scans.txt
}

case "${1:-}" in
  scans) scans ;;
  run)
    scans
    cargo run --release --locked --package "$package" --example "$example"
    ;;
  web) web ;;
  speed)
    cargo run --release --locked --package "$package" --example scene-speed | tee target/scene-speed.txt
    printf 'The result is also in %s/target/scene-speed.txt\n' "$root"
    ;;
  serve)
    [[ -f "$out/index.html" ]] || web
    printf 'Open http://localhost:8001 (stop with Ctrl+C)\n'
    # Only this computer can open it.
    python3 -m http.server 8001 --bind 127.0.0.1 --directory "$out"
    ;;
  *)
    sed -n '2,8p' "$0" >&2
    exit 2
    ;;
esac
