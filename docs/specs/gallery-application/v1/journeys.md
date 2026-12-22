# gallery-application: acceptance journeys (feature, v1)

Each journey is observable; the cited requirements make it testable.

## J1 The owner opens the gallery in the browser

1. In the container, `scripts/build-web.sh` writes `target/gallery/web` and prints the `web ok` line
   (`GAL-001`, `GAL-027`, `GAL-024`). Without `wasm-bindgen` it exits with 1 and prints the install command
   (`GAL-028`).
2. On the Mac, `scripts/build-macos.sh web` opens `http://localhost:8000` in the browser; another computer
   cannot reach it (`GAL-021`, `GAL-025`).
3. The overview shows the Rune revision and "WebGPU" (`GAL-002`, `GAL-003`).
4. On the page "Plot trial", zoom into 100,000 samples, then switch to dark: the zoom stays (`GAL-004`,
   `GAL-008`).
5. Drag a Gantt bar: it stays and the text says "Accepted". Turn the switch off and drag again: the bar jumps
   back and the text says "Rejected" (`GAL-005`). Zoom, and move a task by a day, with the keyboard alone
   (`GAL-009`).
6. On the page "Video", press Play: the clip runs without sound (`GAL-006`).
7. On the page "Data grid", the notice names F-08, F-14 and F-15 (`GAL-007`).
8. Start a browser with WebGPU turned off: the overview says "CPU", and plots still work (`GAL-029`).
9. The browser's network view shows only requests for the gallery's own files (`GAL-026`).

## J2 The owner prepares the Mac and builds the application

1. `scripts/build-macos.sh` without a command prints the usage and exits with 2 (`GAL-018`).
2. `scripts/build-macos.sh check` without Rust prints `MISSING` with the install command and exits with 1;
   nothing was installed (`GAL-019`, `GAL-030`).
3. With everything present, `gallery` builds `Gallery.app` under `target/`; the container's build folders are
   unchanged (`GAL-018`, `GAL-022`).
4. Break the source and build: the last 40 log lines and the log's path are printed, exit 1 (`GAL-020`).
5. In the container, every command exits with 1 and says to use the Mac (`GAL-019`).

## J3 An agent checks every page without a window

1. `cargo test` renders every page in both appearances, checks roles and names, and writes the PNG files
   (`GAL-011`, `GAL-013`).
2. A test reaches every page by keyboard and drags a bar with an accepting and a rejecting host (`GAL-009`,
   `GAL-012`).
3. A literal color in the gallery's source is found in review (`GAL-010`).
4. `docs/gallery.md` has at most five steps for each way to open the gallery (`GAL-023`).
