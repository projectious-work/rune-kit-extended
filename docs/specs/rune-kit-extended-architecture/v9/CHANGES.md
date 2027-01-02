# rune-kit-extended-architecture: changes from v8 to v9

**Rationale:** a host that shows one board or one kind of drawing had to compile a whole area, and with it the areas that this
one needs. Now each part has a feature of its own (F-165, ADR-0012).

**Added requirements:** `RKA-103`, `RKA-104`.

**Changed requirements:** `RKA-007`: the features are those of the parts; the feature of an area turns on all its parts.

**Retired requirements:** none.

**Catalog:** `feature` holds the parts, what the parts of an area share (`-base`), the areas and `full`. A module is compiled by
the part or the base that holds it. The areas enable the same modules, dependencies and Rune Kit features as before. No module
and no library is new. Feature specifications based on version 8 stay valid.

**Files that differ from v8:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`.
`FREEZE.sha256` of v8 is not copied.
