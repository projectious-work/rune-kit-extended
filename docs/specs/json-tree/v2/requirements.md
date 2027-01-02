# json-tree: requirements (feature, v2)

Normative, *EARS* style. IDs `JST-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them. *Holder* means the object or list that holds a value, *entry* a value together with its name if it has one.

## Reading

- **JST-001** The reader SHALL accept what *RFC 8259* calls JSON and nothing else. Each value SHALL keep its place, its name
  and its text as written; equal names SHALL all stay.
- **JST-002** Escaped pairs of halves SHALL be read as one sign; a half alone SHALL show as the replacement sign.
- **JST-003** IF a text is no JSON, THEN the reader SHALL give the line, the column and the kind of the first fault, and
  nothing of the text.
- **JST-004** IF a text exceeds one of the limits, THEN the reader SHALL refuse it with the name of the limit. It SHALL NOT
  call itself for each level.

## Rows

- **JST-010** The tree SHALL have a row for each value whose holders are all open. A row SHALL show the name or the place,
  and the value or how many it holds.
- **JST-011** The search SHALL compare names and values without regard to capital letters. WHEN the user goes to a match, the
  tree SHALL open what holds it. The number of matches SHALL show.
- **JST-012** WHEN the user asks for it, the value or its path SHALL go to the clipboard: a text without its quotes and
  escapes, everything else as written. That SHALL be announced.

## Look and use

- **JST-020** The tree SHALL be one stop of the Tab key. Up, Down, Home, End, PageUp and PageDown SHALL move, Right SHALL
  open or go in, Left SHALL close or go out. Enter and Space SHALL open or close a row that holds entries.
- **JST-021** Each row SHALL be a tree item with its name, its level and whether it is open. The kind of a value SHALL be
  told by its form, not by color alone.
- **JST-022** A value that is too long for a row SHALL show in part, and SHALL be copied whole.
- **JST-023** Distances, colors and type SHALL come from the design layer, texts from `ViewerMessages` and `JsonEditMessages`. Separate
  controls SHALL stand apart by `space.related`. A long name SHALL leave room for the value. Everything SHALL fit into 360 points, and
  WHERE the `Kit` has touch sizes, every control SHALL be at least 44 points high and wide.

## Size

- **JST-030** The tree SHALL build only the rows in view.

## Changes of a document

- **JST-040** `JsonDocument::change` SHALL give a change as one range of bytes of the text and what stands there instead, together
  with the document that results. Putting the one in place of the other SHALL give exactly the text of that document. WHERE a change is about
  one value or name alone, the range SHALL lie within it; otherwise which range is given is not fixed. The document that was asked SHALL stay as it is. Every
  character that no rule of this section names SHALL stay, such as white space, the writing of numbers and escapes.
- **JST-041** `Value` SHALL put a JSON text in place of a value, without the white space around that text. IF the text is not exactly one
  JSON value, THEN the change SHALL be refused with `Syntax`. A byte order mark before it is `Syntax` too.
- **JST-042** `Name` SHALL write another name in quotes. IF another entry of the same object has the name, THEN it SHALL be refused with
  `Taken`. Here and wherever the library writes a text, only `"`, `\` and characters below U+0020 SHALL be escaped: these as `\b`, `\t`, `\n`, `\f`
  and `\r` where that exists, and otherwise as `\u00` with two hexadecimal digits in small letters.
- **JST-043** `Kind` SHALL turn a value into one of another kind as the table below says. IF a list or an object that holds something
  would become a text, a number, true or false, or null, THEN it SHALL be refused with `Holds`. The kind that it has already SHALL be `Same`.
- **JST-044** `Add` SHALL put an entry into a list or an object so that it has the given place there; place 0 is the first one, and the
  number of entries the end. The name SHALL be used only in an object; `Syntax` and `Taken` hold as above.
- **JST-045** `Remove` SHALL take an entry away with one comma. WHERE an entry follows, everything from its start to the start of the
  next one SHALL go; WHERE it is the last of several, everything from the end of the one before to its own end; WHERE it is the only
  one, everything between the brackets.
- **JST-046** `Move` SHALL take an entry with all it holds to a place of a list or an object. The place SHALL count among the entries as they stand
  before the change. Within the same holder the entry SHALL keep its name, its value and what stands between them as written, and the given name
  is not used. An entry that comes into another object SHALL have the given name; IF that object has it already, THEN `Taken`. One that comes into
  a list SHALL have no name. IF the entry would go into itself or into something it holds, THEN it SHALL be refused with `Inside`.
- **JST-047** A new entry SHALL be set apart as its neighbors are. Before an entry it SHALL be written as the entry, a comma and the
  *gap*; at the end as a comma, the gap and the entry. The gap SHALL be the white space between the first comma of the holder and the
  entry after it. WHERE the holder has one entry, it SHALL be the white space between the bracket and that entry if that has a line break, and one
  space otherwise. In an empty holder the entry SHALL stand alone between the brackets. Between a name and its value SHALL stand what
  stands there in the first entry of the object, and `: ` in an empty one. WHEN an entry moves
  within its holder, the gap SHALL be that of the holder before the change; WHEN it moves into another one, the gap SHALL be that of the other one after the entry was
  taken away.
- **JST-048** IF the document that results is above the given limits, THEN the change SHALL be refused with `Limit` and the name of
  the limit: `bytes` first, otherwise the one that is reached first in the order of the text.
- **JST-049** A change SHALL be refused with `Unknown` if its value, its holder or its place does not exist or its holder is no list and no
  object; with `Fixed` if the whole document would be named, removed or moved, or an item of a list would get a name; and with `Same` if
  the text would stay as it is, or an entry would move to the place that it has, which is its own place or the one behind it in its own holder.
- **JST-050** The edit SHALL name the value to go to, as an index in the document that results: the changed, added or moved one; after a removal
  the entry that took its place, otherwise the one before it, otherwise the holder.
- **JST-051** `free_name` SHALL give the wanted name if the object has no entry with it, and otherwise this name with a space and the smallest
  number from 2 on that is free. For a holder that is no object it SHALL give the wanted name.

| From | To | Result |
|---|---|---|
| text | number | its content without escapes and without spaces, tabs and line breaks around it, if that is a JSON number, otherwise `0` |
| text | true or false | `true` if its content without spaces, tabs and line breaks around it is `true`, otherwise `false` |
| number | true or false | `false` if all digits before an exponent are 0, otherwise `true` |
| true, false | number | `1`, `0` |
| null | number; true or false; text | `0`; `false`; `""` |
| number, true, false | text | as written, in quotes |
| text, number, true, false | list; object | a list with it, `[v]`; an object with it under the name `value`, `{"value": v}` |
| null | list; object | `[]`; `{}` |
| any without entries | null | `null` |
| empty list, empty object | text; number; true or false | `""`; `0`; `false` |
| object | list | the same entries without names, and without what stood between a name and its value |
| list | object | the same entries with the names `1`, `2` and so on, each followed by `: ` |

## The state of the tree

- **JST-055** WHEN a state takes an edit, it SHALL show its document, open what holds the value of `JST-050`, and make that value the
  current row. Every list and object that was open SHALL stay open, also inside of what was moved and when it becomes the other kind. After `Value`
  the new value SHALL be open if the old one was, and what it holds closed. What was added SHALL be closed. IF putting the edit into the text that shows does not
  give the text of the document of the edit, THEN nothing SHALL change and `take` SHALL give `false`.
- **JST-056** Undo SHALL bring back the text as it was before the last edit, and redo the text after it, character by character. The last 100 edits
  SHALL be kept. An edit after an undo SHALL end what could be redone. What is open SHALL follow `JST-057`. The current row SHALL be, after undo, the value
  that the edit was about, or for an added one its holder; after redo the value of `JST-050`; what holds it SHALL open.
- **JST-057** WHEN the host shows another document, lists and objects with the same path SHALL stay open, and the current row SHALL stay on
  its path, or on the nearest holder that is still there and shows. Among equal names the first SHALL stand for the first, and so on. What could be undone SHALL go.
- **JST-058** The search SHALL stay after each change of the document, with the matches of the new one. The current row SHALL NOT move by that;
  the current match SHALL be the first one from it on, otherwise the first.

## Editing in the tree

- **JST-060** WHERE the host gives no handler for edits, the tree SHALL take no change, show no control for one and behave as in the sections
  above. WHERE it gives one, each change SHALL be reported once as an event, and the tree SHALL show what the state holds after that. IF the state does
  not hold the document of the edit then, THEN no field SHALL open and nothing SHALL be told.
- **JST-061** WHILE the host locks the tree, it SHALL take no change and report none: no field opens, no entry can be dragged, the controls for changes and
  the entries of the menu for them SHALL be disabled, and the line below the tree SHALL say `locked`. Moving, opening, searching and copying SHALL go on.
- **JST-062** WHEN the user presses Enter on a text or a number, or presses twice on its value, a field with it SHALL open in the row, all
  of it selected. A text SHALL stand there without quotes and escapes, a number as written. On true and false the same SHALL change one into the
  other. On null the same SHALL open the menu of the row. On the value of a list or an object a second press SHALL do nothing more than the first, and Enter on an empty
  one SHALL do nothing.
- **JST-063** WHEN the user presses F2 on an entry of an object, or presses twice on its name, a field with the name SHALL open in the row, and the
  entry SHALL be open or closed as before the first press. On the place in a list both SHALL do nothing.
- **JST-064** Enter and Tab in a field SHALL take what it holds and give the focus back to the tree; Escape SHALL close it without a
  change. WHEN the focus goes elsewhere, a field SHALL take what it holds if that is allowed, and otherwise close without a change; that edit SHALL be
  reported before what the press elsewhere does. What is the same as before SHALL be no edit. WHEN the host shows another document or locks the tree, a field or dialog
  SHALL close without a change. Scrolling its row out of view is no loss of the focus: nothing SHALL be
  reported, and the field SHALL have its text and the focus again WHEN the row is back in view. WHILE a field or the dialog has the focus, every key except Enter, Tab and
  Escape SHALL act on its text alone, Ctrl+Z included; the keys of `JST-063`, `JST-067` to `JST-069`, `JST-071` and `JST-073` SHALL do nothing to the tree.
- **JST-065** IF a number is no JSON number, the name is taken, or the change is refused with `Limit`, THEN the field SHALL stay open and be marked as
  invalid, and the line below the tree SHALL say `bad_number`, `name_taken` or `too_large`. Other actions that are refused with `Limit` SHALL say `too_large` there.
  The line SHALL go with the next key or press that the tree or the field takes, except `locked`, which SHALL stay while the tree is locked.
- **JST-066** A text, a number or a name with a line break or another control character, or with more than 400 characters, SHALL open in a
  dialog with several lines and the buttons to save and cancel. Enter SHALL write a line break there, Escape SHALL cancel, and `JST-065` SHALL hold. Tab SHALL go between the
  text and the buttons. Only the button to save SHALL take the text; a loss of the focus SHALL change nothing and leave the dialog open. IF its
  content without quotes and escapes is above `edited_text`, THEN it SHALL NOT open, and the line below the tree SHALL say `only_source`. The same MAY happen for a
  shorter text that would take too long to draw. A field SHALL take no more than `edited_text`.
- **JST-067** Insert, Ctrl+Enter and the button for it SHALL add an entry with an empty text: at the end inside of the current row if that is a list or an
  object, and otherwise below it. In an object its name SHALL be `new_name` of the messages, made free by `JST-051`, and its field SHALL open;
  Enter and Tab there SHALL open the field of the value, also with the name unchanged. Escape and a loss of the focus SHALL keep the entry and open nothing. In a list
  the field of the value SHALL open at once.
- **JST-068** Delete, Backspace and the button for it SHALL remove the current entry. Ctrl+D SHALL add the same entry again directly below it, in an
  object with a name by `JST-051`.
- **JST-069** Alt+Up and Alt+Down SHALL move the current entry by one place in its holder. Alt+Left SHALL take it out, to the place after its holder.
  Alt+Right SHALL take it to the end of the entry above it in the same holder, if that is a list or an object, and open that. WHERE there is
  no such place, nothing SHALL change, and the tree SHALL take the key all the same.
- **JST-070** An entry that comes into another object SHALL keep its name, or get `new_name` if it had none, both made free by `JST-051`.
- **JST-071** WHEN the user presses the second button of the mouse or holds a finger on a row, or presses Shift+F10 or the menu key, that row SHALL be the current
  one and its menu SHALL open. The current row SHALL have a button for the same menu, which is no stop of the Tab key. The menu SHALL have every action of `JST-012` and of
  `JST-062` to `JST-069`, and the kinds to choose from with a mark at the present one. What is not possible SHALL be disabled: `edit-value` on a list, an object or null, `edit-name` on an item of a
  list and on the whole document, `duplicate` and `remove` on the whole document, `add-inside` on a
  value that is neither, `add-below` on the whole document, kinds that would be refused with `Holds`, and moves without a place.
- **JST-072** WHILE an entry is dragged with the mouse, a card with its name SHALL follow the pointer, and the place of a drop SHALL show: a line
  between two rows, or a frame around the list or object that would take it. In the upper quarter of a row the place SHALL be before
  it, in the lower quarter after it, and between them at the end inside of it. Below an open list or object *after* SHALL be its first place
  inside. On a row that is no list and no object the halves SHALL count. On the whole document every part SHALL mean its end inside, except the lower quarter while it is
  open. Where a drop would be refused, nothing SHALL show and a drop SHALL change
  nothing. Escape SHALL end the drag without a change. WHILE the pointer is held near the upper or lower edge, the tree SHALL scroll that way until its end.
  A finger SHALL scroll; it moves entries by the menu.
- **JST-073** Ctrl+Z SHALL report `Undo`, Ctrl+Shift+Z and Ctrl+Y `Redo`, and two buttons SHALL do the same. A button SHALL be disabled, and its key report
  nothing, while there is no such step: those that the host gives with `steps`, otherwise those of the state. On macOS the command key SHALL stand for Ctrl in
  `JST-060` to `JST-075`.
- **JST-074** After a change the focus SHALL be in the field that opened, otherwise on the tree; a button that was pressed with a key SHALL keep it
  while it is enabled. Assistive technology SHALL be told `added` for a new or repeated entry, `removed`, `moved`, and `changed` for everything else, undo and redo included.
- **JST-075** The whole document SHALL show as a row that cannot be removed, moved, named or duplicated. Its value and its kind SHALL be changed as
  those of any other. IF it is no list and no object, THEN adding SHALL be disabled.

## The gallery

- **JST-080** On the page `json-tree` the example with a text beside it SHALL change the text by each edit in the tree, as one step of undo of
  that text, and the tree by each change of the text. The buttons and the keys for undo SHALL act on the same steps in both places.
- **JST-081** WHILE the text cannot be read, the tree SHALL show the last data that could be read, and be locked. The example `broken` SHALL begin with a text that
  breaks off and the tree of the whole data, and say above the tree that it is broken on purpose.
- **JST-082** The long list SHALL be editable in the tree without a text beside it.

## Quality

- **Performance efficiency (capacity):** a list of 20,000 values builds fewer than 1,000 elements at a time (`JST-030`).
- **Interaction capability (accessibility):** 0 actions need a pointer (`JST-020`, `JST-062` to `JST-073`).
- **Reliability (fault tolerance):** 0 edits lead to a text that is no JSON (`JST-040`).

## Security and data

The text is untrusted input. *Denial of service:* `JST-004`, `JST-022`, `JST-030`, `JST-048`, `JST-056` and `JST-066` bound the work.
*Information disclosure:* faults, refusals and debug output hold nothing of the text (`JST-003`). *Tampering:* nothing changes without the
handler of the host (`JST-060`). Nothing in the text is run, opened or fetched.

**Data and class:** what the text holds; class set by the host. It is held in memory only, with the replaced parts of the last 100
edits until the state goes or shows another document. **Secrets, authentication, cryptography:** none.
