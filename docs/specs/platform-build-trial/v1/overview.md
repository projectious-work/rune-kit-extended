# platform-build-trial: overview (feature, v1)

Non-normative. Requirements (`PBT-NNN`) are in `requirements.md`, values in `interfaces.toml`.

## Goal

Developers see with one command whether the crate, with all features together, builds for each supported
platform and passes its headless tests where the machine can run them (roadmap item F-43). The results
are evidence for `RKA-079` and input for the compatibility record (F-36).

## What this feature delivers

- `cargo xtask platform`: three steps (`check`, `build`, `headless`) for each of the six targets, with one
  result line each. What a machine cannot do is skipped with a reason.
- A table of results in the development note, written by hand.
- A section in `CONTRIBUTING.md` for the container and the Mac.

## Design notes

- **Each machine does its part.** The container covers Linux and the web and type-checks macOS and
  Windows. The Mac builds and tests macOS.
- **A folder of its own on the Mac.** The Mac and the container share the repository folder, so the Mac
  builds into `target/mac`.
- **What `build` proves.** It compiles the library. An executable is linked only where `headless` runs;
  for the web, the gallery (F-44) links one.
- **Browsers** draw with WebGPU, or with Rune's CPU renderer without it. One web build serves both, so
  there is one web target and no variant.

## Out of scope

Single features per platform (phase E5), web tests, emulators, opening the gallery in a browser (F-44),
`compatibility.toml` (F-36), release builds and frame times (F-03).

## Answered questions

| Question | Answer (2026-12-22) |
|---|---|
| Which feature sets? | All features together; single features wait for E5 |
| Does a type check count as a build for Windows and macOS on Linux? | Yes |
| How do macOS builds run? | On the Mac, with its own tools and `target/mac` |
| Are there a web test runner and an emulator? | Not now; the gallery is opened in a browser |
| Is Rosetta 2 on the Mac? | Assumed; without it, `headless` of `x86_64-apple-darwin` fails |
| How are results recorded? | By hand, in one table |
| Who frees disk space? | The person running it, with `cargo clean` |
