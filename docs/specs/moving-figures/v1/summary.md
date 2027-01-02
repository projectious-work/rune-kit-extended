# Figures that move

## In short

Bodies can have joints like a skeleton. Motions from a file or from the application bend them: figures walk, wave and turn softly from one motion into the next. The reader for glTF files now brings pictures, joints and motions along.

## What changes

| Topic | Before | After |
|---|---|---|
| Moving bodies | Only as a whole | Also bent by joints |
| Motions | Computed by the application | Clips with keys, and a player with soft transitions |
| Files in glTF | Bodies in plain colors | Also pictures, surfaces, joints and motions |

## What it looks like

![Figures that walk](design/courtyard-follow.png)

## What you decide

| Point | What it means |
|---|---|
| The application decodes PNG and JPEG | The package stays small and opens no files. Rune has a decoder that applications can use. |
| Four joints for each corner | Files with more lose the smallest influences; the result names it. |
| Faces that change without joints are left out | The result names them. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Speed on the Mac | not started | The figures are goals until it is measured with `scene-speed` |
| Trial of this part by people | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications with figures | Read a file with `load_model`, or build a `Rig` and a `Skin`; give objects a new posture when they move. |
| Applications that use `load` | Nothing. It works as before. |

## Promises

| Promise | Kept by |
|---|---|
| A figure is chosen where it shows. | `MVF-020` |
| The same time gives the same pose. | `MVF-012` |
| A broken file ends with a message, not with a crash. | `MVF-033` |

## The contract in prose

A rig is a list of joints, each below another one. A skin says which joints a mesh follows. A pose gives the place of every joint; from rig, skin and pose comes the posture of one object. Many objects can share a mesh and have different postures.

A clip gives the pose for a time. A player keeps the time, repeats clips and goes over from one to the next. The application says how much time passed.

The reader takes the bytes of a file and two functions of the application: one that gives further files, one that decodes pictures. It names what it left out.
