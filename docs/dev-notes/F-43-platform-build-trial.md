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
