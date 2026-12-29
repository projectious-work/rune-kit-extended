# gallery-application: changes from v4 to v5

**Rationale:** the owner asked on 2026-12-25 for the features of v0.2.0 and for a better layout of the pages, and on 2026-12-29 to
build everything in parallel. This version holds what the gallery shows of them.

1. New pages `approvals`, `versions`, `pivot`, `diagrams`, `delivery`, `shares`, `board`, `network` and `capacity`, and five examples on `forms` and one on
   `states`; dashboards whose panels can be maximized.
2. The color themes in the choice of themes.
3. One layout for all pages: head, margin, left edge, one row of controls, settings in a column at the right.
4. The browser build carries the notices of third parties and works from any folder, for the documentation site.
5. The basis is `rune-kit-extended-architecture@v6`, which allows Rune's features `icc` and `svg` for the copied examples.

**Added requirements:** `GAL-061`, `GAL-062`, `GAL-074` to `GAL-085`.

**Changed requirements:** `GAL-008`, `GAL-011`, `GAL-013`, `GAL-026`, `GAL-042`, `GAL-046`, `GAL-049`, `GAL-050`, `GAL-053`,
`GAL-072`.

**Changed through `interfaces.toml` only:** `GAL-002`, `GAL-009`, `GAL-012`, `GAL-027`, `GAL-047`, `GAL-058`, `GAL-059`,
`GAL-066`.

**Retired requirements:** none.

**Files that differ from v4:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`, `design/approvals.png`, `design/board.png`, `design/data-grid.png`,
`design/data-grid-before.png`, `design/capacity.png`, `design/delivery.png`, `design/diagrams.png`, `design/inputs.png`,
`design/network.png`, `design/pivot.png`, `design/plot.png`, `design/shares.png`, `design/theme-choice.png`,
`design/versions.png`. `design/buttons.png`, `design/marked.png`, `design/start-before.png` and `design/start.png` of v4 are left out, and its `FREEZE.sha256` is not copied.
