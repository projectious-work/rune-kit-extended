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

## J4 Build the macOS bundle

1. Without an SDK, run `cargo xtask gallery macos`: it exits with 2 and prints the copy instruction of
   `macos.sdk` (`GAL-020`).
2. The owner runs that instruction once on the Mac. Run the command again in the container: it builds
   the gallery for `aarch64-apple-darwin` in release, writes the bundle of `macos.bundle`, prints
   `macos ok` with path, size, revision and time, and exits with 0 (`GAL-018`, `GAL-021`).
3. `Contents/MacOS/gallery` is an `arm64` Mach-O file with a code signature load command, and
   `Info.plist` holds the keys of `macos.bundle` (`GAL-019`).
4. `git status` shows neither the SDK nor the bundle, and the bundle contains no SDK file (`GAL-024`).
5. `cargo xtask budget` still passes, and the Linux build of the crate has the same Rune and Rune Kit
   features as before (`GAL-022`).
6. The owner opens the bundle from the repository folder on the Mac (no test in this version).

## J5 Read the guide

1. `docs/gallery.md` explains the three commands, the one-time SDK copy, the bundle's place on the Mac,
   and that the macOS build is a review build that does not change the support level (`GAL-023`).

## J6 Safe by construction

1. A review of `xtask/src` shows that `cargo xtask gallery` starts only `cargo`, the gallery, `Xvfb`
   and `xwd`, writes only under `target/`, and starts `Xvfb` with `-nolisten tcp` (`GAL-025`).
2. A review of `examples/gallery/` shows no file, process, network or clock access and only synthetic
   fixtures (`GAL-010`, `GAL-026`).
