# co-editing: requirements (feature, v2)

Normative, *EARS* style. IDs `COE-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## People and places

- **COE-001** A component SHALL show the others where the host says that they are, by the name that the host gives: the
  name of an account or a pseudonym.
- **COE-002** A place of the user, of someone who is not among the people or with names above `spot` SHALL change
  nothing.
- **COE-003** WHEN someone leaves, their place SHALL go. WHEN the user hides the others, no component SHALL show where they
  are; the list of the people SHALL stay.
- **COE-004** The library SHALL say whether the own place is another one than the last that the host was told.

## The same for everyone

- **COE-010** WHEN several people change something at the same time, every window that got the same messages in the same
  order SHALL hold the same. The own change SHALL show at once.
- **COE-011** Undo SHALL take back the last step of the user and nothing of the others. What someone else has set anew SHALL
  stay as they set it, and what the user made SHALL stay where someone else has changed something in it since.
- **COE-012** The host SHALL pass every message to every window, the sender too, in one order; it needs not understand it.
  A message that comes twice SHALL count once. WHERE a message is missing or wrong, `receive` SHALL say so. Someone who
  joins SHALL start from a snapshot.
- **COE-013** A message that more than 1,000 steps overtook SHALL be taken by nobody; its sender SHALL send it again.
- **COE-037** A message SHALL hold at most 200 changes; what is more SHALL go in further messages, in their order.
- **COE-038** IF a message holds more, or fitting it to what its sender did not know takes more work than one message may
  take, THEN nobody SHALL take it, and every window SHALL decide that alike. Its sender SHALL send it again. The host SHALL
  pass such a message on like any other.
- **COE-039** WHERE a step of undo would take more work than allowed to stay right beside the changes of others, the oldest
  steps SHALL be forgotten.
- **COE-014** Rows, settings and values of the host SHALL merge by row and column. Different columns of one row SHALL both
  count; in one column the last one counts.
- **COE-015** Nodes and links of a graph SHALL merge. A link whose end is gone SHALL go.
- **COE-016** Appointments and bookings SHALL merge by appointment.
- **COE-017** Tasks of a plan SHALL merge by task, and every change SHALL have a way back.
- **COE-018** A new title of a task SHALL leave the times that someone else has set.
- **COE-019** Moves and contents of cards SHALL merge. A card whose neighbor is gone SHALL stand at the end of its column.
- **COE-029** Fields, measures and filters of a pivot SHALL merge by field.

## Texts

- **COE-020** Changes of one text SHALL lead to the same text in either order.
- **COE-021** What one person writes SHALL stay where another one deletes around it.
- **COE-022** A change that does not fit the text SHALL change nothing.
- **COE-023** Three writers with a slow network SHALL get the same text.
- **COE-024** Blocks, their kinds, levels, styles and tables SHALL be the same for everyone.
- **COE-025** WHEN one person parts, joins or moves blocks, what others write in them at that moment SHALL go along. What
  replaces words on both sides of a new edge SHALL stand where the first of them stood.
- **COE-026** Every change of a document of blocks SHALL have a way back.
- **COE-027** A caret SHALL stay at its words, also if they come into another block.
- **COE-028** A change that leads above a limit SHALL have no effect for anyone. WHEN an own change goes because of that, the editor SHALL say so,
  and the own changes after it SHALL stay as far as they fit.

## What shows

- **COE-030** The data grid, the fields of a pivot, the board, forms, the property inspector, the plan, both calendars, the node editor, the dashboard,
  the file manager and both text editors SHALL show who else is where, and say it to assistive technology. `attended`
  SHALL do the same for any other element.
- **COE-031** `PeopleBar` SHALL list everyone who is there, lead to where someone is and hide the others.
- **COE-032** The Markdown editor SHALL show the carets and the chosen words of the others and their names below the text. A
  press on a name SHALL scroll there.
- **COE-033** The block editor SHALL do so too, and have a sign beside each block where someone is. That sign SHALL cover no
  word.
- **COE-034** New blocks of two windows SHALL never have the same identity, if the windows have different names.
- **COE-035** While a text is shared, both editors SHALL report that the caret moved.

## Look and use

- **COE-050** Colors SHALL come from `PeopleTokens`. A color SHALL never be the only mark of a person: initials or the name
  SHALL stand beside it, with at least 4.5:1.
- **COE-051** Signs SHALL take no press and no focus from what they lie on. Names that lead somewhere SHALL work with the
  keyboard and be at least 44 points high where the kit asks for touch.
- **COE-052** Without others, every component SHALL look as before.

## Quality

- **Functional suitability (correctness):** 0 differences between windows after all messages came (`COE-010`), in random runs
  with three windows.
- **Reliability (fault tolerance):** 0 stops for messages that are wrong, late, missing or double (`COE-012`, `COE-013`,
  `COE-022`).
- **Interaction capability (accessibility):** 0 people who can be told apart by color alone (`COE-050`).

## Security and data

- **COE-060** The debug output of texts, blocks and their changes SHALL hold no words.
- **COE-061** Names SHALL be drawn as plain text, cut to a bounded length. Characters that hide something in a name, such as those
  that turn the direction of writing, SHALL show by their code; those that join letters or parts of an emoji SHALL stay.

Names and places of people are personal data of the host. They are held in memory only and are not stored, sent or logged by
the library. *Spoofing:* a message says itself who sends it; the host has to check that against who is signed in.
*Tampering:* a message can only do what a user can do; the host checks the rights before it passes one on. *Denial of
service:* limits (`COE-002`, `COE-013`, `COE-028`, `COE-037` to `COE-039`). No secrets, authentication or cryptography.
