# E0 Discovery: cycle record

Record of the phase as `SDD-032` and `SDD-037` ask for it. Baseline: commit `2a544d0`, which carries the tags of
all frozen versions, approved by the owner on 2026-12-22.

| Item | Specification |
|---|---|
| F-01 | `upstream-inventory@v1` |
| F-02 | `workspace-and-checks@v2` |
| F-03 | `rendering-trial@v1` |
| F-43 | `platform-build-trial@v1` |
| F-44 | `gallery-application@v1` |
| F-46 | no specification; `WSC-027` covers the revision |

Tracks: `feat/e0-impl` and its work branches, and `feat/e0-tests`. The acceptance tests were written from the
specifications alone.

## Integration loop

| Finding | Classification | Decision |
|---|---|---|
| The link tests of `WSC-023` expected `no-unsafe` to scan all sources | test defect | It reads only `src/lib.rs`; removed from the list |
| `RTR-026`: a candle outside the window was drawn | test defect | Two candles 29 ms apart have bodies 20 ms wide, which reach the window |
| `RTR-045`: a hover came just before the release | test defect | The button is already up at that point, and the hover has the same position |
| `WSC-026`: the help text names no further command | expected | Passes since `cargo xtask platform` exists |
| `trial.dependencies` lacks Rune's `uber-shaders`; a real window then draws no line, grid or axis, and headless tests do not show it | specification defect | `trial/Cargo.toml` enables it; the correction needs `rendering-trial@v2` and the owner's approval |

## Proposals for later specification versions

- `workspace-and-checks`: `one-rune-revision` should also check the nested workspaces that `WSC-027` names, and
  `output.help` should say when the placeholder for extension commands is left out.
- `rendering-trial`: say that a wheel event's pan uses the width after its zoom; find the hovered item again
  after the viewport or the data changed; state a cap for ticks (the code uses 100,000).
- `rendering-trial`: add `uber-shaders` to the Rune features of `trial.dependencies`.
- `rune-kit-extended-architecture`: add `uber-shaders` to `build.rune_features`, or say that a host must enable it.
  The gallery has it through `headless` and `web-browser`; a host without Rune's default features does not.
- `platform-build-trial`: `cargo xtask platform --help` prints the help (`WSC-026`) and is no usage error.
