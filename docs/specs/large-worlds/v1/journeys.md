# large-worlds: acceptance journeys (feature, v1)

## J1 Walk through a large world

1. A person starts; the nearest parts come first, near ones in full detail (`LWD-001`, `LWD-002`).
2. They walk to and fro at a border (`LWD-003`) and then on; coarse parts become fine without a gap (`LWD-004`).
3. A second person joins (`LWD-006`).

## J2 Things go wrong

1. A part cannot be loaded (`LWD-005`); plans and places are impossible (`LWD-010`).

## J3 Far away

1. The person is 12,000 km from the middle; near places stay exact (`LWD-020`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `LWD-001` to `LWD-006`, `LWD-010`, `LWD-020` | test | `crates/sim/tests/regions.rs` |
| `LWD-030` | test | `crates/scene/tests/gallery.rs` |
