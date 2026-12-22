# rune-kit-extended: changes from v1 to v2

**Rationale:** the owner decided on 2026-12-22 to add scenes, simulation and game building blocks, and to
drop WebGL2 in favor of WebGPU with a CPU fallback.

**Added requirements:** `RKE-073` to `RKE-082`.

**Changed requirements:** `RKE-003` (a set of libraries from one repository), `RKE-004` (nine areas),
`RKE-006` (WebGPU, or the CPU renderer), `RKE-051` (scene files are untrusted).

**Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`,
`requirements.md`. `FREEZE.sha256` of v1 is not copied.
