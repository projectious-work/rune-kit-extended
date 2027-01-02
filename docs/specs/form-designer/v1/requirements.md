# form-designer: requirements (feature, v1)

Normative, *EARS* style. IDs `FDS-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## The design as data

- **FDS-001** A design SHALL hold a title, pages, sections, fields and groups with their settings, without answers.
- **FDS-002** Two designs SHALL be comparable, and a design that is written and read again SHALL be equal to the first.
- **FDS-003** Settings, kinds of fields and conditions that this release does not know SHALL survive reading, changing and
  writing. A setting that is written in a way that this release does not know SHALL be kept until the user sets another
  one, and SHALL be named as a problem of its field or group. A field of an unknown kind SHALL be named as such and SHALL
  NOT appear in the form.
- **FDS-004** IF a stored text is no design, has an identity twice, or exceeds a limit of `interfaces.toml`, THEN reading
  SHALL refuse it with the cause and change nothing.
- **FDS-005** Each change that is applied SHALL give the change that undoes it, and that one SHALL give the first again.
- **FDS-006** Undoing SHALL bring back a removed part with all its settings at its old place.
- **FDS-007** IF a change does not fit the design, THEN it SHALL be refused and the design SHALL stay as it was.
- **FDS-008** The identity of a removed part SHALL NOT be given to a new one.
- **FDS-009** For each field and group the design SHALL name the next and the previous place, through groups, sections and
  pages.

## The form that follows

- **FDS-010** A design SHALL give a `FormState` with its fields, groups, required fields, limits and options, and a
  `FormLayout` with its pages, sections and columns.
- **FDS-011** Each field SHALL start with its default value, also in a new row of a group.
- **FDS-012** What does not work in the form SHALL be named with its field and its cause. The form SHALL be made without it.
- **FDS-013** A condition SHALL read only fields that stand before its own; another one SHALL be named as a problem.
- **FDS-014** For a change and the number of answers that each field has, the design SHALL say which fields lose answers.
- **FDS-015** It SHALL also say which fields have answers that may break a stricter rule.
- **FDS-016** WHILE the condition of a field or group does not hold, the form SHALL NOT show it, also in the rows of a group.
  A test of a field or option that is gone SHALL hold for nothing.
- **FDS-017** A copy of a group SHALL read its own fields in its conditions, not those of the first one.

## Pages of a form

- **FDS-020** A form with several pages SHALL show one at a time with its number, and SHALL submit only on the last one. What
  the user typed SHALL stay when the page turns.
- **FDS-021** IF a field of the page is invalid, THEN the page SHALL NOT turn and the focus SHALL go to that field. On
  submit the form SHALL go to the page of the first invalid field.
- **FDS-022** Fields of a section in two columns SHALL stand beside each other where there is room and below each other on
  a phone. A group and a wide field SHALL take the whole width.
- **FDS-023** A number SHALL be typed with the separators of the user's language and kept in one form for all.

## Designing

- **FDS-030** A press on a kind in the palette SHALL add a field behind the chosen part, choose it and let the user type
  its name at once.
- **FDS-031** Fields and groups SHALL move by the pointer, and new ones SHALL come in by it. The place where they would land
  SHALL be shown. A group SHALL NOT go into a group.
- **FDS-032** Alt with the arrow keys SHALL move the chosen field or group through all places; Delete SHALL remove it. Each
  step SHALL be announced. A field with answers SHALL go past groups, because it would lose them there; its menu SHALL offer
  the way into the nearest group or out of its own.
- **FDS-033** Pages and sections SHALL be added, named, moved and removed.
- **FDS-034** A menu at each part SHALL offer all that the keys do, and a copy.
- **FDS-040** The settings of the chosen part SHALL offer its name, kind, help, whether it is required, limits and the
  value to start with, each only where the kind has it.
- **FDS-041** Options SHALL be added, named, ordered and removed. An option SHALL count once it has a name.
- **FDS-042** IF a change loses answers, THEN the designer SHALL name the fields and the number of their answers and SHALL
  propose the change only once the user says so. IF the application changes the design meanwhile, THEN the question SHALL end
  without a change.
- **FDS-043** The designer SHALL show what the application has. What the application refuses SHALL NOT stay in the settings.
  WHEN the application changes the chosen part, the setting that the user types in SHALL keep the focus.
- **FDS-044** The condition of a field or group SHALL be made with the editor of `rule-editor`, with the fields before it.
- **FDS-045** Each change SHALL be a proposal to the application; the designer SHALL change nothing itself. Letters typed in
  one setting SHALL be marked as one step for undo, until the design changes in another way.
- **FDS-050** The preview SHALL be the `Form` itself with its pages, rules, conditions and groups, as wide as the place or
  as wide as a phone. What is entered there SHALL stay there.
- **FDS-051** At 360 points all actions SHALL be possible, the settings SHALL stand below the chosen part, and nothing SHALL
  stand outside the page.
- **FDS-052** Texts of others SHALL be cut for display at the limits of the library, so that no design makes a view slow.

## Quality

- **Interaction capability (accessibility):** 0 actions need a pointer (`FDS-032`, `FDS-034`).
- **Reliability (recoverability):** 0 kinds of change cannot be undone (`FDS-005`).
- **Performance efficiency (time behaviour):** a frame of a design with the longest allowed texts stays within the limit
  that the tests of `SEC-006` set for every view (`FDS-052`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** a stored design may come from others; the user types texts.
*Denial of service:* number and length are limited on reading and on each change (`FDS-004`), and for drawing
(`FDS-052`). *Tampering:* a change that does not fit changes nothing (`FDS-007`). *Spoofing:* a new field never gets
the answers of a removed one (`FDS-008`), and no kind asks for a password. *Information disclosure:* the designer is
told only how many answers there are, never what they say. *Repudiation* and *elevation of privilege* do not apply.

**Data and class:** the design in memory, class set by the application. **Retention and deletion:** what is entered in
the preview is dropped with the preview. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
