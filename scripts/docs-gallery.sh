#!/usr/bin/env bash
# Build the browser gallery and put it where scripts/docs.sh takes it into the documentation site.
#
#   scripts/docs-gallery.sh           build the gallery with scripts/build-web.sh, then take it over
#   scripts/docs-gallery.sh --built   take over the build in target/gallery/web as it is
#
# Writes docs-site/gallery-build/, which Git ignores: app/ is served at /gallery/app/, and build.json
# says on the page /gallery/ what the build was made from.
set -euo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
cd -- "$root"

web=target/gallery/web
out=docs-site/gallery-build

case "$#:${1:-}" in
  0:) scripts/build-web.sh ;;
  1:--built) ;;
  1:-h | 1:--help)
    sed -n '2,8s/^# \{0,1\}//p' "${BASH_SOURCE[0]}"; exit 0
    ;;
  *) echo "usage: scripts/docs-gallery.sh [--built]" >&2; exit 2 ;;
esac

# A page without its notices must not be published.
for file in index.html app.js app_bg.wasm chunk-loader.js split-manifest.json THIRD_PARTY_NOTICES.txt RUST_LIBRARY_NOTICES.html; do
  [[ -s "$web/$file" ]] || {
    echo "docs-gallery: $web/$file is missing. Run scripts/docs-gallery.sh without --built." >&2
    exit 1
  }
done

modified=false
[[ -z "$(git status --porcelain)" ]] || modified=true
rm -rf -- "$out"
mkdir -p -- "$out"
cp -R -- "$web" "$out/app"

python3 - "$out" "$(git rev-parse HEAD)" "$modified" <<'PY'
import base64, gzip, hashlib, json, pathlib, re, sys, tomllib

out, commit, modified = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3] == "true"
app = out / "app"
NOTICES = {"THIRD_PARTY_NOTICES.txt", "RUST_LIBRARY_NOTICES.html"}


def megabytes(size):
    return f"{size / 1e6:.1f}"


# What a visitor loads before the first picture: not the parts that follow, the clip, the full fonts
# and the notices.
first = [app / name for name in ("index.html", "app.js", "app_bg.wasm")]
data = [path.read_bytes() for path in first]
size = megabytes(sum(map(len, data)))

# Rune's page says only "Loading…", also if a file is missing or scripts are turned off.
index = app / "index.html"
page = index.read_text(encoding="utf-8")
FAILED = "The gallery could not be loaded. Reload the page to try again."
for old, new in [
    (
        '<main id="status" aria-live="polite">Loading…</main>',
        '<main id="status" aria-live="polite">Loading the gallery '
        f"({size} MB). This can take a moment.</main>\n"
        "<noscript><style>#status{display:none}</style>"
        '<p style="font:16px system-ui;padding:24px">The gallery needs JavaScript and WebAssembly. '
        '<a href="../">Back to the documentation</a></p></noscript>',
    ),
    (
        '<script type="module">',
        f"""<script type="module" onerror="document.querySelector('#status').textContent='{FAILED}'">""",
    ),
]:
    if page.count(old) != 1:
        sys.exit(f"docs-gallery: {index} has no {old!r}; Rune's web-build.sh has changed")
    page = page.replace(old, new)


# GitHub Pages sends no security headers, so the policy is in the page. It allows this one script and
# its error handler by their hashes, and nothing from another host.
def hashed(source):
    return "'sha256-" + base64.b64encode(hashlib.sha256(source.encode()).digest()).decode() + "'"


def with_policy(html, policy):
    policy = f'<meta http-equiv="Content-Security-Policy" content="{policy}">'
    html, places = re.subn(r'<meta charset="utf-8">', lambda m: f"{m[0]}\n{policy}", html, flags=re.I)
    if places != 1:
        sys.exit(f"docs-gallery: a page names its charset {places} times; its builder has changed")
    return html


scripts = re.findall(r'<script type="module" onerror="([^"]*)">(.*?)</script>', page, re.S)
if len(scripts) != 1 or page.count("<script") != 1:
    sys.exit(f"docs-gallery: {index} has other scripts than expected; Rune's web-build.sh has changed")
page = with_policy(
    page,
    "default-src 'none'; "
    f"script-src 'self' 'wasm-unsafe-eval' 'unsafe-hashes' {' '.join(map(hashed, scripts[0]))}; "
    "style-src 'self' 'unsafe-inline'; font-src 'self' data: blob:; img-src 'self' data: blob:; "
    "media-src 'self' data: blob:; worker-src 'self' blob:; connect-src 'self' data: blob:; base-uri 'none'; form-action 'none'",
)
index.write_text(page, encoding="utf-8")
notices = app / "RUST_LIBRARY_NOTICES.html"
page = with_policy(
    notices.read_text(encoding="utf-8"),
    "default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'",
)
notices.write_text(page, encoding="utf-8")

lock = tomllib.loads(pathlib.Path("Cargo.lock").read_text(encoding="utf-8"))["package"]
rune = next(p["source"] for p in lock if p["name"] == "rune").rpartition("#")[2]
manifest = tomllib.loads(pathlib.Path("Cargo.toml").read_text(encoding="utf-8"))
build = {
    "version": manifest["package"]["version"],
    "commit": commit,
    "modified": modified,
    "rune": rune,
    "size_mb": size,
    "size_gzip_mb": megabytes(sum(len(gzip.compress(d, 9)) for d in data)),
}
(out / "build.json").write_text(json.dumps(build, indent=2) + "\n", encoding="utf-8")
print(f"docs-gallery ok: {out}, version {build['version']}, commit {commit[:12]}, {size} MB "
      f"({build['size_gzip_mb']} MB with gzip)")
PY
