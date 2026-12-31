# tree-diagram: overview (feature, v2)

Non-normative. Requirements (`TRD-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users open and close a hierarchy, such as an organization chart (F-102). In this version an application can also let
them change it (F-151); `graph-editing@v1` says how.


## Scope and non-goals

1. **Model** (`model.graph`): `Tree` and its arrangement. Pure Rust.
2. **View** (`view.graph`): `TreeDiagramView` with cards of the library or of the application.

**Non-goals:** several parents for one entry, loading levels only when they are
opened, a table with levels (F-82).

## Success criteria

- A user finds out who works for a certain person, without a hint.
- Every action works with the keyboard alone.

## Assumptions and dependencies

- The application holds the whole hierarchy in memory.
- Zoom and pan work as in `diagram-view@v2`.

## Decisions and alternatives

- **Cards of one size:** it keeps the levels in lines and the arrangement simple. The application sets the size.
- **The pressed card stays in place:** otherwise the user has to look for it after each step.
- **Space opens and closes, Enter goes to the entry:** so both actions have a key of their own.

## Risks

| Risk | Level | Response |
|---|---|---|
| A wide level does not fit on a phone | medium | The direction to the right needs less width; the picture can be moved, and the first look is large enough to read |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `node-editor`, which is off by default. An application that does not ask
for it sees no change. It is taken back by a release without it; no stored data depend on it.
