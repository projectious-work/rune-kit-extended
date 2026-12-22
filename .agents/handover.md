# Handover: phase E0 until stop 1

Paused on 2026-12-22 because the owner reboots the computer.

## 1. Goal and scope

Finish phase E0 (`roadmap.yaml`: F-01, F-02, F-03, F-43, F-44, F-46) and bring it to stop 1: the owner opens
the gallery in a browser and on a Mac, runs the speed measurement, and decides about merging E0 into `main`.
Specifications: `upstream-inventory@v1`, `workspace-and-checks@v2`, `rendering-trial@v2`,
`platform-build-trial@v1`, `gallery-application@v1`, all frozen. The record of the phase is
`docs/dev-notes/E0-discovery.md`.

## 2. Branches, all pushed with this handover

| Branch | Last commit | State |
|---|---|---|
| `feat/e0` (phase) | this commit, on top of `0a35a28` | both tracks up to review round 2 |
| `feat/e0-impl-gallery` | `0d9ea9d` | finished, **not merged** into `feat/e0-impl` and `feat/e0` |
| `feat/e0-impl-trial` | `80b2e94` | **unfinished**, see 4 |
| `feat/e0-impl` | `26b3548` | all other packages merged |
| `feat/e0-tests` | `19203bb` | acceptance tests, merged |

`main` is at `55575b0`: standards v4.1.0 (#19) and `rendering-trial@v2` (#18). `feat/e0` does not have #19 yet.

## 3. Done

- `cargo xtask check` on `0a35a28`: 5 passed, 0 failed, 2 skipped (F-36, F-04), exit 0. It includes all acceptance
  tests.
- Two independent reviews, round 2 (the last one) on `0a35a28`: both approve. Their small findings are
  corrected on `feat/e0-impl-gallery` and partly on `feat/e0-impl-trial`.
- An earlier browser build was tried in Chromium with drawing on the processor; its faults are corrected, but the
  corrections were not yet seen in a browser.
- The owner's Mac has every prerequisite (Mac14,15, macOS 27.3, Rust 1.99.1).

## 4. In progress

- `feat/e0-impl-trial`, the commit `chore: pause`: keep the display awake during `measure` with
  `rune::KeepAwakeGuard::display`; README sentences about power adapter, uncovered window, heat; doc comment that
  `tick_format` returns one line. Not compiled or tested in this state. Open question: does the guard need an
  event loop on macOS?
- The browser build of `0a35a28` and the slow tests were stopped; they have no result.

## 5. Decisions

- Owner, 2026-12-22: approved the E0 plan and work without questions until stop 1; froze the specifications
  above; accepted ADR-0008; merged #18 and #19.
- Open for the owner, at stop 1 only: merge the E0 phase branch into `main`; freeze the E1 specifications.

## 6. Next actions

1. Run `git log --oneline -3 feat/e0-impl-trial` and read the diff of its last commit.
2. Finish and verify the trial corrections (fmt, clippy, tests, `cargo build --release --locked` in `trial/`).
3. Merge `feat/e0-impl-gallery`, `feat/e0-impl-trial` and `origin/main` into `feat/e0-impl`, then that into
   `feat/e0` (plain merges).
4. Correct documents: `CONTRIBUTING.md`, Upgrade Rune, step 2 also names `RUNE_REV` in `trial/src/results.rs` and
   the row in `trial/src/tests/results.rs`; in `docs/dev-notes/E0-discovery.md` the baseline sentence
   (`rendering-trial@v2` came after `2a544d0`), the two proposals about ticks become one, the proposal on source
   checks also names `<rune::Color>::hex(...)`, and a section for review round 2 is added.
5. Run in parallel, with 3 build jobs each: `cargo xtask check`; `scripts/build-web.sh` (needs `wasm-bindgen`
   0.2.130). Then `cargo test -p xtask -- --ignored`, and the tests of `trial/` and `upstream/`.
6. Try the browser build again: Enter on buttons, colors of the clip, recording, standard test, dashed lines far
   zoomed in.
7. Remove this file, push, and open the pull request for E0 with a `Spec:` line for each specification.
8. Give the owner the steps of stop 1: `scripts/build-macos.sh web`, `gallery`, `record`, `trial`.

## 7. Risks and unverified claims

- Nothing has run on a Mac except the prerequisite check: not the window, WebGPU or Metal drawing, the video, the
  script under bash 3.2, or the measurement.
- WebGPU drawing in a browser is untested; the container has no usable graphics chip.
- The first Mac session should show about 600 counted frames per run, and `wake` close to the `total` of the line
  before; that confirms the reason for `rendering-trial@v2`.
- The work folders were in a temporary directory that a reboot can clear. Helper files are in `tmp/e0-pause/` of
  the main checkout (git-ignored). There, `docs/site-from-frozen-specs` is checked out with 16 changed aibox files
  of the owner: leave them alone.
