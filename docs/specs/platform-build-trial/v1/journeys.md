# platform-build-trial: acceptance journeys (feature, v1)

Each journey is observable; the cited requirements make it testable. Journeys J1 to J4 run in the
development container (host `aarch64-unknown-linux-gnu`) with the standard libraries of every target
installed and `x86_64-linux-gnu-gcc` on the `PATH`. The counts assume the 14 features and 6 targets of
the catalog. **Full matrix** means `--features all --features each --features all+webgl`: 91 cells (6 targets × 15 feature sets, and `all+webgl` for
`wasm32-unknown-unknown`) of 4 steps each. Without `--features`, 7 cells run.

## J1 Plan the trial

1. `cargo xtask platform --plan --features all --features each --features all+webgl` prints one plan line per step, targets in the catalog's order, for each
   target the set `all`, then each feature in the catalog's order, then `all+webgl` for
   `wasm32-unknown-unknown` only (`PBT-001`, `PBT-003`, `PBT-016`). Per feature set:
   `x86_64-unknown-linux-gnu` runs `check`, `build`, `build-tests` and skips `headless` with
   `this host cannot run x86_64-unknown-linux-gnu`; `aarch64-unknown-linux-gnu` runs all four steps;
   both macOS targets and `x86_64-pc-windows-msvc` run `check` and skip `build` and `build-tests` as
   `cannot-link` and `headless` as `cannot-run`; `wasm32-unknown-unknown` runs three steps and skips
   `headless` with `no test runner for wasm32 in this version` (`PBT-006`, `PBT-008`). The last line is
   `plan: 198 to run, 166 skipped`; the exit code is 0.
2. After step 1, `target/platform/` was neither created nor changed, and `docs/platform-trial.toml` is
   unchanged (`PBT-016`, `PBT-028`).
3. `cargo xtask platform --plan --host aarch64-apple-darwin --features all --features each --features all+webgl` plans both macOS targets with all four
   steps and both Linux targets with `check` only, and ends with `plan: 213 to run, 151 skipped`
   (`PBT-017`, `PBT-006`).
4. `cargo xtask platform --plan --target wasm32-unknown-unknown --features all+webgl` prints exactly
   four plan lines, for the one cell (`PBT-004`, `PBT-003`).
5. Each of these exits with 2 and prints the reason, the known targets and the known feature sets on
   standard error: `--features nope`; `--target x86_64-pc-windows-msvc --features all+webgl`;
   `--host aarch64-apple-darwin` without `--plan`; `--plan --record`; `--machine x` without `--record`;
   `--record --machine "a;b"` (`PBT-004`, `PBT-015`, `PBT-017`, `PBT-021`).
6. In a copy of the repository, remove the feature `serde` from the catalog's `feature` list: the plan
   of the copy has no cell with the set `serde` and `--features serde` is a usage error, without a
   change to `xtask` (`PBT-002`).
7. With a `PATH` on which `x86_64-linux-gnu-gcc` is not found, the plan skips `build`, `build-tests` and
   `headless` of `x86_64-unknown-linux-gnu` with `cross linker x86_64-linux-gnu-gcc not found on PATH`
   (`PBT-008`).
8. With a `rustc` first on the `PATH` that forwards to the real one but answers
   `--print target-libdir --target wasm32-unknown-unknown` with an empty folder, the plan skips all
   four steps of every `wasm32-unknown-unknown` cell with `no standard library for
   wasm32-unknown-unknown` (`PBT-007`).
9. `cargo xtask platform --plan` without `--features` plans 7 cells: `all` on every target and
   `all+webgl` on `wasm32-unknown-unknown`, and ends with `plan: 16 to run, 12 skipped` (`PBT-004`).

## J2 Run the full trial in the development container

1. `cargo xtask platform --cold --record --machine "development container, 8 cores, 10 GB" --features all --features each --features all+webgl` prints a
   step line for every step of J1.1, with seconds for the run ones; after each cell a level line:
   `headless` for `aarch64-unknown-linux-gnu`, `build` for every other target where all run steps
   passed; after each target a time line equal to the sum of its step seconds; then the summary and
   `recorded 91 results in docs/platform-trial.toml`. The exit code is 0 when no step failed and 1
   otherwise (`PBT-001`, `PBT-011`, `PBT-013`, `PBT-014`, `PBT-015`, `PBT-019`).
2. Before the first step of each target, its folder `target/platform/aarch64-unknown-linux-gnu/<target>/`
   was emptied, and each run step left a log `target/platform/aarch64-unknown-linux-gnu/logs/<target>.<set>.<step>.log`
   holding Cargo's output; skipped steps left none (`PBT-005`, `PBT-012`, `PBT-018`).
3. The test binaries of `x86_64-unknown-linux-gnu` are x86-64 ELF files, linked with
   `x86_64-linux-gnu-gcc` (`PBT-008`).
4. With `CARGO` set to a wrapper that writes its environment to a file under `target/` and then starts
   Cargo, each step's environment equals the trial's, except `CARGO_TARGET_DIR` and, for
   `x86_64-unknown-linux-gnu`, `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER`; the wrapper received the
   arguments of `steps` and `step_arguments` (`PBT-005`, `PBT-009`).
5. `docs/platform-trial.toml` begins with the header of `record`, has `record_version = 1` and 91
   entries with host `aarch64-unknown-linux-gnu`, sorted as `record.order`, each with the fields of
   `record.entry`: the machine label of step 1, today's UTC date, `commit` equal to
   `git rev-parse --short=12 HEAD`, `rune_rev = "834d403ecb1a"`, `toolchain = "1.99.1"`, `cold = true`
   for the set `all` of each target and `false` otherwise, `graphics` only on `wasm32-unknown-unknown`
   entries (`PBT-019`, `PBT-020`, `PBT-021`, `PBT-025`).
6. The record contains neither the repository root, nor the value of `HOME`, nor the user name, nor the
   host name, nor any word that begins with `/` (`PBT-029`).
7. Run `cargo xtask check`: no line begins with `platform:`, `plan ` or `level `, and
   `target/platform/` is unchanged (`PBT-024`).
8. Traced with `strace -f -e trace=execve,openat`, the processes that the `xtask` process starts itself
   are only `cargo` and `rustc`, and the files it opens for writing are only under `target/platform/`
   and `docs/platform-trial.toml` (`PBT-027`, `PBT-028`).
9. `CONTRIBUTING.md` has the section `## Platform builds` with the content of `document.contributing`
   (`PBT-026`).

## J3 A step fails

Each step runs in a copy of the repository.

1. Add `#[cfg(target_arch = "wasm32")] compile_error!("platform trial probe");` to `src/lib.rs` and run
   `cargo xtask platform --target wasm32-unknown-unknown --features all --features patterns --record`:
   for both cells `check` prints `FAIL`, then a detail line that contains `platform trial probe` and a
   `log` line; `build`, `build-tests` and `headless` are skipped with `after failed check`; both level
   lines say `none`; the exit code is 1 (`PBT-010`, `PBT-012`, `PBT-014`, `PBT-015`).
2. The record of the copy holds both cells with `check = "FAIL"`, the later steps as
   `skip: after-failure`, `level = "none"` and an `error` that contains `platform trial probe` and no
   absolute path (`PBT-020`, `PBT-023`, `PBT-029`).
3. Add a test that panics to `tests/smoke.rs` and run
   `cargo xtask platform --target aarch64-unknown-linux-gnu --features all`: `headless` fails with a
   detail line naming the test, and the level line says `build`, because the step `build` passed
   (`PBT-012`, `PBT-014`).
4. Replace the catalog with an unreadable file: the trial prints `xtask: <reason>` on standard error
   and exits with 1 before any step line (`PBT-015`).

## J4 Update part of the record

Each step starts from the record of J2.

1. `cargo xtask platform --target wasm32-unknown-unknown --features all+webgl --record` replaces only
   the entry of that cell, now with `cold = false` and `graphics = "WebGL2"`; every other entry is
   byte-identical and in the same order (`PBT-019`, `PBT-018`).
2. The same command without `--record`, and with `--plan` instead of `--record`, leaves the record
   unchanged (`PBT-023`).
3. Change `record_version` in the record to 2 and run with `--record`: the trial prints a setup error
   before the first step, exits with 1 and the file is byte-identical (`PBT-022`).
4. Add an entry by hand with the host `aarch64-apple-darwin` and run the command of step 1: that entry
   is kept (`PBT-019`).

## J5 Run on the owner's Mac

Done by the owner on the reference desktop; not run by agents.

1. In the repository folder that the Mac shares with the container, run
   `cargo xtask platform --record --machine "<model of the Mac>"`: both macOS targets reach `headless`,
   `x86_64-pc-windows-msvc` and both Linux targets run `check` only, `wasm32-unknown-unknown` reaches
   `build` (`PBT-006`, `PBT-014`).
2. The build folders are under `target/platform/aarch64-apple-darwin/`, apart from the container's
   (`PBT-005`), and the record holds the new entries with host `aarch64-apple-darwin` next to the
   container's, which are unchanged (`PBT-019`).
