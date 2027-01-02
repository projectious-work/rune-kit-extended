# 0010. An engine core without an editor, drawn by a renderer of our own

- **Status:** Accepted
- **Date:** 2027-01-01
- **Deciders:** owner, on 2027-01-01

Supersedes one sentence of ADR-0008: "We build no engine and no editor." Everything else in ADR-0008 stays.

## Context

The owner wants the packages `rune-kit-extended-sim` and `rune-kit-extended-scene` to grow into a fast engine for 2D and 3D games and
simulations, with the abilities of Godot but without its front ends (2027-01-01). ADR-0008 names this case as a reason to decide again.

What exists: a clock in fixed steps, replay, simple rigid bodies on Rapier, and 2D and 3D scenes drawn by our own shaders in Rune's frame.
What is missing most: a scene tree, joints, characters, textures, shadows, skeletal animation, path finding and sound.

| Option | One frame with grids and charts | Cost |
|---|---|---|
| Stay with simple scenes | yes | none, but the wish is not met |
| **A renderer of our own on Rune** | yes | materials, light and animation are our work |
| Bevy as renderer | only through a bridge between two GPU devices, never tried | lowest for looks; its interface changes with each version |
| Godot as embedded library | no, it brings a loop and renderer of its own | large, and in C++ |

The trial of scene drawing passed on the reference desktop (Apple M2, 2027-01-01), natively and in a browser: all eight scenes ran at about
60 frames per second, the largest with 10,000 objects. These scenes have no textures and no shadows.

## Decision

We build an engine core without an editor. It draws with a renderer of our own on Rune's GPU layer. Physics stays with Rapier behind our own
types. Bevy does not become the renderer; its entity library may become an option if a simulation needs it.

Left out: an editor, a scripting language, visual programming, virtual reality and costly global illumination.

## Consequences

- The work does not delay v1.0.0: it may start before, and is merged after that release. Both packages keep version numbers of their own.
- The simulation package stays free of Rune, and every addition is an option that is off by default.
- Shaders, materials and levels of detail are ours to write and to maintain.
- Rune changes quickly. The renderer touches it in one narrow place, so that a new revision stays cheap.
- Revisit this record if scenes stay too slow after hidden objects are left out, or if Rune stops giving access to its GPU device.

## Governance

`RKA-086` to `RKA-091` and the fitness function `one-rune-revision`, as in ADR-0008.
