# gallery-application: overview (feature, v1)

Informative. The requirements and the interface catalog are normative.

## Goal

A test application, the gallery, shows every component of the library as it is built. It is tested on
Linux in the development container, headless and in a real window. For the owner's Mac, a host script
builds it on the Mac itself, as aibox builds its macOS binaries, so the owner can review it on the
reference desktop.

## What this feature delivers

- The example `gallery` (`RKA-002`, `RKA-053`): navigation, an overview page, one page per capability
  area, three appearances, keyboard access, and 24 named scenes.
- Headless tests in `cargo test`, so `cargo xtask check` covers the gallery.
- `cargo xtask gallery snapshots`: PNG files of every scene, rendered offscreen on the CPU-backed GPU
  driver.
- `cargo xtask gallery window`: a real window under a virtual display, with a screenshot.
- `scripts/build-macos.sh`, run on the Mac: application bundles for Apple silicon and Intel, built in
  parallel, following aibox's `scripts/build-macos.sh` (`lts/v0`).
- Container packages in `.devcontainer/Dockerfile.local`, and a guide, `docs/gallery.md`.

## Design notes

- **Pages fill themselves.** Each capability page lists the stories of `view.stories` (`RKA-063`).
  Until a roadmap item adds stories, the page shows an honest empty state with the planned items. The
  story type and catalogue come from F-04; until F-04, the catalogue is empty.
- **Window features stay out of the library.** Rune opens windows on Linux only with its `x11` or
  Wayland support and on macOS only with `metal-backend`; the library leaves both off (`RKA-076`). The
  gallery gets them as target-specific dev-dependencies. This changes the dev-dependency list fixed by
  `workspace-and-checks@v1` (`WSC-002`), so this feature needs `workspace-and-checks@v2`.
- **Trial on 2026-12-21** (scratch app, Rune `834d403`, container without GPU):
  - Mesa's software Vulkan driver (llvmpipe) and Xvfb run a Rune window; text and background render.
    A filled accent bar showed vertical stripes in the window screenshot but not in `--snap`; this is
    open (see questions).
  - `--snap` needs Rune's `devtools` (or `tooling`) feature; with it, a scene renders offscreen at scale
    2 in about 25 ms after 0.8 s of GPU start.
  - Everything compiles for `aarch64-apple-darwin` from Linux, including the Metal backend; linking
    there would need Apple's SDK copied into the container. The owner chose aibox's approach instead
    (2026-12-21): build on the Mac with the Mac's own tools.
- **Build folder on the Mac.** The repository folder is shared with the container, so the script uses
  `target/macos`; the container's `target/debug` and `target/budget` stay untouched.
- **Why a release build for macOS?** The owner reviews look and speed; a debug Rune is much slower.
  F-03 may reuse the bundle for its measurements on the reference desktop.

## Out of scope

- Testing the macOS bundle automatically, signing with a developer identity, notarization and a
  universal binary. Release-grade host phases follow the host-gated release standards with F-34.
- Windows and web builds of the gallery (F-43 covers builds per target).
- Stories themselves (F-04 and each component item).

## Open questions for the owner

| No. | Question | Draft assumes |
|---|---|---|
| G1 | Answered 2026-12-21: build on the Mac with a host script, as aibox does; no SDK in the container. | — |
| G2 | Is a release build right for review, at the cost of a longer first macOS build? | yes |
| G3 | Should the gallery be in E0, so the macOS route is proven early, even though it shows only empty pages until F-04? | yes, E0 |
| G4 | The stripes in the Xvfb window screenshot: accept as a software-renderer limit if `--snap` is clean, or block until explained? | investigate in the implementation, not block |
| G5 | Does the Mac have the Rust toolchain of `rust-toolchain.toml` (1.99.1) and the Xcode command line tools, as for aibox? | yes |
