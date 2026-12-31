# planning-views: changes from v1 to v2

**Rationale:** F-151 makes everything in the gallery editable; the roadmap and the calendar were for reading only.

**Added requirements:** `PLV-060`, `PLV-061`, `PLV-062`, `PLV-063`, `PLV-064`, `PLV-065`, `PLV-066`, `PLV-067`, `PLV-068`,
`PLV-069`, `PLV-070`, `PLV-071`.

**Changed requirements:** `PLV-059` (also the open proposals of the view itself).

**Changed through `interfaces.toml` only:** `PLV-050` (one more event).

**Retired requirements:** none.

**Catalog:** `editable` and `locked` of `CalendarView` and `RoadmapView`, `RoadmapView::structure`, `proposals`, `accept` and `reject` of their
states, `CalendarEvent::Proposed`, `RoadmapEvent::Proposed`. Both events are no longer `Eq`, because a proposal holds
progress as a number with a fraction. The basis is `rune-kit-extended-architecture@v7`.

**Sections:** `overview.md` and `journeys.md` have the sections that the standards require since version 5.0.0; the open questions of v1 are
settled as recommended there, except the key that goes to the next over-allocation, which is not built. `summary.md` is new.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`; new are `CHANGES.md`,
`summary.md`, `design/roadmap.png` and `design/calendar.png`. `FREEZE.sha256` of v1 is not copied.
