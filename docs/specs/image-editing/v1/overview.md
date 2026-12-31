# image-editing: overview (feature, v1)

Non-normative. Requirements (`IME-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users prepare a photo or a screenshot before they send it on (F-111).

## Scope and non-goals

1. **Model** (`model.viewers`): `RasterImage` and `ImageEdits`, which turns, cuts and draws the marks without a window.
2. **View** (`view.viewers`): `ImageEditor` with tools, undo and the choice of marks.

**Non-goals:** texts on images, filters, layers, reading and writing image formats, changing the size.

## Success criteria

- A user cuts the house in the gallery and covers its door, and the saved image shows both.

## Assumptions and dependencies

- The host decodes and encodes image files.

## Decisions and alternatives

- **Edits as a value** instead of a changed image: undo is cheap, the full image is worked on once, and the user can go on
  later.
- **Our own drawing of lines** into the pixels instead of a picture of the window: the result has the full size and is the
  same on every platform.
- **A cover fills with one color**; a blur can be undone in part, so the editor offers none.

## Risks

| Risk | Level | Response |
|---|---|---|
| A user takes a drawn box for a cover | medium | The cover is a tool of its own, and its color fills the box |
| Large images need much memory | medium | A limit, and the editor works on a small copy |

## Open points

None.

## Release and rollback

Everything is additive and stands behind the feature `viewers`, which is off by default. It is taken back by a release
without it; no stored data depend on it.
