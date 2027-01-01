# portfolio-views: changes from v1 to v2

**Rationale:** F-151 makes everything in the gallery editable; the portfolio was for reading only.

**Added requirements:** `PFV-050`, `PFV-051`, `PFV-052`, `PFV-053`, `PFV-054`, `PFV-055`, `PFV-056`, `PFV-057`, `PFV-058`.

**Changed requirements:** `PFV-032` (the view proposes changes and still makes none).

**Changed through `interfaces.toml` only:** none.

**Retired requirements:** none.

**Catalog:** `Portfolio::moved`, `PortfolioProposal`, `editable`, `locked` and `on_proposal` of `PortfolioView`, `proposals`, `accept` and
`reject` of its state, and `PortfolioEditMessages`. All of it is additive.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`; new are
`CHANGES.md` and `design/moving.png`. `FREEZE.sha256` of v1 is not copied.
