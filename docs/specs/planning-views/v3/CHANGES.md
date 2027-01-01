# planning-views: changes from v2 to v3

**Rationale:** F-151 makes everything in the gallery editable; the resource view was for reading only.

**Added requirements:** `PLV-072`, `PLV-073`, `PLV-074`, `PLV-075`, `PLV-076`, `PLV-077`, `PLV-078`, `PLV-079`, `PLV-080`, `PLV-081`.

**Changed requirements:** `PLV-066` (the resource view has its own switch).

**Changed through `interfaces.toml` only:** none.

**Retired requirements:** none.

**Catalog:** `WorkChange`, `Plan::worked`, `Assignment::given_to` and `taking`, `WorkProposal`, `editable`, `locked` and `on_proposal` of
`ResourceView`, `proposals`, `accept` and `reject` of its state, and `PlanWorkMessages`. All of it is additive. In the roadmap and
the calendar, buttons that have no room now stand in a menu; their keys stay.

**Files that differ from v2:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`; new is `design/resources.png`. `FREEZE.sha256` of v2 is not copied.
