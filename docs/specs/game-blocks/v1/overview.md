# game-blocks: overview (feature, v1)

Non-normative. Requirements (`GBL-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers use input mapping, sprites and animation, sound triggers, a heads-up display and saved games (roadmap F-53).

## Scope and non-goals

The module `game` with the feature `game`; `Figure::Sprite` and `hud` of `rune-kit-extended-scene`; a playable example.

**Non-goals:** playing sound, reading gamepads, networks, an entity library, an editor.

## Success criteria

- The example can be played with keys, with the pointer and by touch, at a width of 390 points too.
- A played round repeats from its recording.

## Assumptions and dependencies

- Steps and recordings come from `headless-simulation`, bodies from `physics`, drawing from `scene-views`.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Actions as types of the host | names as text | the compiler finds a missing action |
| Sounds as data | a sound library | a simulation stays without devices and can be tested; license and size stay with the host |
| Pictures by time | a counter for each frame | a slow window shows the right picture |

## Risks

| Risk | Level | Response |
|---|---|---|
| Hosts forget to release keys when the focus is lost | medium | `release_all`; the example shows it |

## Open points

None.

## Release and rollback

A new option that is off by default. It is taken back by a release without it.
