# gallery-application: overview (feature, v1)

Informative. The requirements and the interface catalog are normative.

## Goal

A test application, the gallery, shows every component of the library as it is built. It is tested on
Linux in the development container, headless and in a real window, and it is built for the owner's Mac
from the same container, so the owner can review it on the reference desktop without a Rust setup on
the Mac.

## What this feature delivers

- The example `gallery` (`RKA-002`, `RKA-053`): navigation, an overview page, one page per capability
  area, three appearances, keyboard access, and 24 named scenes.
- Headless tests in `cargo test`, so `cargo xtask check` covers the gallery.
- `cargo xtask gallery snapshots`: PNG files of every scene, rendered offscreen on the CPU-backed GPU
  driver.
- `cargo xtask gallery window`: a real window under a virtual display, with a screenshot.
- `cargo xtask gallery macos`: an application bundle for Apple silicon, cross-linked in the container.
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
  - Everything compiles for `aarch64-apple-darwin`, including the Metal backend. On stable Rust only
    the `cc` linker flavor is allowed, so a small wrapper translates rustc's arguments for the
    toolchain's `ld64.lld`. Without an SDK, the link stops only at Apple's system libraries and
    frameworks (`libSystem`, `libobjc`, 18 frameworks), so the SDK is the one missing input.
- **Why not build on the Mac?** It would need Rust and the Rune checkout on the Mac and a second build
  folder. Building in the container keeps one setup; the Mac only opens the result.
- **Why a release build for macOS?** The owner reviews look and speed; a debug Rune is much slower.
  F-03 may reuse the bundle for its measurements on the reference desktop.

## Out of scope

- Testing the macOS bundle automatically, signing with a developer identity, notarization, Intel Macs
  and a universal binary.
- Windows and web builds of the gallery (F-43 covers builds per target).
- Stories themselves (F-04 and each component item).

## Open questions for the owner

| No. | Question | Draft assumes |
|---|---|---|
| G1 | The Apple SDK licence allows use on Apple-branded computers. The container runs on your Mac; is copying the SDK into the repository folder (ignored by Git) acceptable to you? | yes |
| G2 | Is a release build right for review, at the cost of a longer first macOS build? | yes |
| G3 | Should the gallery be in E0, so the macOS route is proven early, even though it shows only empty pages until F-04? | yes, E0 |
| G4 | The stripes in the Xvfb window screenshot: accept as a software-renderer limit if `--snap` is clean, or block until explained? | investigate in the implementation, not block |
