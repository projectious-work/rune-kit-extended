# playing-together: acceptance journeys (feature, v1)

## J1 Play over a bad line

1. Three players act while messages are late, lost and repeated; in the end all have the same state (`PLT-001`).
2. An own action shows at once and is not taken back without need (`PLT-002`); the lead follows the line (`PLT-003`).
3. One comes later, one goes (`PLT-004`), also into a running game of physics (`PLT-007`).

## J2 Things go wrong

1. The line is gone for a long time (`PLT-005`); a copy goes astray (`PLT-006`).
2. Forged and broken messages arrive at both ends (`PLT-010`, `PLT-011`), and one player says nothing while the others do a lot (`PLT-012`).

## J3 A large world

1. A player walks, hears only of what is near and only of changes (`PLT-020`, `PLT-021`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `PLT-001` to `PLT-007`, `PLT-010` to `PLT-012`, `PLT-020`, `PLT-021` | test | `crates/sim/tests/together.rs` |
| `PLT-030` | test | `crates/sim/tests/same_everywhere.rs`, run on Linux (x86-64) and in WebAssembly |
| `PLT-030` on Apple Silicon | measurement | measurement on the Mac, outstanding |
| `PLT-040` | test | `crates/scene/tests/gallery.rs` |
