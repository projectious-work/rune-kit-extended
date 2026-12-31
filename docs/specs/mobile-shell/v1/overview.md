# mobile-shell: overview (feature, v1)

Non-normative. Requirements (`MOS-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers can build an application with navigation at the bottom that leaves room for the keyboard and the edges of the display (roadmap F-68).

## Scope and non-goals

A frame around the content of the host: a bar with title, way back and actions, the navigation with its badges, a sheet for places
without room, and loading again by pulling. The host owns the current place and the content.

**Non-goals:** a stack of pages with their history; movements between pages; actions behind a row that is pushed aside; choosing dates by
wheels; a drawer at the side. Rune has parts for some of them, which stand beside this frame.

## Success criteria

- One element gives an application for phones, tablets and the desk that keeps clear of notches, bars and the keyboard.

## Assumptions and dependencies

- Rune reports the edges that the system covers (`safe_area`) and the height of the keyboard (`keyboard_inset`).
- The system's way back on Android arrives as Escape; the host answers it, as the frame owns no pages.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| At most five places at the bottom | a bar that scrolls | the guidelines of both systems name five; what scrolls is not found |
| The navigation goes to the side when there is width | always at the bottom | a phone held sideways is low, and tablets have width |
| The navigation leaves while the keyboard is open | it stands above the keyboard | a phone has room for about ten lines then |
| A button beside pulling | pulling alone | no gesture may be the only way (WCAG 2.2, 2.5.1) |

## Risks

| Risk | Level | Response |
|---|---|---|
| Never run on a device | high | `mobile-gallery` is built with it and is tried on devices before it counts as supported (`RKE-046`) |

## Open points

None that block this version.

## Release and rollback

A new module behind the feature `mobile`. The feature is taken back by a release without it.
