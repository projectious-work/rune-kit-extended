# media-views: overview (feature, v1)

Non-normative. Requirements (`MVW-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users look through the images of an object and see what changed between two of them (F-116).

## Scope and non-goals

1. **View** (`view.viewers`): `Carousel` and `ImageCompare` on `MediaItem`.

**Non-goals:** video, zooming into an image (Rune Kit has a media viewer), automatic progress, loading of images.

## Success criteria

- A user finds the third image and names a difference between the two fronts in the gallery.

## Assumptions and dependencies

- The host decodes images into Rune's `Pixels`.

## Decisions and alternatives

- **Images as `Pixels` of the host** instead of paths: the library reads no files.
- **One shape for both images** of a comparison, because a line over two shapes would compare places that do not belong
  together.

## Risks

| Risk | Level | Response |
|---|---|---|
| An application gives images without a useful description | medium | The description is a parameter of `MediaItem::new`, not an option |

## Open points

None.

## Release and rollback

Everything is additive and stands behind the feature `viewers`, which is off by default. It is taken back by a release
without it; no stored data depend on it.
