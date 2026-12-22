# 0008. Scenes and simulation in packages of their own

- **Status:** Accepted
- **Date:** 2026-12-22
- **Deciders:** owner, on 2026-12-22

## Context

The owner plans a business application that also uses 3D, simulation and games, and wants them on the
roadmap without conflict with grids, charts and planning (2026-12-22). ADR-0002 keeps one crate and says to
revisit that if a model is needed without Rune. A simulation is such a model: it must run on a server and in
tests. Physics, entity and scene-file libraries are large and change on their own schedule.

Rune replaced `wgpu` with its own `rune-gpu`, so an engine built on `wgpu`, such as Bevy, cannot share Rune's
GPU device directly. Rune's public compositor interface lets an application draw with its own shaders.

| Option | Business users pay for 3D | Shared selection and tokens | Cost |
|---|---|---|---|
| Features of the one crate | one mistake in a feature list is enough | yes | lowest |
| **Companion packages in this repository** | no, the compiler prevents it | yes, through public types | two packages to version |
| A separate product | no | only through releases of both | highest; changes across both are slow |
| Embed a complete engine | in every 3D application | second GPU device and event loop | large, and it owns the application |

### Trial of 2026-12-22

Rune `24916ef`, development container without a GPU; Vulkan came from Mesa's software driver.

| Question | Result |
|---|---|
| 3D beside a grid | A Rune Kit table and two lit cubes in one view, with a label above the scene. With depth on, the drawing order changed no pixel; with depth off, 8,208 pixels |
| Without a GPU | The scene area shows a plain colour; table and label stay. Drawing the scene on the CPU is possible, but we would write it |
| Browser | Passes `cargo check` for `wasm32`; never run in a browser |
| Simulation | `bevy_ecs` and `rapier3d` without Rune: two runs of 120 steps were identical in one process. Not compared between machines or with `wasm32` |
| Isolation | A package that only uses a grid has no entity, physics or 3D math library in its dependency tree |

Not tested: a real GPU, speed, picking, several scenes at once, loss of the GPU device.

An application has one compositor. All custom drawing shares it through Rune's `EffectRegistry`, and one
painter without CPU support turns CPU drawing off for the others. `RKA-089` and `RKA-090` cover this.

## Decision

Keep ADR-0002 for the seven business areas. Put scenes and simulation into two companion packages in this
repository: `rune-kit-extended-sim`, which does not use Rune, and `rune-kit-extended-scene`, which draws
through Rune's compositor. The crate never depends on them. Physics and entity libraries are options that are
off by default. We build no engine and no editor.

## Consequences

- A business application without 3D downloads and compiles nothing of it.
- A scene shares selection, tokens and proposals with grids and charts only through public types, which tests
  those types against a second consumer.
- Scene drawing depends on Rune's compositor interface, which can change with every Rune revision.
- Shaders are our own work; there is no ready material system.
- The scene package is specified only after a trial on the reference desktop.
- Revisit this record if a scene needs an engine's features, or if the companions need private parts of the
  crate.

## Governance

Fitness function `one-rune-revision` for every package; `RKA-086` to `RKA-091`; a dependency check of the
crate that finds no companion package.
