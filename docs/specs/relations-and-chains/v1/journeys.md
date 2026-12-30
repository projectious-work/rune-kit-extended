# relations-and-chains: acceptance journeys (feature, v1)

## RJ1 Understand a database

1. The user opens the tables of a shop and reads at the ends of a line that an order has exactly one customer
   (`RCH-031`).
2. The user selects the line and hears both ends in words (`RCH-040`).
3. The user switches to the notation of Chen and finds the same entities (`RCH-020`, `RCH-022`).

## RJ2 Follow a process

1. The user follows the arrows, sees the step in work and what happens if something is not in stock (`RCH-053`,
   `RCH-058`).
2. The user walks through the steps with the keyboard and hears what comes next (`RCH-056`).

## RJ3 Large and bad data

1. A diagram at the limits is drawn; a relation to an unknown entity is refused (`RCH-041`, `RCH-010`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RCH-010`, `RCH-011`, `RCH-020` to `RCH-022`, `RCH-030` to `RCH-033`, `RCH-040`, `RCH-041` | test | `src/model/drawing/relations/tests.rs`, tests with the same numbers |
| `RCH-050` to `RCH-057` | test | `src/model/drawing/chain/tests.rs`, tests with the same numbers |
| `RCH-023`, `RCH-058` | test | `rch_023_special_things_have_an_outline_of_their_own`, `rch_058_every_state_has_a_sign` in the same files |
