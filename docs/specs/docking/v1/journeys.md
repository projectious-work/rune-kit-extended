# docking: acceptance journeys (feature, v1)

## J1 Read two panels in one place

1. Choose the other tab of a group: its panel shows, one event. Go back: the first one stands where it was scrolled to (`DKG-011`).

## J2 Arrange by pointer

1. Drag a tab onto other tabs: a gap shows where it goes, and it joins them there. Drag it to the side of a group: it stands beside
   it (`DKG-003`, `DKG-012`, `DKG-018`).
2. Release it where it is, or press *Escape* while dragging: nothing changes, no event (`DKG-012`).

## J3 Arrange with the menu

1. Open the menu of a group by keyboard and choose each entry in turn: the panel goes there, with one event; the focus is on the menu button of
   its group (`DKG-013`, `DKG-020`).

## J4 A floating group

1. Move and resize it by pointer and with the arrow keys. It stays inside the area; *Escape* during a drag puts it back
   (`DKG-007`, `DKG-014`).

## J5 One group fills the area

1. *Alt+Enter* in a panel: its group fills the area. *Escape*: all groups show, the layout is as before (`DKG-015`).

## J6 Close and bring back

1. Close a panel: it is offered above the groups. Open it: it is back in its place (`DKG-005`, `DKG-019`).

## J7 A window of its own

1. Move a panel into a window: the host hears which one to open and draws the group in it. Close the window: the panel is docked again
   (`DKG-016`, `DKG-018`).

## J8 On a phone

1. In 360 points of width all panels are in one row of tabs, and every control is large enough for a finger. In a wide window the
   arrangement is as before (`DKG-010`, `DKG-017`).

## J9 Keep an arrangement

1. Store the layout, change it, apply the stored one: as before (`DKG-001`, `DKG-009`).
2. Apply one with an unknown panel, a panel twice, a share of 2, a place without a number or another version: the error of `errors`, and nothing
   changes (`DKG-002`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `DKG-001` to `DKG-007`, `DKG-009` | test | J2, J3, J6 and J9; `dkg*` in `src/view/workbench/docking/tests.rs` |
| `DKG-008`, `DKG-010` | test | `dkg008_*`, `dkg010_*` in `tests/docking.rs` |
| `DKG-011` to `DKG-015`, `DKG-017` to `DKG-019` | test | J1 to J6 and J8, `j*` in `tests/docking.rs` |
| `DKG-016` | test | J7 in `tests/docking.rs`; with real shared windows in `tests/frame_examples.rs` |
| `DKG-016` | demonstration | a tab released outside the window, on the page `docking` of the gallery |
| `DKG-020` | test | J3 by role and name in `tests/docking.rs`; `no-literal-size` and `no-literal-color` |
