# Move, cut and measure things in a scene and open 3D files

## In short

In a scene with three dimensions users can move an object along one direction, cut the scene open to look inside, and measure between two places. Applications can show models from glTF files, the common exchange format for 3D.

## What changes

| Topic | Before | After |
|---|---|---|
| Moving | Only by the application | Three arrows on the chosen object |
| Looking inside | Not offered | A cut along one direction that can be moved |
| Measuring | Not offered | Two presses, or two objects chosen by keys, give the distance |
| Models from other programs | Not offered | glTF files, as text or in one piece |

## What it looks like

![Bodies with tools](design/solid-light.png)

## What you decide

| Point | What it means |
|---|---|
| The application reads the file | The library opens no files; it gets the bytes. |
| Pictures on bodies, bones and animations are left out | The model says what it left out, so that the application can tell the user. |
| Lengths are numbers | The application writes them with their unit. |

## Status

| Step | State | Deviation |
|---|---|---|
| Code and its tests | done | None |
| Speed of scenes on the Mac and in a browser | done | None; `scene-trial@v1` (2027-01-01) |
| Trial of this part by people | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications | Switch on the tools, answer proposals, and read files with their own means. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Moving is only a proposal. | `SCL-001` |
| A broken or malicious file cannot crash or flood the application. | `SCL-031`, `SCL-032` |
| What is not supported is named. | `SCL-033` |

## The contract in prose

The host switches the tools on. The tool Move shows three arrows on the chosen object if it is movable; dragging one moves along it. Measure takes two places on surfaces and shows line and length; a third press starts again. Section cuts at the middle of the scene and can be moved and turned; what is cut away can neither be seen nor pressed.

A glTF file is read with limits for bytes, nodes and triangles. Buffers may lie in the file or come from the host by name. The result is a list of bodies with name, mesh, place and color.
