# text-copying: changes from v2 to v3

**Rationale:** The maintainer asked on 2027-01-01 that all texts on all pages can be selected. v1 and v2 left out charts, maps,
drawings, chord sheets, tables and lists.

**Added requirements:** `TXC-012` to `TXC-018`.

**Changed requirements:** `TXC-006` (drawings that know only the color of their letters mark with a pale shade of it), `TXC-010`
(all pages of the gallery).

**Changed through `interfaces.toml` only:** `view_all`, which takes the place of `view_others`.

**Retired requirements:** none.

**Basis:** as v2.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`. The picture is that
of v1. `FREEZE.sha256` of v2 is not copied.
