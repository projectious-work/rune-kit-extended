#!/usr/bin/env bash
# Build the browser gallery into target/gallery/web (gallery-application@v1), in the development
# container. The folder holds static files only; scripts/build-macos.sh web serves them.
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd -- "$root"

out="target/gallery/web"
features="patterns,workbench,data-grid,charts-core,charts-financial,charts-statistical"
features="$features,charts-network,planning,document-view,diagrams,embeds,export,stories,serde,theme-projectious,themes"
features="$features,charts-special,special-inputs,mobile,node-editor,maps,scheduling,exchange,print"
features="$features,editors,viewers,notices,assistant,operations"

fail() {
  printf 'build-web: %s\n' "$1" >&2
  printf '  Install: %s\n' "$2" >&2
  exit 1
}

# GAL-028: each tool is checked before anything is built.
python3 -c 'import sys; sys.exit(sys.version_info < (3, 11))' 2>/dev/null ||
  fail "python3 3.11 or newer is missing" "apt-get install python3 (Debian 12 or newer)"
version=$(python3 -c 'import tomllib
with open("Cargo.lock", "rb") as lock:
    print(next(p["version"] for p in tomllib.load(lock)["package"] if p["name"] == "wasm-bindgen"))')
found=$(wasm-bindgen --version 2>/dev/null || true)
[[ "$found" == "wasm-bindgen $version" ]] ||
  fail "wasm-bindgen $version is missing (found: ${found:-none})" \
    "cargo install wasm-bindgen-cli --version $version --locked"
target_libdir=$(rustc --print target-libdir --target wasm32-unknown-unknown 2>/dev/null || true)
[[ -n "$target_libdir" && -d "$target_libdir" ]] ||
  fail "the Rust target wasm32-unknown-unknown is missing" "rustup target add wasm32-unknown-unknown"

# The builder is the script of the pinned Rune revision.
builder=$(cargo metadata --format-version 1 --locked | python3 -c 'import json, pathlib, sys
packages = json.load(sys.stdin)["packages"]
rune = next(p for p in packages if p["name"] == "rune")
print(pathlib.Path(rune["manifest_path"]).parents[2] / "scripts" / "web-build.sh")')

# The program is split: app_bg.wasm holds the frame of the gallery, and a file for each part of
# examples/gallery/loading.rs follows when a page needs it. Rune's own tool does this; it is built once.
rune=$(cd -- "$(dirname -- "$builder")/.." && pwd)
cargo build --quiet --release --locked --manifest-path "$rune/Cargo.toml" -p rune-cli \
  --target-dir "$root/target/gallery/rune-cli"
export RUNE_CLI="$root/target/gallery/rune-cli/release/rune"
# wasm-opt is left out: compressed, it saves nothing, and it brings the names of all functions back.
# Optimized for size alone (Rune's choice for a split program), it draws at a third of the speed.
# The attribute of a split point allows unsafe code for its own glue, which the lint of this workspace
# forbids even there. Every other build keeps the lint; the glue exists in this one only.
CARGO_PROFILE_RELEASE_OPT_LEVEL=s RUSTFLAGS="${RUSTFLAGS:-} --cap-lints=warn" \
  bash "$builder" rune-kit-extended --example gallery --features "$features" --out "$out" --split --opt-level none

# Rune draws Mermaid diagrams in a browser with a program of its own, which the page loads as mermaid.wasm.
# Its script builds beside itself, so it runs in a folder of links: nothing is written into Cargo's checkout.
links="target/gallery/mermaid"
mkdir -p "$links"
ln -sfn "$rune/scripts" "$links/scripts"
ln -sfn "$rune/tools" "$links/tools"
ln -sfn "$rune/crates" "$links/crates"
bash "$links/scripts/build-mermaid-wasm.sh" --out "$root/$out/mermaid.wasm"

cp examples/gallery/assets/clip.mp4 "$out/clip.mp4"
# The builder titles the page "Rune".
sed -i 's|<title>Rune</title>|<title>rune-kit-extended gallery</title>|' "$out/index.html"

# Whoever serves or passes on the folder has to pass on these notices.
scripts/gallery-notices.sh "$out" "$features"

rev=$(sed -n 's/.*anomalyco\/rune?rev=\([0-9a-f]\{12\}\).*/\1/p' Cargo.lock | head -n 1)
python3 - "$out" "$rev" <<'PY'
import gzip, pathlib, sys

# The most that a visitor loads before the first picture, in MB with gzip. Almost all of it is Rune.
FIRST = 7.0

folder, rev = pathlib.Path(sys.argv[1]), sys.argv[2]
first = sum(len(gzip.compress((folder / name).read_bytes(), 9)) for name in ("app.js", "app_bg.wasm")) / 1e6
if first > FIRST:
    sys.exit(f"build-web: the first files have {first:.1f} MB with gzip, more than {FIRST:.1f} MB. "
             "Something outside examples/gallery/brought.rs names the view or the state of a page.")
files = [p.read_bytes() for p in folder.rglob("*") if p.is_file()]
size = sum(len(data) for data in files) / 1e6
packed = sum(len(gzip.compress(data, 9)) for data in files) / 1e6
print(f"web ok: {folder}, {size:.1f} MB ({packed:.1f} MB with gzip, {first:.1f} MB before the first picture), Rune {rev}")
PY
