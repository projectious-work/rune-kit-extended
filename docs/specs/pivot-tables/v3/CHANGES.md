# pivot-tables: changes from v2 to v3

**Rationale:** the first trial by a person showed that the field list was hard to use. Up to five signs stood beside each field, the
average could be reached only by pressing one button several times, and nothing showed where a dragged field would go.

**Added requirements:** `PVT-035` to `PVT-039`.

**Changed requirements:** `PVT-020` (the line of measures shows the function below the name), `PVT-031` (a menu takes the place of the
buttons).

**Changed through `interfaces.toml` only:** the event `FieldsShown`, `PivotFields::foldable`, `PivotState::fields_shown` and
`show_fields`, and the texts of the menus in `GridTexts`. The element keys of the old buttons are gone; hosts that press them in their
tests press the choices of the menus now.

**Retired requirements:** none.

**Basis:** `rune-kit-extended-architecture@v7` instead of v6, where the feature `data-grid` turns on `app-drag` of Rune. Without it Rune
draws nothing at the pointer while something is dragged.

**Files that differ from v2:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`, `summary.md`,
`design/pivot.png`. `FREEZE.sha256` of v2 is not copied.
