# kanban-board: changes from v1 to v2

**Rationale:** F-97 splits a board into rows, such as one per team. v1 left swimlanes to a version of their own.

**Added requirements:** `KAN-050`, `KAN-051`, `KAN-052`, `KAN-053`, `KAN-054`, `KAN-055`, `KAN-056`.

**Changed requirements:** `KAN-032` (a lane that changed or is gone ends a move too), `KAN-040` (the name of a list says its
lane).

**Changed through `interfaces.toml` only:** `KAN-003` (`Place` has a lane), `KAN-041` (two more keys).

**Retired requirements:** none.

**Catalog:** `BoardLane`, `Board::with_lanes`, `Board::lanes`, `Board::lane_of`, `BoardCard::lane`, `Place.lane`, `BoardEvent::LaneFolded`,
`BoardState::is_lane_folded`, `BoardState::set_lane_folded`, `SwimlaneMessages`. The basis is `rune-kit-extended-architecture@v7`.

**Files that differ from v1:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`,
`design/lanes.png`, `design/lanes-narrow.png`. `FREEZE.sha256` of v1 is not copied.
