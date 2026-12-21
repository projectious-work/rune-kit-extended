# platform-build-trial: overview (feature, v1)

Non-normative. Requirements (`PBT-NNN`) are in `requirements.md`, values in `interfaces.toml`.

## Goal

Developers see, for each platform of the concept (`RKE-046`) and each Cargo feature, whether the crate
builds and whether its headless tests pass, and how long that takes. The results are evidence for the
release rule `RKA-079` and the input of the compatibility record (F-36, `RKA-061`, `RKE-069`).

## What this feature delivers

- `cargo xtask platform`: a matrix of the six targets of the architecture catalog × the feature sets
  (all features, each feature alone, and all features with Rune's `webgl` for the web), with four steps
  per cell: `check`, `build`, `build-tests`, `headless`.
- Host rules: each machine does what it can and skips the rest with a stated reason. A skip is not a
  failure. The development container type-checks everything, links Linux (x86-64 with the cross
  compiler that is already installed) and the web, and runs the tests for aarch64 Linux. The owner's Mac
  links and runs both macOS targets (x86-64 through Rosetta 2).
- Levels per cell, from the catalog's `compatibility_record.levels`: `build` or `headless`. `inspected`
  stays manual (`RKA-053`, the gallery of F-44).
- `--plan`, which shows what a host would run without building; `--cold` for comparable cold times;
  `--record`, which merges the results into `docs/platform-trial.toml`.
- The first record: one cold run of the whole matrix in the development container (`PBT-025`).

## Design notes

- Targets and features come from the architecture catalog, as in `workspace-and-checks@v1`; a new
  feature or target needs no change to `xtask`.
- One build folder per host and target under `target/platform/`. The repository folder is shared with
  the Mac, so Mac and container builds must not share a folder, and separate folders per target make
  cold times comparable. Disk use is larger; see question Q6.
- Rune is compiled once per distinct set of Rune Kit features per target; the 15 feature sets reduce
  to 8 distinct Rune builds per target. The first full cold run will show the real time.
- The trial runs every cell after a failure, so one run shows all problems; within a cell, later steps
  are skipped after a failure, because they would fail for the same reason.
- `check` for macOS and Windows on Linux counts as level `build`, because the architecture names that
  command and host for them (`RKA-079`, `target`). On the Mac, macOS needs a real `build`.
- The trial is slow and is not part of `cargo xtask check`. It is run before a release and after a
  Rune or toolchain change.
- The record keeps one entry per host, target and feature set, so container and Mac results live side
  by side. F-36 decides how they become `platforms` in `compatibility.toml`.
- Early evidence (`docs/dev-notes/F-43-platform-build-trial.md`): with all features, wasm32 builds in
  52 s, and Windows and both macOS targets pass `cargo check` from the container.

## Out of scope

- Running the gallery and inspecting it on a machine or browser (level `inspected`, `RKA-053`), and the
  macOS gallery application on the Mac (F-44).
- Writing `compatibility.toml` and its check (F-36).
- Release builds and frame times (`RKA-047`, F-03).

## Open questions for the owner

| # | Question | Proposal in this draft |
|---|---|---|
| Q1 | `workspace-and-checks@v1` (`WSC-023`) says `xtask` writes only under `target/` and reads only repository files. The trial also writes `docs/platform-trial.toml` (with `--record`), reads the standard-library folder that `rustc` names, and looks for a cross linker on the `PATH`. Accept a `workspace-and-checks@v2` that widens `WSC-023` to these, freezing with or before this version? | yes; the alternative, writing the record under `target/` and copying it by hand, is error-prone |
| Q2 | Headless tests for the web: which test runner (for example `wasm-bindgen-test` with Node or a headless browser), and may the development container get it? Until then, the web reaches only level `build`. | leave for a later version; v1 skips with `no-wasm-runner` |
| Q3 | Windows: there is no Windows machine and no MSVC linker. Accept `check` as level `build`, as the architecture says, or should a later version link with a downloaded Windows SDK (licence terms) or a borrowed machine? | accept `check` for now |
| Q4 | x86-64 Linux from the aarch64 container links with `x86_64-linux-gnu-gcc` and GNU `ld`, not `lld` (`RKA-078` covers the repository's own setting). Acceptable? Its tests cannot run without an x86-64 machine or an emulator such as `qemu-user`; should the container get one? | accept GNU `ld` for this cross case; no emulator in v1 |
| Q5 | Rosetta 2: is it installed on the Mac? If not, `headless` of `x86_64-apple-darwin` fails rather than skips. | assume installed |
| Q6 | Disk: one build folder per target and host, with Rune built up to 8 times per target, can need many gigabytes, and the disk was 94 % full on 2026-12-20. Should the trial empty each target's folder after its run (a later `--clean` option), or is `rm -r target/platform` by hand enough? | by hand for v1; the first run measures the size |
| Q7 | Answered 2026-12-21: by default `all` per target (and `all+webgl` for the web); the full matrix on request and for the record of PBT-025. | — |
| Q8 | On the Mac, `cargo xtask` itself is built in `target/debug`, which the container also uses. Run it there with `CARGO_TARGET_DIR=target/mac`, and does the Mac have Rust 1.99.1 with both macOS targets installed? | yes; `CONTRIBUTING.md` shows the command |
| Q9 | Answered 2026-12-21 by the choice for F-44: macOS builds run on the Mac with its own tools, as aibox does; there is no cross-linking from the container. On the Mac, the trial reaches `build` and `headless` for macOS (Q8). | — |
| Q10 | Is the web variant right: WebGPU by default and WebGL2 with `rune/webgl`? Rune has further web features (`web-browser`, `web-surface`); which a browser run needs is a question for the inspection, not for this trial. | yes |
| Q11 | The record's `commit` does not show uncommitted changes. Should the trial refuse `--record` on a working tree with changes? Detecting that needs `git`, a process that `WSC-023` does not allow. | no; record from a clean checkout by convention |
