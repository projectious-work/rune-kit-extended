# rune-kit-extended: changes from v3 to v4

**Rationale:** the owner decided on 2026-12-25 that `rune-theme-projectious` depends on Rune only, that this product offers
that theme as a choice, and that the gallery of this product also shows Rune's standard components.

**Added requirements:** `RKE-087` to `RKE-090`.

**Changed requirements:** `RKE-008` (the name of the theme is a second exception), `RKE-055` (allows this one theme package,
optional for hosts, and forbids a circle).

**Retired requirements:** none.

**Catalog:** surface `projectious-theme` added; `RKE-090` added to surface `gallery`.

**Also:** journeys J14 and J15, step 5 of J2.

**Files that differ from v3:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`,
`requirements.md`. `FREEZE.sha256` of v3 is not copied.
