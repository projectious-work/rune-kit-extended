# gallery-application: changes from v5 to v6

**Rationale:** the owner accepted the roadmap up to version 1.0 on 2026-12-29 and asked to build it at once and in parallel. This version
grows with each feature that reaches the collecting branch; it is frozen when all of them are there.

1. Pages for every feature of the roadmap up to version 1.0. The group "Application frame" is new, for what stands around the content
   of an application. The group "Data and documents" would have had more than 20 pages; it is now "Tables", "Documents and files" and
   "Networks and operations". The group "Drawings" is new, for drawings in the style of textbooks (`drawings@v1`). The group "Notation" is new, for what
   fields of study write in a way of their own, such as timing diagrams (`timing-diagrams@v1`).
2. A new example "Movements" on the page "States and notices" (`purposeful-motion@v1`).
3. Each page has a sign of its own in the navigation. Before, all pages of charts had the same one.
4. On a phone the gallery has a frame of its own, with places at the bottom instead of the navigation at the side (`mobile-gallery@v1`).
5. A calmer frame after the owner's review of 2026-12-30: the groups of the navigation open and close, the mark is a quiet badge at the
   head of a page only, headings take the text styles of the design layer, and every component stands on a card.
6. The neutral theme and the color themes follow the look of the projectious theme, which the owner accepted on 2026-12-30: bars and cards
   above the ground of the window, headings that differ clearly, quiet dividing lines and filled checked boxes.
7. A group "Notation" with the pages "Chess" (`chess-diagrams@v1`) and "Chemistry" (`chemical-notation@v1`).
8. A page "Working together" with two windows of two people (`co-editing@v1`).
9. The basis is `rune-kit-extended-architecture@v7`.

**Added requirements:** `GAL-110`, `GAL-115`, `GAL-175`, `GAL-180` to `GAL-184`.

**Changed:** `GAL-063` (it holds for the color themes too).

**Changed through `interfaces.toml` only:** `GAL-002`, `GAL-009`, `GAL-012`, `GAL-057`, `GAL-058`, `GAL-059`, `GAL-072`, `GAL-073`, `GAL-074`, `GAL-080`, `GAL-081`.

**Retired requirements:** none.

**Files that differ from v5:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `overview.md`, `summary.md`, the titles
of `journeys.md` and `requirements.md`, the new pictures `design/docking.png`, `design/compare.png` and
`design/phone.png`, and the pictures that are gone: `design/approvals.png`, `design/board.png`, `design/capacity.png`,
`design/data-grid-before.png`, `design/data-grid.png`, `design/delivery.png`, `design/diagrams.png`,
`design/inputs.png`, `design/network.png`, `design/pivot.png`, `design/plot.png`, `design/shares.png`,
`design/theme-choice.png`, `design/versions.png`. `FREEZE.sha256` of v5 is not copied.
