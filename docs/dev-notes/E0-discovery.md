# E0 Discovery: cycle record

Record of the phase as `SDD-032` and `SDD-037` ask for it. Baseline: commit `2a544d0`, which carries the tags of
all versions frozen before the work began, approved by the owner on 2026-12-22. `rendering-trial@v2` was frozen
later the same day, during the phase.

| Item | Specification |
|---|---|
| F-01 | `upstream-inventory@v1` |
| F-02 | `workspace-and-checks@v2` |
| F-03 | `rendering-trial@v2`; v1 until the owner approved v2 on 2026-12-22 |
| F-43 | `platform-build-trial@v1` |
| F-44 | `gallery-application@v1` |
| F-46 | no specification; `WSC-027` covers the revision |

Tracks: `feat/e0-impl` and its work branches, and `feat/e0-tests`. The acceptance tests were written from the
specifications alone.

## 2026-12-22 Integration loop

| Finding | Classification | Decision |
|---|---|---|
| The link tests of `WSC-023` expected `no-unsafe` to scan all sources | test defect | It reads only `src/lib.rs`; removed from the list |
| `RTR-026`: a candle outside the window was drawn | test defect | Two candles 29 ms apart have bodies 20 ms wide, which reach the window |
| `RTR-045`: a hover came just before the release | test defect | The button is already up at that point, and the hover has the same position |
| `WSC-026`: the help text names no further command | expected | Passes since `cargo xtask platform` exists |
| `trial.dependencies` lacks Rune's `uber-shaders`; a real window then draws no line, grid or axis, and headless tests do not show it | specification defect | `trial/Cargo.toml` enables it; corrected in `rendering-trial@v2` |
| `GAL-009`: a plot button was pressed with Return | test defect | On desktops Rune presses buttons with Space; the browser build now takes both |
| `GAL-009`: no element with the role `radio` was found | test defect | Rune's accessibility output calls it `radio-button` |
| `GAL-008`: axis labels appeared twice after a zoom | test defect | The test counted labels that were fading out |

## 2026-12-22 Review, round 1

Two independent reviewers read commit `1f5cb96`, and the browser build was tried in Chromium with drawing on
the processor.

| Finding | Severity | Result |
|---|---|---|
| On macOS, Rune's log field `wake` holds the whole frame before, so times would be about doubled | blocking | `rendering-trial@v2` leaves it out |
| The command that `scripts/build-macos.sh trial` prints did not measure | blocking | corrected |
| A workload that drops frames could be within target | minor | v2 asks for 57 frames per second |
| Lines and dashes wrong or missing when zoomed far into sparse data; slow hover over long gaps; too much label work; the overlay step ran twice | minor | corrected; one limit left, see the proposals |
| Recordings: missing description after a slow start, needless view builds, file written under a lock, limits, order of lines | minor | corrected |
| Mac script: spaces in paths, page opened before the server was ready | minor | corrected |
| `cargo xtask` could repair a stale `Cargo.lock` before the checks read it | minor | corrected |
| Source checks miss some imports; `[patch]` is not reported; further public modules are not noticed | minor | proposals below; no use found in `src/` |
| Browser: swapped colors in the clip and the test pictures, Enter on buttons, a switch hardly visible when off, zoom without limit, cut labels | minor | corrected |

No security finding blocked the merge.

## 2026-12-23 Review, round 2

Two independent reviewers read commit `0a35a28`. Both approved it; this was the last round. Their small findings:

| Finding | Severity | Result |
|---|---|---|
| Zooming out past the limit pushed the data away from the pointer | minor | corrected |
| A crash before the first frame left a recording without its start line; the size estimate of held lines was not reduced | minor | corrected |
| The Mac script asked its own server through a configured proxy | minor | corrected |
| `docs/gallery.md` did not say how late frames and the first frame of a step count | minor | corrected |
| The display could go to sleep during `measure`; the trial's README did not name power adapter, uncovered window and heat | minor | corrected |
| The upgrade steps did not name `RUNE_REV` | minor | corrected |
| A color written as `<rune::Color>::hex(...)` passes the source checks | minor | proposal below |

## 2026-12-22 Proposals for later specification versions

- `workspace-and-checks`: `one-rune-revision` should also check the nested workspaces that `WSC-027` names, and
  `output.help` should say when the placeholder for extension commands is left out.
- `rendering-trial`: find the hovered item again after the viewport or the data changed.
- `rendering-trial`: a plot has at most one tick per point of its axis, also on a band axis. Today the code
  stops at 100,000.
- `rendering-trial`: say what happens to a tick label that reaches over the edge of the plot. `tick_label.place` wants
  it inside the plot, but `tick_label.overlap` names no such reason to leave it out, so today it is cut off.
- `rune-kit-extended-architecture`: add `uber-shaders` to `build.rune_features`, or say that a host must enable it.
  The gallery has it through `headless` and `web-browser`; a host without Rune's default features does not.
- `platform-build-trial`: `cargo xtask platform --help` prints the help (`WSC-026`) and is no usage error.
- `workspace-and-checks`: the source checks should also catch imports that hide their target: `crate::rune` and
  `crate::rune_kit` in the model layer, an import or a glob of a bare layer, and an alias of `std` or `Color`; and a
  color written as `<rune::Color>::hex(...)`.
- `workspace-and-checks`: `one-rune-revision` should reject `[patch]` and `[replace]` sections, in `Cargo.toml`
  and `.cargo/config.toml`, because they can replace a Rune crate unnoticed.
- `workspace-and-checks`: `module-layout` should check the public items of `src/lib.rs` (`WSC-007`).
