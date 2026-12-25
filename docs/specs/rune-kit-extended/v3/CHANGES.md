# rune-kit-extended: changes from v2 to v3

**Rationale:** the owner decided on 2026-12-25 that well-known color themes become an optional part of the product.

**Added requirements:** `RKE-083` to `RKE-086`.

**Changed requirements:** `RKE-008` (the optional color themes are the only exception to "no brand"), `RKE-055` (says
"package that holds a theme", because the color themes are a part of the product and not a dependency).

**Retired requirements:** none.

**Catalog:** surface `color-themes` added.

**Also:** terms Color theme and Brand theme, journey J13, step 5 of J2.

**Files that differ from v2:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`,
`requirements.md`. `FREEZE.sha256` of v2 is not copied.
