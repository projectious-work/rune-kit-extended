# form-designer: overview (feature, v1)

Non-normative. Requirements are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users put a form together or change it without code (F-170).

## Scope and non-goals

`FormDesign` with its changes, checks and stored text in `model.form`; pages, sections, columns and number fields for
the `Form` that exists; `FormDesigner` in `view.patterns`. Feature `form-designer`, which needs `serde` and the
conditions without a table of `rule-editor`.

**Non-goals:** storing and evaluating answers, sending a form, groups inside groups, passwords and hidden fields, a
theme of its own for each form, several people who design one form at the same time.

## Success criteria

- A user makes a form with a condition, a group and two pages without a pointer (journey 1).
- A design that a newer release stored loses nothing when this release changes it (`FDS-003`).

## Assumptions and dependencies

- `forms-and-validation@v2` and `form-groups@v1`: the preview is that form, and a group repeats its rows.
- `rule-editor@v1`: the editor for conditions.

## Decisions and alternatives

- **A design is data of its own, not a changed `FormState`.** A `FormState` holds answers, and rules that are
  functions; neither can be stored or compared. `form_state` makes one from the design.
- **Each change gives the change that undoes it.** The application keeps these for undo and redo, as with the other
  editors. The rejected alternative, copies of the whole form, would not say what changed.
- **Identities never come back.** A new field can therefore never show the answers of a removed one.
- **The form is the editor's picture.** Fields in the middle look like those in the preview, without input. Two
  columns are named there and shown in the preview, because the gaps to drop into are clear only in one column.
- **Sections and pages move by menu and keys, not by the pointer.** They are seldom moved, and a dragged page would
  have to scroll past the whole form.
- **No password as a kind.** A form that anyone can design must not look as if it may ask for passwords.
- **A question only where answers lose their meaning.** A stricter rule is done at once and named in a line.

## Risks

| Risk | Level | Response |
|---|---|---|
| A design comes from a stranger | medium | Limits for number and length; what does not fit is refused (`FDS-004`) |
| An application applies a change without asking for answers | medium | The answers are counted by the application; `FormDesign::answered` works without the view |
| Large forms draw slowly | low | At most 500 fields |

## Open points

None.

## Release and rollback

Additive. An application takes the designer out by leaving out its feature; stored designs are JSON, which stays
readable.
