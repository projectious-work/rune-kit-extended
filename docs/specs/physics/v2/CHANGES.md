# physics: changes from v1 to v2

**Rationale:** the core of the engine (roadmap F-155) needs what moves in a game: joints, figures, vehicles, more forms,
layers, and worlds that can be copied and stored.

**Added requirements:** `PHY-005`, `PHY-006`, `PHY-007`, `PHY-012`, `PHY-021`, `PHY-032` to `PHY-036`, `PHY-040` to
`PHY-043`, `PHY-050` to `PHY-052`, `PHY-060`, `PHY-061`.

**Changed requirements:** none. Names and defaults of v1 stay. The fingerprint of a world now also covers how fast bodies
turn, so a recording with physics from an earlier version names a difference at its first step.

**Retired requirements:** none. Joints, vehicles and meshes are no longer non-goals.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md` and
`summary.md`. `FREEZE.sha256` of v1 is not copied.
