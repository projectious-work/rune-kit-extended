# json-tree: overview (feature, v1)

Non-normative. Requirements (`JST-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read an answer of a server or a stored record without a second program (F-116).

## Scope and non-goals

1. **Model** (`model.viewers`): `JsonDocument`, a reader for *RFC 8259*, and `JsonTree`, the rows that show.
2. **View** (`view.viewers`): `JsonTreeView` with search, opening and copying.

**Non-goals:** editing, other formats, comparing two texts, queries.

## Success criteria

- A user names the price of the second line of the order in the gallery.
- A list of 20,000 values scrolls without building what is out of view (JJ5).

## Assumptions and dependencies

- Rune Kit draws the rows and holds the clipboard.

## Decisions and alternatives

- **A reader of our own** instead of `serde_json`: numbers keep their text, the order and equal names stay, a fault has its
  place, and the flat list needs no call per level.
- **The text stays in memory** and the values point into it, so that nothing is copied until it shows.

## Risks

| Risk | Level | Response |
|---|---|---|
| A text of a stranger exhausts memory | medium | Limits on bytes, values and depth before anything shows |

## Open points

None.

## Release and rollback

Everything is additive and stands behind the feature `viewers`, which is off by default. It is taken back by a release
without it; no stored data depend on it.
