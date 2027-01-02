# headless-simulation: changes from v1 to v2

**Rationale:** the core of the engine (roadmap F-155) goes back in time, for games, for training and for playing together,
where late commands of others change steps that were already computed.

**Added requirements:** `HDS-050` to `HDS-054`.

**Changed requirements:** `HDS-040` allows the threads of the option `physics-threads`. Without it the package still
starts none.

**Retired requirements:** none. Going back in time is no longer a non-goal.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md` and
`summary.md`. `FREEZE.sha256` of v1 is not copied.
