# ribbon: acceptance journeys (feature, v1)

## J1 Use commands

1. Press a command and a switch, press a disabled command, and choose an entry of a menu: three events, one each. The groups have their
   names (`RIB-001`, `RIB-002`).

## J2 Tabs

1. Go to another tab, hide the commands and choose the first tab: the commands are back, and each step was reported once. The *Tab* key
   finds no hidden command. What the host sets is not reported (`RIB-001`, `RIB-003`, `RIB-004`).

## J3 Less and more room

1. Make the ribbon narrower in steps of 10 points: groups get smaller by their rank, and no step makes one larger. Make it wide and narrow
   again: the picture is the same as before. A ribbon that opens at a width looks like one that was made that narrow (`RIB-005`,
   `RIB-007`).

## J4 A group as a button

1. Open the group and choose a command: one event. Open it with *Enter* and close it with *Escape*: the focus is on its button (`RIB-006`,
   `RIB-009`). Make the ribbon wide and narrow while the menu is open: it does not come back (`RIB-007`).

## J5 Another text

1. Make a text longer in the same room: a group gets smaller. Make it short again: everything is as before (`RIB-007`).

## J6 With a finger

1. In 360 points of width with touch sizes, the commands stand in one line and a menu. There and in wide windows every control is large
   enough for a finger (`RIB-008`, `RIB-010`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RIB-001` to `RIB-010` | test | J1 to J6, `rib_j*` in `tests/ribbon.rs` |
| `RIB-005` | test | `rib005_*` beside the code |
| `RIB-006` to `RIB-008` | test | the page `ribbon` in `tests/frame_examples.rs`, with pictures in light, dark and 360 points |
| `RIB-011` | test | `no-literal-size`, `no-literal-color` and `tests/purposeful_motion.rs` |
