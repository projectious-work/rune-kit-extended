# json-tree: overview (feature, v2)

Non-normative. Requirements (`JST-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read an answer of a server or a stored record without a second program (F-116), and change it where they read it (F-172).

## Scope and non-goals

1. **Model** (`model.viewers`): `JsonDocument`, a reader for *RFC 8259*; `JsonTree`, the rows that show; `JsonChange` and `JsonEdit`,
   a change as one replaced part of the text.
2. **View** (`view.viewers`): `JsonTreeView` with search, opening and copying, and with fields, a menu, keys and dragging for changes.

**Non-goals:** other formats, comparing two texts, queries, checks against a schema, several rows at once, pasting of entries, arranging the white space of a whole text, and
dragging with a finger, which scrolls.

## Success criteria

- A user names the price of the second line of the order in the gallery, and corrects it in the tree.
- A list of 20,000 values scrolls without building what is out of view (JJ5).
- The journeys run with the keyboard alone.

## Assumptions and dependencies

- Rune Kit draws the rows, the fields and the menu, and holds the clipboard.
- `SourceDraft::replace` of `edit-beside` takes a range of bytes and a text, which is what an edit gives.

## Decisions and alternatives

- **A reader of our own** instead of `serde_json`: numbers keep their text, the order and equal names stay, a fault has its
  place, and the flat list needs no call per level.
- **The text stays in memory** and the values point into it, so that nothing is copied until it shows.
- **An edit is a replaced part of the text**, not a changed tree that is written anew. So the white space and the writing of every other
  value stay, and a source text beside the tree needs no translation and has one history.
- **The view proposes, the host applies.** The same as in the plans and the network. A host without a text of its own calls
  `JsonTreeState::take` and is done.
- **Fields in the row** instead of a form at the side: the eye stays where the value is. Only texts with several lines need a dialog.
- **Equal names are kept when read and refused when written**, because most programs read only one of them.
- **A list that holds something does not become a text.** The other way would throw entries away by one press in a menu.
- **No question before removing**, because undo is there.

## Risks

| Risk | Level | Response |
|---|---|---|
| A text of a stranger exhausts memory | medium | Limits on bytes, values and depth, before anything shows and after each edit |
| An edit damages another part of the text | low | One range per edit, and the result is read again before it is given |
| A press meant for reading changes something | low | Changes need two presses, a key or the menu, and can be undone |

## Open points

None.

## Release and rollback

Everything is additive and stands behind the feature `viewers`, which is off by default. A tree without the new handler is as before. It is
taken back by a release without it; no stored data depend on it.
