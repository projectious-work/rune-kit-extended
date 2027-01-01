# free-cameras: overview (feature, v1)

Non-normative. Requirements (`FCM-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users walk and fly through a scene, and applications guide the camera, for example behind a figure (F-156).

## Scope and non-goals

The package `rune-kit-extended-scene`: a camera at any place with a lean, the tool Fly of `SceneView3`, a view whose camera only the host moves, and the helpers `Flight` and `Chase`.

**Non-goals:** a camera that bumps into walls, gamepads (F-157), recorded flights.

## Success criteria

- Every way of flying works with the keyboard alone.
- A camera that follows a figure does not jerk at any number of frames.

## Assumptions and dependencies

- `scene-views@v1` with its turning camera stays as it is.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| The camera keeps its target and distance | a second kind of camera | turning, zooming and flying can follow each other without a jump |
| The step depends on the distance | a fixed step | it fits to a screw and to a town |
| Fly is opt-in | a tool for everyone | most scenes are looked at from outside |

## Risks

| Risk | Level | Response |
|---|---|---|
| The letters W, A, S and D stand elsewhere on other keyboards | low | the arrow keys do the same |

## Open points

None.

## Release and rollback

Additions to a package that is not released yet. They are taken back by a release without them.
