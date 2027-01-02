# edit-beside: requirements (feature, v2)

Normative, *EARS* style. IDs `EDB-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## The text of a drawing

- **EDB-001** WHEN the user changes the text, the editor SHALL tell the application in the same step, so that it can draw
  the new text in the next frame.
- **EDB-002** IF the application reports a mistake, THEN the editor SHALL mark its place in the text by color and underline
  and say the line, the column and the cause in words. Where something is missing at the end, the last character before it
  SHALL be marked.
- **EDB-003** Undo, redo and reset SHALL be buttons above the text. A reset and each text put in by a button or an option
  SHALL be one step of undo.
- **EDB-004** Without a handler the editor SHALL show the text and a copy button, and SHALL take no change.

## The numbers of the lines

- **EDB-070** Before each line of the text the editor SHALL show its number, counted from one, at the height of the first row of
  the line. A line that goes on in further rows, because the field is too narrow, SHALL have no further number there. An empty
  line SHALL have its number too, also the one after a last line break.
- **EDB-071** EDB-070 SHALL hold after each change of the text and of the width of the field, for a text that can only be read, and
  WHILE the field scrolls: numbers and text move together, and the line of the caret stays in sight.
- **EDB-072** IF the application reports a mistake with a place, THEN the number that the message says SHALL be the one that stands
  before the marked line, and this number SHALL have the color of a mistake.
- **EDB-073** The numbers SHALL be no part of the text: they SHALL NOT be selected, copied or told to assistive technology, and a column
  in a message counts from the first character of the line.
- **EDB-074** The source of `MarkdownEditor` SHALL have such numbers in the same way (EDB-070, EDB-071, EDB-073).

## Aid while writing

- **EDB-010** WHILE the word before the caret is the start or a part of an option, the editor SHALL show a list of the
  options that fit, those that start with the word first. An option that is already written in full SHALL NOT be offered.
- **EDB-011** WHEN the user presses Ctrl+Space or Alt+Down, the editor SHALL show all options for the caret, also without a
  letter typed.
- **EDB-012** WHILE the list is open, Up and Down SHALL choose, Enter and Tab SHALL take the choice, and Escape SHALL
  close the list. Without a list these keys SHALL do what they do in every text field.
- **EDB-017** A list that opened by itself SHALL have no choice until the user goes into it: Enter SHALL then end the line and Tab
  SHALL take the first option. It SHALL NOT open for a word that is an option in full. So nobody gets a name that they did not write.
- **EDB-013** The list SHALL stand at the caret and SHALL keep its place while the same word goes on.
- **EDB-014** Below the text the editor SHALL show what can stand at the caret as buttons, so that nobody has to know a key.
- **EDB-015** The help SHALL show each form of the notation with an example and its meaning. A press on a line SHALL put
  the example into the text.
- **EDB-016** Above `aided_text` the editor SHALL offer no options, so that typing stays fast.

## Notations

- **EDB-020** For the rules of a grammar the library SHALL offer the names of the rules, names that are used and have no
  rule yet, letters in quotes, and the signs that can follow. Its help SHALL be in the form that the text uses.
- **EDB-021** An automaton SHALL be written with one state or transition on each line. What `write` gives SHALL be read as the
  same automaton again. Refused are only an automaton without a state, a state without a name, a place farther out than 1,000,
  and a text above `notation`.
- **EDB-022** IF a text of states and transitions cannot be read, THEN the reader SHALL refuse it with the place and the
  cause. Texts above `notation` SHALL be refused.
- **EDB-023** Where some states have a place and others have none, those SHALL stand in a row below them, so that a new line
  does not move what is drawn.

## Dragging in a drawing

- **EDB-030** WHERE a kind of drawing says that a part can be moved, and the application allows it, a drag on the part
  SHALL show its outline at the new place, in the steps of the drawing. WHEN the user lets go, the view SHALL report the
  part and how far it moved. Escape, or a drag that is broken off, SHALL report nothing.
- **EDB-031** Alt with an arrow key SHALL move the selected part by one step.
- **EDB-032** A finger SHALL move only the part that is selected, so that it can pan everywhere else.
- **EDB-033** WHEN a part was moved, all other parts SHALL stay where they are in the window until the user asks for the whole
  drawing.
- **EDB-035** WHILE the text cannot be read, a drag SHALL change nothing in the gallery, because the drawing does not show the text
  then.
- **EDB-034** An automaton SHALL let its states be moved if one of them has a place. `moved` SHALL change only the place in the text and
  leave all other characters as they are.

## The values of a drawing

- **EDB-040** WHEN the user changes a cell, pastes a block, or adds or removes a row, the table SHALL tell the application
  once. Each of these SHALL be one step of undo.
- **EDB-041** A new row SHALL stand below the row of the cursor, or at the end. IF a table has `entry_rows` rows, THEN it
  SHALL take no more.
- **EDB-042** IF a value does not fit its column, THEN the table SHALL refuse it and keep the one before.
- **EDB-043** The table SHALL show at most twelve rows without scrolling and say below them whether they are drawn.

## Look and use

- **EDB-050** Each button SHALL have a name and work with the keyboard; the buttons above a text or a table SHALL be one stop of the
  Tab key. On touch each button SHALL be at least 44 points high. At 360 points nothing SHALL be cut off.
- **EDB-051** After a press with a pointer the focus SHALL be in the field; after a press with a key it SHALL stay on the
  button.
- **EDB-052** A choice in the list, a mistake and the state of the drawing SHALL be told to assistive technology.
- **EDB-053** Distances, type and colors SHALL come from the design layer; every text from `SourceMessages` or the messages
  of the drawing.

## Quality

- **Interaction capability (accessibility):** 0 actions need a pointer (`EDB-012`, `EDB-031`, `EDB-050`).
- **Reliability (fault tolerance):** 0 texts stop the application (`EDB-002`, `EDB-022`).

## Security and data

- **EDB-060** The debug output of a draft and of a table SHALL hold no part of the text and no value.

Texts and values may come from others. They are held in memory only and shown as plain text. *Denial of service:* text,
aid and rows have limits (`EDB-016`, `EDB-022`, `EDB-041`). No secrets, authentication or cryptography.
