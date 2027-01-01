# diagram-texts: requirements (feature, v1)

Normative, *EARS* style. IDs `DGT-NNN` are unique in this slug and never reused. Names and notations are in `interfaces.toml`, which
prevails for them.

## Every notation

- **DGT-001** `parse` SHALL give the drawing of a text, or the place of the first mistake and its cause in words.
- **DGT-002** What `write` gives SHALL be read as the same drawing again. It MAY give a text that is refused only in the cases of
  `interfaces.toml`, `[refused]`.
- **DGT-003** A name with spaces, signs or a word of the notation SHALL stand in quotes. In a text in quotes, a backslash SHALL stand
  before a quote and a backslash, except in a formula.
- **DGT-004** In proofs and commutative diagrams, what stands between dollar signs in quotes SHALL be taken as a formula without a
  change. A dollar sign alone SHALL be written with a backslash before it.
- **DGT-005** Empty lines and lines of comment SHALL be passed over.
- **DGT-006** IF a text is longer than `notation`, or has more parts than the kind of drawing takes, THEN `parse` SHALL refuse it.

## Aid

- **DGT-010** For a text and a caret, `suggest` SHALL offer what can stand there: the words of the line that are not in it yet, and the
  names of parts that fit there.
- **DGT-011** Each option that stands for itself, and each line of the help, SHALL lead to a text that can be read, or to the start of
  one.
- **DGT-012** Every word of an option, of the help and of a mistake SHALL go through the function of the application for its language.
  English and German SHALL be complete.
- **DGT-013** Above `aided_text`, `suggest` SHALL offer nothing.

## Each kind

- **DGT-020** A Petri net SHALL be written with one place, transition or arc on each line. An arc SHALL join a place and a transition;
  only one from a place to a transition SHALL block.
- **DGT-021** Petri nets and commutative diagrams SHALL keep to `EDB-023` of `edit-beside@v1`: places, transitions and objects without a
  place go where states without one go.
- **DGT-030** A mind map SHALL be written with one concept on each line. A line SHALL hang on the nearest line above that is less deep,
  however deep that is; the signs of a list before a name SHALL be passed over. Only one line SHALL be least deep.
- **DGT-031** The identity of a concept SHALL be its name, and for the same name a number behind it, or the one that it is given.
- **DGT-040** Of a Mermaid `erDiagram` these parts SHALL be read with the same meaning: entities with another text in square brackets,
  attributes in braces with a type, a name and keys, the eight signs for how many, solid and dotted lines, a label, the directions `LR`
  and `TB`, and comments. An entity that only a relation names SHALL be drawn too. `UK` and a remark behind an attribute SHALL be read and
  not drawn. Other parts SHALL be refused with their place.
- **DGT-041** Weak entities, attributes with many values and derived ones, roles, more than two ends, attributes of a relation and the
  choice of the notation SHALL have words of their own. An attribute with such a word as its name SHALL stand in quotes.
- **DGT-050** A chain SHALL be written with one step on each line, in their order. The steps below a line for a branch SHALL belong to
  it.
- **DGT-060** A proof SHALL be written with one statement on each line, in any order, with the names of those that it follows from. IF
  statements follow from each other in a circle, THEN it SHALL be refused.
- **DGT-070** A commutative diagram SHALL be written with one object, arrow or arrow between arrows on each line.

## The gallery

- **DGT-080** Each example of the four pages SHALL be drawn from the text beside it, with undo and a way back to the first text.
- **DGT-081** Buttons on these pages that change the drawing SHALL change the text, each as one step of undo.
- **DGT-082** WHILE a net is played, its tokens SHALL move without a change of the text. WHEN the text changes, it SHALL begin anew.
- **DGT-083** At 360 points the text SHALL open with a button, and nothing SHALL be cut off.

## Quality

- **Reliability (fault tolerance):** 0 texts stop the application (`DGT-001`, `DGT-006`).
- **Interaction capability (learnability):** each form of a notation has an example in its help (`DGT-011`).

## Security and data

Texts may come from others. They are held in memory only and shown as plain text. *Denial of service:* length, parts and depth have
limits (`DGT-006`). No secrets, authentication or cryptography.
