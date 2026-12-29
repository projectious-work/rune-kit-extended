# bulk-actions: requirements (feature, v1)

Normative, *EARS* style. IDs `BKA-NNN` are unique in this slug and never reused. Names, limits and keys are in
`interfaces.toml`, which prevails for them.

## Model

- **BKA-001** `BulkPlan` SHALL hold the selected rows, each change, each removed row and each row that is left out with
  its reason, and SHALL count rows, not cells.
- **BKA-002** `is_current` SHALL be true only while every touched row exists and every cell still holds the value of the
  plan.

## Selection

- **BKA-010** With boxes, a plain press on a box SHALL add or remove its row, Shift SHALL add the rows between, Space
  SHALL tick the row of the cursor, and moving the cursor SHALL NOT change the selection.
- **BKA-011** The box above SHALL tick every shown row or none, and SHALL show when only some are ticked.
- **BKA-012** A row that no longer exists SHALL NOT stay selected.

## Actions

- **BKA-020** An action SHALL first show how many rows change, go and stay, with the reasons, and the first changes
  with the old and the new value. A row SHALL count once, however often the plan names it. Only a second press SHALL
  give the plan to the host. An action that does harm SHALL look so.
- **BKA-021** If the rows or the selection differ from the preview when the user agrees, then nothing SHALL be handed
  over, and the user SHALL be told and offered a new preview.
- **BKA-022** Escape and *Cancel* SHALL close the preview without a change, and the focus SHALL go back to the grid.

## Quality

- **Interaction capability (user error protection):** 0 actions run without a preview (`BKA-020`).

## Security and data

The host decides what an action may do and checks it again when it carries it out. *Tampering:* a plan that is no longer
true is not handed over (`BKA-021`). *Denial of service:* the preview names at most `changes` changes. *Repudiation:*
the host gets the whole plan and can log it. *Elevation of privilege:* the grid grants nothing. *Spoofing* does not
apply: the host acts on events in its own process. **Data and class:** cell values of the host, in memory only; class
set by the host. **Retention and deletion:** the plan is dropped when the preview closes. **Secrets, authentication,
cryptography:** none.
