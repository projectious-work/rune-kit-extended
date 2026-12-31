# upstream-inventory: acceptance journeys (feature, v2)

Each journey is observable; the cited requirements make it testable.

## J1 Look up what Rune provides

1. The inventory names the full pinned revision and a review date (`UPI-001`).
2. Its table has the header of the catalog and contains every required entry with its items and features;
   identities are unique and classes known (`UPI-002`, `UPI-006`).
3. For every listed item, neither its definition, its `impl` block nor its public path carries
   `#[doc(hidden)]` in Rune's sources at the pinned revision (`UPI-005`).
4. The module `upstream/src/kit_table.rs` uses `Table`, `TableColumn` and `TableState` and has a test
   with an assertion (`UPI-013`).

## J2 Run the evidence

1. In the development container, without a display or a GPU, run the evidence command: it passes, no test
   is ignored, and `upstream/Cargo.lock` is unchanged (`UPI-041`, `UPI-011`, `UPI-017`).
2. The manifest matches the catalog: own workspace, not published, two dependencies at the pinned
   revision, only the listed features (`UPI-010`, `UPI-011`).
3. `cargo metadata` of the root workspace does not name `upstream-evidence`, and `cargo xtask check` does
   not create or change `target/upstream` (`UPI-010`, `UPI-041`).
4. The evidence sources contain no call that connects, starts a process or writes a file (`UPI-017`).

## J3 Follow a gap

1. An entry with a gap names a roadmap item that exists in `roadmap.yaml` (`UPI-008`).
2. Its module reproduces the gap with a `compile_fail` doc test or a `gap_` test, which passes
   (`UPI-018`).
3. `## Issue drafts` holds a text for it with reproducer, expected and actual behaviour, and `Filed: no`
   until the owner files it (`UPI-008`).

## J4 Upgrade Rune

1. Change the pinned revision in the root and evidence manifests and update the lock file, then run the
   evidence command. An item that Rune removed or renamed fails to compile in its entry's module; a gap
   that Rune closed fails its reproduction (`UPI-013`, `UPI-018`, `UPI-041`).
2. After the repairs, the inventory names the new revision and date (`UPI-001`).

## J5 Read and break the matrix

1. For every area of the concept catalog, each of its requirements has one row; before the first
   component exists, each status is planned or unsupported (`UPI-020`, `UPI-022`, `UPI-027`).
2. `cargo xtask fitness capability-matrix-paths` prints `ok capability-matrix-paths` and exits with 0;
   `cargo xtask check` prints the same line and no `skip` line for it (`UPI-035`).
3. Each of these changes, made alone in a copy of the repository, prints `FAIL` and a violation, and exits
   with 1 (`UPI-035`):
   - delete the document, change its header, or remove a cell from a row (`UPI-020`);
   - set a status to `done` or a classification to `reused` (`UPI-020`);
   - remove the row of `RKE-032`, repeat it, or move it to the area `charts` (`UPI-022`);
   - name a path that does not exist, or `src/view/../lib.rs`, or an example under `src/` (`UPI-026`);
   - set a planned row without an example to available (`UPI-027`).
4. Add a requirement to an area in the concept catalog of the copy: the function reports the missing row
   without a change to `xtask` (`UPI-035`).
5. Traced with `strace -f`, the function starts no process, opens no file for writing and no connection
   (`UPI-039`).

## J6 Plan from the findings

1. The development note answers each question of the catalog; the first answer covers each of `RKE-026`,
   `RKE-027` and `RKE-059` with met, partly met or not met and a reason (`UPI-042`).

## Verification

A requirement stands at the first journey that shows it.

| Requirements | Method | Proof |
|---|---|---|
| `UPI-001`, `UPI-002`, `UPI-005`, `UPI-006`, `UPI-013` | test | journey J1 |
| `UPI-010`, `UPI-011`, `UPI-017`, `UPI-041` | test | journey J2 |
| `UPI-008`, `UPI-018` | test | journey J3 |
| `UPI-020`, `UPI-022`, `UPI-026`, `UPI-027`, `UPI-035`, `UPI-039` | test | journey J5 |
| `UPI-042` | inspection | journey J6 |
