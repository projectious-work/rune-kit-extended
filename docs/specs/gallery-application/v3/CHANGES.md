# gallery-application: changes from v2 to v3

**Rationale:** the owner tried the gallery on 2026-12-25 and found its distances, small text and lines ugly.

1. The pages take their distances from the design layer, not from a list of their own.
2. The density is `Regular`, not `Compact`. A `Kit` of a host keeps its own.
3. Only the edges of controls and quiet text get more contrast; lines that separate stay as Rune draws them.
4. Separate controls keep a least distance on every page, and none is cut off at the usual window size.

**Added requirements:** `GAL-063`, `GAL-064`, `GAL-065`. `GAL-061` and `GAL-062` are left to the open draft of the pages for
the board and the network.

**Changed requirements:** `GAL-010`, `GAL-042`.

**Changed through `interfaces.toml` only:** none.

**Retired requirements:** none.

**Files that differ from v2:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml` (its version line), `journeys.md`, `overview.md`,
`requirements.md`. `FREEZE.sha256` of v2 is not copied.
