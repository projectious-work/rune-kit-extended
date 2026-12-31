# F-43 Platform build trial: development note

## 2026-12-21 First build of the skeleton for every target

**Roadmap item:** F-43, status `planned`; no specification yet. This entry records early evidence that
was gathered while F-02 was built, so that the owner's decision to support the web (concept `RKE-046`)
rests on a measurement. **Reader:** the author of the F-43 specification.

**What was run.** In the development container (Linux, aarch64, 8 cores, 10 GB memory, 6 jobs, container
disk), on the F-02 implementation (the code of commit 9ca8109 of `feat/f-02-workspace-and-checks`;
measured just before a rebase that changed only specification files), with all features:

| Target | Command | Result | Time |
|---|---|---|---|
| `wasm32-unknown-unknown` | `cargo build --lib --all-features` | built | 52 s |
| `x86_64-pc-windows-msvc` | `cargo check --lib --all-features` | passed | 29 s |
| `aarch64-apple-darwin` | `cargo check --lib --all-features` | passed | 29 s |
| `x86_64-apple-darwin` | `cargo check --lib --all-features` | passed | 31 s |
| `aarch64-unknown-linux-gnu` | `cargo build`, tests | passed | in F-02's gate |

**What this proves.** Rune and Rune Kit at `834d403`, with the Rune and Rune Kit features of every Cargo
feature, compile for all four platform families from Linux; the WebAssembly library also links. The crate
has no components yet, so this says nothing about code that later features add, and nothing about
running: no browser, Mac or Windows machine was used.

**Open for the specification of F-43.** Linking for macOS and Windows from Linux (needs their SDKs, or
the owner's Mac); running the headless suite for `wasm32` (a WebAssembly test runner); `x86_64-unknown-
linux-gnu` from this aarch64 container (needs a cross C compiler for linking); which Rune features a
browser build needs (WebGPU or `webgl`).

## 2026-12-22 The trial in the development container

**Roadmap item:** F-43. **Specification:** `platform-build-trial@v1` (frozen), basis
`rune-kit-extended-architecture@v2` (frozen). **Reader:** the owner and whoever compares a later run.

`cargo xtask platform` exists. It was run in the development container (Linux, aarch64, 8 cores, 10 GB
memory, `CARGO_BUILD_JOBS=4`) at commit `beb96e7cb537`, with Rune at `24916ef`: 10 steps passed, none
failed, 8 were skipped, exit code 0. The standard libraries of all six targets were installed with
`rustup target add`.

The times are not comparable measurements: other builds ran on the same machine (load about 60 during
the `wasm32` build), and the target folder was partly filled. The rows of the owner's Mac are still
missing. This result says nothing about code that later features add, and nothing about a browser, a Mac
or a Windows machine.

## 2026-12-22 Results of cargo xtask platform

| Date | Commit | Host | Target | Check | Build | Headless | Level | Note |
|---|---|---|---|---|---|---|---|---|
| 2026-12-22 | beb96e7cb537 | aarch64-unknown-linux-gnu | x86_64-unknown-linux-gnu | ok 239.6 s | ok 228.3 s | skip | build | headless: this host cannot run it |
| 2026-12-22 | beb96e7cb537 | aarch64-unknown-linux-gnu | aarch64-unknown-linux-gnu | ok 46.5 s | ok 87.4 s | ok 75.5 s | headless | — |
| 2026-12-22 | beb96e7cb537 | aarch64-unknown-linux-gnu | aarch64-apple-darwin | ok 98.6 s | skip | skip | build | this host cannot link or run it |
| 2026-12-22 | beb96e7cb537 | aarch64-unknown-linux-gnu | x86_64-apple-darwin | ok 135.3 s | skip | skip | build | this host cannot link or run it |
| 2026-12-22 | beb96e7cb537 | aarch64-unknown-linux-gnu | x86_64-pc-windows-msvc | ok 167.2 s | skip | skip | build | this host cannot link or run it |
| 2026-12-22 | beb96e7cb537 | aarch64-unknown-linux-gnu | wasm32-unknown-unknown | ok 136.6 s | ok 1822.5 s | skip | build | headless: no web test runner |
| 2026-12-25 | 43b456c88b0b | x86_64-unknown-linux-gnu | x86_64-unknown-linux-gnu | ok 103.8 s | ok 164.7 s | ok 756.8 s | headless | — |
| 2026-12-25 | 43b456c88b0b | x86_64-unknown-linux-gnu | aarch64-unknown-linux-gnu | ok 68.7 s | ok 110.3 s | skip | build | headless: this host cannot run it |
| 2026-12-25 | 43b456c88b0b | x86_64-unknown-linux-gnu | aarch64-apple-darwin | ok 70.2 s | skip | skip | build | this host cannot link or run it |
| 2026-12-25 | 43b456c88b0b | x86_64-unknown-linux-gnu | x86_64-apple-darwin | ok 71.3 s | skip | skip | build | this host cannot link or run it |
| 2026-12-25 | 43b456c88b0b | x86_64-unknown-linux-gnu | x86_64-pc-windows-msvc | ok 79.7 s | skip | skip | build | this host cannot link or run it |
| 2026-12-25 | 43b456c88b0b | x86_64-unknown-linux-gnu | wasm32-unknown-unknown | ok 83.6 s | ok 113.6 s | skip | build | headless: no web test runner |
| 2026-12-25 | not recorded | aarch64-apple-darwin | aarch64-apple-darwin | ok 33.6 s | ok 51.8 s | FAIL 203.4 s | build | one test assumed the Ctrl key, see below |
| 2026-12-25 | not recorded | aarch64-apple-darwin | wasm32-unknown-unknown | ok 43.7 s | ok 57.5 s | skip | build | headless: no web test runner |

## 2026-12-25 The components of E1 to E3 before v0.1.0

**Roadmap item:** F-43, specification `platform-build-trial@v1`. **Reader:** whoever prepares the release.

The rows of 2026-12-25 above are the first with the components of E1 to E3 and Rune at `6e57ad774e94`, run in a
cloud container (Linux, x86_64, 4 cores): 10 steps passed, none failed, 8 were skipped. Other builds ran at the same
time, so the times are no measurements.

The slow tests of the checks (`cargo test -p xtask -- --ignored`) pass except `build_with_ld_lld_on_path_uses_it`
(`WSC-010`). On x86_64 an `ld.lld` on the `PATH` is not started by the build; PR #61 names the reason: `rustc` puts its own
`lld` first. The binary is linked with `lld` all the same. The correction needs a new version of
`workspace-and-checks`. Both linker tests also need a `PATH` whose folder with `cc` has no `ld.lld`.

## 2026-12-25 First run on the owner's Mac

**Roadmap item:** F-43, specification `platform-build-trial@v1`. **Reader:** whoever prepares the release.

`cargo xtask platform` ran on the owner's Mac (Apple silicon, macOS 27.3.1), on a fresh clone of `main`; the output does
not name the commit: 4 steps passed, 1 failed, 13 were skipped
because the standard library of the target was not installed. `doc014_text_can_be_selected_and_copied` failed. It
pressed Ctrl+C, and on macOS Rune copies with Command+C. The fault was in the test: the owner copied text of a report
page and of a data table with Command+C in the web gallery on the same Mac. The tests that send a shortcut now hold
Rune's primary modifier (`Mods::cmd`), which is Command on macOS and Ctrl elsewhere.

Cargo stops at the first test file that fails, so the files after `document_viewer` did not run in this trial.

There is no Intel Mac to test on, so the owner decided to leave `x86_64-apple-darwin` out of the runs on the Mac. That
target is only checked from Linux.

After the correction, `cargo test --lib --tests --all-features --locked --target aarch64-apple-darwin --no-fail-fast` ran
on the same Mac at `6c87a17`: all 840 tests of the library passed. The record therefore lists `aarch64-apple-darwin` at
level `headless`.

## 2026-12-31 Results for v0.2.1

**Roadmap item:** F-43, specification `platform-build-trial@v1`. **Reader:** whoever prepares the next release.

`cargo xtask platform` ran for the release v0.2.1 in a cloud container (Linux, x86_64) and on the owner's Mac (Apple silicon):
10 steps passed and 8 were skipped in the container, 5 passed and 13 were skipped on the Mac, none failed. The released commit
differs from the tested one only in the compatibility record. Parts came from the build cache, so the times are no measurements.

| Date | Commit | Host | Target | Check | Build | Headless | Level | Note |
|---|---|---|---|---|---|---|---|---|
| 2026-12-31 | 38298389 | x86_64-unknown-linux-gnu | x86_64-unknown-linux-gnu | ok 73.5 s | ok 100.2 s | ok 1296.2 s | headless | — |
| 2026-12-31 | 38298389 | x86_64-unknown-linux-gnu | aarch64-unknown-linux-gnu | ok 68.7 s | ok 102.6 s | skip | build | headless: this host cannot run it |
| 2026-12-31 | 38298389 | x86_64-unknown-linux-gnu | aarch64-apple-darwin | ok 77.9 s | skip | skip | build | this host cannot link or run it |
| 2026-12-31 | 38298389 | x86_64-unknown-linux-gnu | x86_64-apple-darwin | ok 66.3 s | skip | skip | build | this host cannot link or run it |
| 2026-12-31 | 38298389 | x86_64-unknown-linux-gnu | x86_64-pc-windows-msvc | ok 14.1 s | skip | skip | build | this host cannot link or run it |
| 2026-12-31 | 38298389 | x86_64-unknown-linux-gnu | wasm32-unknown-unknown | ok 77.1 s | ok 105.6 s | skip | build | headless: no web test runner |
| 2026-12-31 | 38298389 | aarch64-apple-darwin | aarch64-apple-darwin | ok 0.1 s | ok 0.1 s | ok 998.5 s | headless | check and build from the cache of an earlier run |
| 2026-12-31 | 38298389 | aarch64-apple-darwin | wasm32-unknown-unknown | ok 7.2 s | ok 22.4 s | skip | build | headless: no web test runner |
