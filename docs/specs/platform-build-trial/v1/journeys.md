# platform-build-trial: acceptance journeys (feature, v1)

Each journey is observable; the cited requirements make it testable. J1 and J2 run in the development
container (host `aarch64-unknown-linux-gnu`) with the standard libraries of all six targets installed.
J1 step 4 and J2 step 3 start the built program directly (`target/debug/xtask platform`), because
`cargo xtask` replaces `CARGO` and changes `PATH`.

## J1 Run the trial in the container

1. `cargo xtask platform` prints 18 result lines: the six targets in the order of the catalog, each with
   `check`, `build` and `headless` (`PBT-001`, `PBT-011`).
2. When every step passes, the results are (`PBT-006`):

   | Target | check | build | headless |
   |---|---|---|---|
   | `x86_64-unknown-linux-gnu` | ok | ok | skip: this host cannot run it |
   | `aarch64-unknown-linux-gnu` | ok | ok | ok |
   | both macOS targets, `x86_64-pc-windows-msvc` | ok | skip: this host cannot link it | skip: this host cannot run it |
   | `wasm32-unknown-unknown` | ok | ok | skip: no web test runner |

   The last line is `platform: 10 passed, 0 failed, 8 skipped`, and the exit code is 0 (`PBT-011`,
   `PBT-015`).
3. Standard output holds only these 19 lines; Cargo's output is on standard error (`PBT-011`).
4. With `CARGO` set to a wrapper that records its arguments and environment and then starts Cargo, each
   run step used the arguments of the catalog, including `--all-features` and `--locked`, and the trial's
   environment (`PBT-005`).
5. With `CARGO_TARGET_DIR=target/mac`, the build output is below `target/mac/` (`PBT-005`).
6. Traced with `strace -f -e trace=execve,openat`, the `xtask` process itself starts only `cargo` and
   `rustc` and opens no file for writing (`PBT-027`).
7. `cargo xtask check` prints no line that begins with `platform:` (`PBT-024`).

## J2 Failures and skips

Each step runs in a copy of the repository.

1. Add `#[cfg(target_arch = "wasm32")] compile_error!("probe");` to `src/lib.rs`: `check` of
   `wasm32-unknown-unknown` is `FAIL`, its `build` and `headless` are skipped with `after failed check`,
   all other targets run, and the exit code is 1 (`PBT-010`, `PBT-015`).
2. Add a failing test to `tests/smoke.rs`: `headless` of `aarch64-unknown-linux-gnu` is `FAIL`, and the
   exit code is 1 (`PBT-011`, `PBT-015`).
3. Put a `rustc` first on the `PATH` that answers `--print target-libdir` for `x86_64-pc-windows-msvc`
   with an empty folder and otherwise calls the real one: all three steps of that target are skipped with
   `no standard library for x86_64-pc-windows-msvc`, and the exit code is 0 (`PBT-006`, `PBT-015`).
4. Remove one target from the catalog of the copy: the trial prints no line for it, without a change to
   `xtask` (`PBT-001`).
5. `cargo xtask platform --plan` runs no step and exits with 2; with an unreadable catalog, the trial
   runs no step and exits with 1 (`PBT-015`).

## J3 Read and write the results

1. The development note holds the table with the header of the catalog and six rows for the container, with
   the level each target reached: `headless` for `aarch64-unknown-linux-gnu`, `build` for the others when
   their steps passed (`PBT-025`).
2. `CONTRIBUTING.md` has the section `## Platform builds` with the content of the catalog (`PBT-026`).

## J4 Run on the owner's Mac

Done by the owner; agents do not run it.

1. In the repository root, run `CARGO_TARGET_DIR=target/mac cargo xtask platform`: both macOS targets
   run all three steps, `wasm32-unknown-unknown` runs `check` and `build`, and the Linux and Windows
   targets run `check`, or are skipped when their standard library is not installed (`PBT-006`).
2. The result lines are copied into the table as rows of host `aarch64-apple-darwin` (`PBT-025`).
