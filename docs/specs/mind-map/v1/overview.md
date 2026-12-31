# mind-map: overview (feature, v1)

Non-normative. Requirements (`MMP-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users see one topic and everything that hangs on it at a glance (F-136), in the look of the mind maps of TikZ.

## Scope and non-goals

1. **Model** (`model.drawing`): `Mindmap`, its arrangement and its drawing. Pure Rust.
2. **View:** none of its own. Zoom, selection, keys, words for screen readers and export come from the shared view of all
   drawings.

**Non-goals:** changing the map by hand, closing branches (`tree-diagram@v1` does), links between branches, pictures in
concepts, trees of species (`biological-notation@v1`).

## Success criteria

- A user names the main branches and what belongs to one of them within a few seconds.
- Names stay readable, and no two concepts touch, whatever the application hands over.

## Assumptions and dependencies

- The application holds the whole map in memory.
- `Picture` and `Sketch` of the shared drawings are there (F-129).

## Decisions and alternatives

- **Every branch keeps a wedge of its own.** Then the branches cannot touch, however uneven they are. Afterwards they
  move inwards until their real outlines are close. Forces between concepts would need chance and would move everything
  after a small change.
- **Full colors for concepts,** unlike other nodes. The bars grow out of the circles, so both need the same area. Pale
  areas with an outline would show a seam at each bar.
- **Two colors run into each other only at the middle,** as in the model. It shows that a branch belongs to the middle,
  although its color is another one. There is no other gradient.
- **The same size around one concept.** Else a long name would look like an important one.
- **`TreeItem` as input,** so that an application shows the same data as a tree diagram or as a mind map.

## Risks

| Risk | Level | Response |
|---|---|---|
| Very long words make large circles | medium | The application marks places to break with soft hyphens; names are cut at 60 characters |
| A large map is small on a phone | medium | The user zooms in; the parts are also read as a list by a screen reader |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `drawings`, which is off by default. An application that does not ask for it
sees no change. It is taken back by a release without it; no stored data depend on it.
