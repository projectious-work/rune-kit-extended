#!/usr/bin/env bash
# Build and show the rune-kit-extended gallery on a Mac (gallery-application@v6).
#
# Run it on the Mac, in Terminal. It installs nothing, changes no setting of the Mac and writes
# only under target/. It works with the bash 3.2 that macOS ships.
set -uo pipefail

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd) || exit 1
cd -- "$root" || exit 1

features="patterns,workbench,data-grid,charts-core,charts-financial,charts-statistical"
features="$features,charts-network,planning,document-view,diagrams,embeds,export,stories,serde,theme-projectious,themes"
features="$features,charts-special,special-inputs,mobile,node-editor,drawings,maps,scheduling,exchange,print"
features="$features,editors,viewers,notices,assistant,mailbox,operations,math,biology,chess,algorithms,bibliography,chemistry,canvas,chords"
min_free_gb=15
web_folder="target/gallery/web"
address="http://localhost:8000"
app="$root/target/gallery/macos/Gallery.app"
build_folder="$root/target/macos"
missing=0

usage() {
  cat <<'USAGE'
usage: scripts/build-macos.sh <command>
  check                    show this Mac and check the prerequisites
  web                      serve the browser gallery to this Mac and open it
  gallery                  build target/gallery/macos/Gallery.app
  record [--standard-test] build it, record a session and print the file
  trial                    build the measuring program of the rendering trial
USAGE
}

present() { printf '  ok       %s\n' "$1"; }
absent() {
  missing=$((missing + 1))
  printf '  MISSING  %s\n           Fix: %s\n' "$1" "$2"
}

# rustup installs the Rust version of rust-toolchain.toml by itself, even when only asked what is
# installed. This script installs nothing, so that is switched off everywhere (GAL-030). Command
# output goes to a variable before it is searched: with pipefail, a search that stops early can
# make the command before it look failed.
export RUSTUP_AUTO_INSTALL=0

# A word quoted so that it can be pasted into a shell.
quoted() {
  printf "'%s'" "$(printf '%s' "$1" | sed "s/'/'\\\\''/g")"
}

toolchain() {
  sed -n 's/^channel *= *"\([^"]*\)".*/\1/p' rust-toolchain.toml 2>/dev/null
}

rune_rev() {
  local revs
  revs=$(sed -n 's/.*anomalyco\/rune?rev=\([0-9a-f]\{12\}\).*/\1/p' Cargo.lock)
  local newline=$'\n'
  printf '%s' "${revs%%"$newline"*}"
}

need_macos() {
  if [ "$(uname -s)" = "Darwin" ]; then
    present "macOS"
  else
    absent "macOS" "Run this script on the Mac, in Terminal, not in the container."
    # Nothing else can be checked here.
    exit 1
  fi
}

need_clt() {
  if xcode-select -p >/dev/null 2>&1 && xcrun --find clang >/dev/null 2>&1; then
    present "Xcode command line tools"
  else
    absent "Xcode command line tools" "xcode-select --install"
  fi
}

need_python() {
  # Without the command line tools, running /usr/bin/python3 opens an installer.
  if xcode-select -p >/dev/null 2>&1 && python3 --version >/dev/null 2>&1; then
    present "python3"
  else
    absent "python3" "xcode-select --install"
  fi
}

need_rust() {
  local version toolchains newline=$'\n'
  version=$(toolchain)
  # rustup installs here; a Terminal opened before the installation does not know the folder.
  if [ -d "${HOME:-}/.cargo/bin" ]; then PATH="${PATH}:${HOME}/.cargo/bin"; fi
  if command -v rustup >/dev/null 2>&1; then
    present "rustup"
  else
    absent "rustup" "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh, then open a new Terminal window"
  fi
  toolchains=""
  if command -v rustup >/dev/null 2>&1; then
    # Asked from another folder, so that no rust-toolchain.toml takes part.
    toolchains=$(cd / && RUSTUP_AUTO_INSTALL=0 rustup toolchain list 2>/dev/null)
  fi
  if [[ "${newline}${toolchains}" == *"${newline}${version}-"* ]]; then
    present "the Rust version of rust-toolchain.toml"
  else
    absent "the Rust version of rust-toolchain.toml" \
      "rustup toolchain install ${version} --target wasm32-unknown-unknown"
  fi
}

need_disk() {
  local report free
  report=$(df -g . 2>/dev/null)
  free=$(awk 'NR == 2 { print $4 }' <<<"$report")
  case "$free" in
    '' | *[!0-9]*) free=0 ;;
  esac
  if [ "$free" -ge "$min_free_gb" ]; then
    present "${min_free_gb} GB of free disk space"
  else
    absent "${min_free_gb} GB of free disk space" "free some space, then run this again"
  fi
}

# Stops before anything is built when a prerequisite is missing.
checked() {
  if [ "$missing" -gt 0 ]; then
    exit 1
  fi
}

need_build_tools() {
  need_macos
  need_clt
  need_rust
  need_disk
  checked
}

chip() { sysctl -n machdep.cpu.brand_string 2>/dev/null; }
memory_gb() {
  local bytes
  bytes=$(sysctl -n hw.memsize 2>/dev/null)
  echo $((${bytes:-0} / 1073741824))
}

# The resolution of the main display, or of the first display if none says it is the main one.
resolution() {
  local report
  report=$(system_profiler -json SPDisplaysDataType 2>/dev/null)
  awk -F '"' '
    $2 == "_spdisplays_resolution" { last = $4; if (first == "") first = $4 }
    $2 == "spdisplays_main" && $4 == "spdisplays_yes" { main = last }
    END { print (main != "" ? main : first) }' <<<"$report"
}

host_text() {
  local text
  text="$(sysctl -n hw.model 2>/dev/null); $(chip); $(memory_gb) GB; macOS $(sw_vers -productVersion 2>/dev/null); $(resolution)"
  printf '%.200s' "$text"
}

command_check() {
  if [ "$(uname -s)" = "Darwin" ]; then
    echo "This Mac"
    printf '  chip     %s\n' "$(chip)"
    printf '  memory   %s GB\n' "$(memory_gb)"
    printf '  macOS    %s\n' "$(sw_vers -productVersion 2>/dev/null)"
    printf '  display  %s\n' "$(resolution)"
    echo "Prerequisites"
  fi
  need_macos
  need_clt
  need_python
  need_rust
  need_disk
  checked
  echo "Ready. Nothing else to install."
}

command_web() {
  need_macos
  need_clt
  need_python
  checked
  if [ ! -f "$web_folder/index.html" ]; then
    echo "The browser gallery is not built. The agent builds it in the container with scripts/build-web.sh." >&2
    exit 1
  fi
  # Another program on the port would answer in the server's place. curl says 7 when nothing
  # listens.
  local status=0
  curl -s -o /dev/null --noproxy '*' --max-time 2 "http://127.0.0.1:8000/" || status=$?
  if [ "$status" -ne 7 ]; then
    port_taken
  fi
  # Safari plays a video only from a server that answers range requests, which python's
  # http.server does not. It listens on this Mac only.
  python3 - "$web_folder" 8000 <<'PYTHON' &
import errno, functools, http.server, io, os, re, sys

class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()

    def log_message(self, *args):
        pass

    def send_head(self):
        asked = re.match(r"bytes=(\d+)-(\d*)$", self.headers.get("Range", ""))
        path = self.translate_path(self.path)
        if not asked or not os.path.isfile(path):
            return super().send_head()
        with open(path, "rb") as file:
            data = file.read()
        start = int(asked.group(1))
        end = min(int(asked.group(2) or len(data) - 1), len(data) - 1)
        if start > end:
            self.send_error(416)
            return None
        self.send_response(206)
        self.send_header("Content-Type", self.guess_type(path))
        self.send_header("Content-Range", "bytes %d-%d/%d" % (start, end, len(data)))
        self.send_header("Content-Length", str(end - start + 1))
        self.send_header("Accept-Ranges", "bytes")
        self.end_headers()
        return io.BytesIO(data[start:end + 1])

handler = functools.partial(Handler, directory=sys.argv[1])
try:
    server = http.server.ThreadingHTTPServer(("127.0.0.1", int(sys.argv[2])), handler)
except OSError as error:
    if error.errno != errno.EADDRINUSE:
        raise
    sys.exit(3)
with server:
    server.serve_forever()
PYTHON
  server=$!
  trap 'kill "$server" 2>/dev/null; exit 0' INT TERM
  wait_for_server
  echo "Serving $web_folder on $address. Press Ctrl-C to stop."
  open "$address"
  wait "$server"
}

port_taken() {
  echo "Port 8000 is already used by another program. Stop that program, then run this again." >&2
  exit 1
}

# Waits until the server answers, for at most 10 seconds, or until it has ended.
wait_for_server() {
  local tries=0 status
  while ! curl -s -o /dev/null --noproxy '*' --max-time 2 "http://127.0.0.1:8000/"; do
    if ! kill -0 "$server" 2>/dev/null; then
      status=0
      wait "$server" || status=$?
      if [ "$status" -eq 3 ]; then port_taken; fi
      echo "The server did not start." >&2
      exit 1
    fi
    tries=$((tries + 1))
    if [ "$tries" -ge 50 ]; then
      kill "$server" 2>/dev/null
      echo "The server did not answer within 10 seconds." >&2
      exit 1
    fi
    sleep 0.2
  done
}

# Runs cargo with the pinned toolchain and the Mac's own build folder, and shows the end of the
# log when it fails.
build() {
  local name log
  name=$1
  shift
  mkdir -p target/gallery
  log="$root/target/gallery/build-$name.log"
  echo "Building the $name (the first time takes several minutes)."
  if ! RUSTUP_TOOLCHAIN=$(toolchain) CARGO_TARGET_DIR="$build_folder" \
    cargo build --release --locked "$@" >"$log" 2>&1; then
    tail -n 40 "$log"
    echo "The build failed. The whole log: $log" >&2
    exit 1
  fi
}

bundle() {
  local started
  started=$SECONDS
  build gallery --example gallery --features "$features"
  rm -rf -- "$app"
  mkdir -p "$app/Contents/MacOS" || exit 1
  cp "$build_folder/release/examples/gallery" "$app/Contents/MacOS/gallery" || exit 1
  cat >"$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>rune-kit-extended Gallery</string>
  <key>CFBundleIdentifier</key><string>work.projectious.rune-kit-extended.gallery</string>
  <key>CFBundleExecutable</key><string>gallery</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
  printf 'macos ok: %s, Rune %s, %s s; open it with: open %s\n' \
    "$app" "$(rune_rev)" "$((SECONDS - started))" "$(quoted "$app")"
}

command_gallery() {
  need_build_tools
  bundle
}

command_record() {
  local file status
  need_build_tools
  bundle
  mkdir -p target/gallery/recordings || exit 1
  file="$root/target/gallery/recordings/gallery-$(date -u +%Y-%m-%dT%H%M%SZ).jsonl"
  # Ctrl-C ends the gallery; this script still names the file.
  trap ':' INT
  "$app/Contents/MacOS/gallery" --record "$file" --host "$(host_text)" "$@"
  status=$?
  if [ "$status" -ne 0 ]; then
    printf 'The gallery failed (exit %s). Recording: %s\n' "$status" "$file"
    exit 1
  fi
  printf 'recording ok: %s\n' "$file"
}

command_trial() {
  need_build_tools
  if [ ! -f trial/Cargo.toml ]; then
    echo "The measuring program of the rendering trial is not in this checkout yet: trial/Cargo.toml is missing." >&2
    exit 1
  fi
  build trial --manifest-path trial/Cargo.toml
  echo "trial ok. Run it from $root with:"
  printf '  %s measure\n' "$(quoted "$build_folder/release/rendering-trial")"
}

main() {
  case "${1:-}" in
    check | web | gallery | trial)
      if [ "$#" -ne 1 ]; then
        usage >&2
        exit 2
      fi
      "command_$1"
      ;;
    record)
      shift
      if [ "$#" -gt 1 ] || { [ "$#" -eq 1 ] && [ "$1" != "--standard-test" ]; }; then
        usage >&2
        exit 2
      fi
      command_record "$@"
      ;;
    -h | --help) usage ;;
    *)
      usage >&2
      exit 2
      ;;
  esac
}

main "$@"
