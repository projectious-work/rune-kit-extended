# topology-view: changes from v1 to v2

**Rationale:** users asked for drawings that can be edited (F-151). `graph-editing@v1` says how; this version lets it in.

**Added requirements:** `TPV-031`.

**Changed requirements:** `TPV-013` (says that a group in a system is refused too; v1 meant it, and the code let it pass).

**Retired requirements:** none.

**Catalog:** the new section `[editing]` names what comes from `graph-editing@v1`. No name of v1 changes.

**Sections:** the overview takes editing out of the non-goals. The summary describes only what changes.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md` and
`design/page.png`. New: `CHANGES.md`. `FREEZE.sha256` of v1 is not copied.
