# game-devices: overview (feature, v1)

Non-normative. Requirements (`GDV-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers play sounds that come from their place and read gamepads (roadmap F-157).

## Scope and non-goals

The package `rune-kit-extended-devices` with the features `sound` and `gamepad`; gamepad events, dead zones and hearing as plain data in `rune-kit-extended-sim`.

**Non-goals:** compressed sound files, recording, echo of rooms, rumble, and steering wheels.

## Success criteria

- A game with sound and gamepad still runs without both, and its tests need no device.
- The same code runs on macOS, Linux, Windows and in a browser.

## Assumptions and dependencies

- Sounds are played by Kira (MIT or Apache-2.0) through cpal (Apache-2.0), gamepads are read by gilrs (MIT or Apache-2.0). On Linux, building needs the packages `libasound2-dev` and `libudev-dev`.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| A package of its own | a feature of the simulation | the simulation stays without devices and threads |
| Only WAV and samples | Kira's decoders | they bring Symphonia, whose license (MPL-2.0) this project does not take; hosts can decode themselves |
| Hearing as plain numbers | Kira's own space | it can be tested, is repeatable and fits every sound library |
| Buttons by their place | buttons by their label | A is below on one gamepad and on the right on another |

## Risks

| Risk | Level | Response |
|---|---|---|
| Browsers allow sound only after a click | high | The documentation and the example open the speakers within a click |
| A device is gone while it is used | medium | Silence and the event `Gone`, no error |

## Open points

None.

## Release and rollback

A new option that is off by default. It is taken back by a release without it.
