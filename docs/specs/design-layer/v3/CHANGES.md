# design-layer: changes from v2 to v3

**Rationale:** the owner tried the gallery on 2026-12-25 and found distances and small text too tight.

1. The default density is `Regular`, not `Compact`.
2. `space_use` says which purpose belongs between which things. Separate controls stand at least `space.related`
   apart, which a test measures.
3. The neutral small text is at least 12 on 16 points, and `apply` passes `text.caption` and `text.overline` to `Kit::ty`.
4. The header of a panel has a fixed order, distances and buttons without an edge.
5. A theme that sets only colors gets the neutral measures.
6. `no-literal-size` also reads the distances of the gallery's pages.

**Added requirements:** `DSL-015`, `DSL-016`, `DSL-017`, `DSL-018`, `DSL-019`.

**Changed requirements:** `DSL-010`, `DSL-012`.

**Changed through `interfaces.toml` only:** `DSL-001`, `DSL-011`.

**Retired requirements:** none.

**Files that differ from v2:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`,
`requirements.md`. `FREEZE.sha256` of v2 is not copied.
