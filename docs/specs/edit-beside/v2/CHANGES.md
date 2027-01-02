# edit-beside: changes from v1 to v2

**Rationale:** messages name the line of a mistake, but the lines had no numbers. The owner asked for them in every source text
(2027-01-02).

**Added requirements:** `EDB-070`, `EDB-071`, `EDB-072`, `EDB-073`, `EDB-074`.

**Changed requirements:** none.

**Changed through `interfaces.toml` only:** the element keys of the numbers and of the text within its field are named.

**Retired requirements:** none.

**Basis:** `rune-kit-extended-architecture@v8` instead of v7.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`;
the picture `design/numbers.png` is new, the others are those of v1. `FREEZE.sha256` of v1 is not copied.
