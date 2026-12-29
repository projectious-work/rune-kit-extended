# forms-and-validation: changes from v1 to v2

**Rationale:** v1 left dates, long choices and long texts to a later version (its open questions F2 and F4). Forms of
business applications need all three.

**Added requirements:** `FRM-050` to `FRM-056`.

**Changed requirements:** `FRM-034` (Enter submits in a text field of one line; in several lines it begins a new one),
`FRM-035` (texts come from `Messages` or `InputMessages`).

**Changed through `interfaces.toml` only:** `FieldKind` and `FieldError` have more variants; `Form::build_in`,
`InputMessages`, `DateStyle` and the story `patterns.form.fields` are new.

**Retired requirements:** none.

**Sections:** the sections that the standards require since version 5.0.0 were added; they change no requirement. The
open questions of v1 are now decisions: F1 and F3 as proposed, F2 and F4 by this version.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`. New:
`summary.md`, `design/form.png`. `FREEZE.sha256` of v1 is not copied.
