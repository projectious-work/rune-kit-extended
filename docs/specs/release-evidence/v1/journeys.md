# release-evidence: acceptance journeys (feature, v1)

## J1 Prepare a release

1. A maintainer runs `trace`; every contract of the roadmap has its proofs (`RLE-001`).
2. A contract gets a requirement that nobody tests: `trace` names it and fails (`RLE-002`).

## J2 Make the files

1. Before the release the maintainer runs `bundle` with `--trial` and sees what is missing (`RLE-013`).
2. On the commit of the tag they run it without; it writes the bills, `release.json` and the sums (`RLE-010` to `RLE-012`, `RLE-015`).
3. A platform result is still of the version before, or main has moved on since the tag: it refuses and says so (`RLE-013`).

## J3 Check a release

1. A user downloads the files and compares the sums (`RLE-020`).
2. They make the files again from the tag and get the same (`RLE-014`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RLE-001`, `RLE-002`, `RLE-013` | test | `xtask/tests/release_evidence.rs` |
| `RLE-010` to `RLE-012`, `RLE-014`, `RLE-015` | test | `xtask/tests/release_evidence.rs`, run with `--ignored`, because it needs cargo-cyclonedx |
| `RLE-020` | inspection | The page on the documentation site |
| `RLE-021` | inspection | The files of each GitHub release |
| `RLE-022` | inspection | The development note of the release; `tests/projectious_theme.rs` |
