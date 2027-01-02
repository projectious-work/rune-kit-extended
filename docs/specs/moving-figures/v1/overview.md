# moving-figures: overview (feature, v1)

Non-normative. Requirements (`MVF-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users see figures that walk, wave and bend, made in any program that writes glTF (F-156).

## Scope and non-goals

The package `rune-kit-extended-scene`: joints, skins with four weights, clips, a player with soft transitions, and the reader `load_model`.

**Non-goals:** shapes that change without joints (morph targets), inverse kinematics, cloth, an editor for motions, decoding of PNG and JPEG.

## Success criteria

- A figure from a file walks in a scene with fewer than 30 lines of a host.
- The figures in the section Quality are met on the reference desktop.

## Assumptions and dependencies

- `scene-tools@v1` and its reader `load` stay as they are.
- Places of a scene tree (F-155) have the form that `posture_at` takes.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| The corners follow their joints on the GPU | moving them on the processor | 200 figures with a million corners stay possible |
| Joints in a texture | a uniform for each figure | equal figures are drawn together |
| The pose belongs to the host | a clock in the view | the same calls give the same picture, also in tests and replays |
| Every node of a file is a joint | separate trees for figures and things | a lamp in the hand of a figure follows without further work |
| The host decodes pictures | a decoder in the package | the package opens nothing and needs no further code |

## Risks

| Risk | Level | Response |
|---|---|---|
| Files with more than four joints at a corner look slightly different | low | `left_out` names it |
| Hostile files | medium | limits count before reading; 5,000 changed files in the tests |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Are the figures of the section Quality met on the reference desktop? | Bernhard, by running `scene-speed` on the Mac | Before the contract is frozen |

## Release and rollback

Additions to a package that is not released yet. They are taken back by a release without them.
