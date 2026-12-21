# gallery-application: acceptance journeys (feature, v1)

Each journey is observable; the cited requirements make it testable.

## J1 Browse the gallery on Linux

1. Run `cargo xtask gallery window` in a rebuilt container: it starts a virtual display, the gallery
   runs for `settle_s` seconds, the screenshot `window.png` is not a single color, and the command
   prints `window ok` and exits with 0 (`GAL-001`, `GAL-014`, `GAL-017`).
2. In the screenshot, the navigation lists the pages of `page` in order and `Overview` is selected; the
   overview shows the crate version, the 12-character Rune revision, the features, `linux` and
   `aarch64`, and the profile (`GAL-002`, `GAL-003`).
3. Uninstall `xwd` and run the command again: it exits with 2 and names `xwd` and the packages of
   `container_packages` (`GAL-015`).

## J2 Every page, every appearance, without a window

1. `cargo test` runs the gallery's headless tests: each page renders in each appearance, the
   accessibility tree holds the roles and names of `accessibility`, and each capability page shows its
   stories or the empty state with its roadmap items (`GAL-004`, `GAL-005`, `GAL-011`).
2. A test moves from the first page to the last with the Down key only, and changes the appearance with
   Left and Right (`GAL-006`, `GAL-008`, `GAL-012`).
3. `cargo xtask check` passes and its `test` step includes these tests; it starts no display and no
   macOS build (`GAL-016`).
4. `cargo xtask fitness no-literal-color` passes with the gallery's files included; a literal color in
   `examples/gallery/main.rs` makes it fail (`GAL-009`).
5. A test checks that the `diagrams` page shows "Not yet planned in the roadmap." while it has no story
   (`GAL-005`).

## J3 Snapshots for review

1. Run `cargo xtask gallery snapshots` with no display server: it writes 24 PNG files named
   `<page>-<appearance>.png` under `target/gallery/snapshots`, each 2400x1600, and prints one line per
   file (`GAL-007`, `GAL-013`).
2. `charts-neutral-dark.png` shows the dark appearance on the navigation and the page at once
   (`GAL-006`).

## J4 Build the macOS bundles on the Mac

1. Run `scripts/build-macos.sh` in the container: it exits with 1 and says it must run on macOS
   (`GAL-019`).
2. On the Mac, in the repository folder, run it with Rust installed: it builds both targets in
   parallel in release, writes one bundle per target of `macos.targets` with its checksum, prints a
   `macos ok` line per target, and exits with 0 (`GAL-018`, `GAL-021`).
3. Break the build for `x86_64-apple-darwin` only (for example with a target-specific compile error in
   a copy): the script prints that target's log, still finishes `aarch64-apple-darwin`, and exits with 1
   (`GAL-020`).
4. `Info.plist` holds the keys of `macos.bundle`; `git status` shows no output files (`GAL-024`).
5. In the container, `cargo xtask budget` still passes and its build folders are untouched by the Mac
   build (`GAL-022`).
6. The owner opens the bundle for the Mac's architecture (no automated test in this version).

## J5 Read the guide

1. `docs/gallery.md` explains the two commands, the Mac script and its prerequisites, where the bundles
   appear, and that the macOS build is a review build that does not change the support level
   (`GAL-023`).

## J6 Safe by construction

1. A review of `xtask/src` shows that `cargo xtask gallery` starts only `cargo`, the gallery, `Xvfb`
   and `xwd`, writes only under `target/`, and starts `Xvfb` with `-nolisten tcp` (`GAL-025`); a review
   of `scripts/build-macos.sh` shows it writes only its build folder and bundle folder (`GAL-024`).
2. A review of `examples/gallery/` shows no file, process, network or clock access and only synthetic
   fixtures (`GAL-010`, `GAL-026`).
