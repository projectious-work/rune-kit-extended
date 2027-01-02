# scene-light: requirements (feature, v1)

Normative, *EARS* style. IDs `SLT-NNN` are unique in this slug and never reused. Names, what they mean and
the reasons for a refusal are in `interfaces.toml`, which prevails for them.

## Light and shadow

- **SLT-001** WHERE nothing stands in the way, a lamp SHALL light everything within its radius and get weaker on the way, without
  an edge at its end.
- **SLT-002** A place SHALL be lit by a lamp exactly if no outline of a casting object lies between.
- **SLT-003** A lamp with a cone SHALL light only what lies within its angle.
- **SLT-010** An object that casts shadows SHALL be lit itself, and its shadow SHALL begin behind it. Of a map of tiles the
  first opaque cell on the way SHALL be lit. A lamp within an object SHALL shine out of it, and a lamp in an opaque cell out of
  all opaque cells that hang together with it.
- **SLT-011** An object that glows SHALL show its own color at any light. The line around a chosen object SHALL do so too.
- **SLT-016** Lamps that add up to more than white SHALL keep the relation of their colors.
- **SLT-017** A scene without `Lighting` SHALL look as if there were no lamps.

## Tiles and sparks

- **SLT-012** A tile SHALL show its picture mirrored or turned as its number says, with hard pixels and without a pixel of the
  picture beside it, at every zoom.
- **SLT-013** A spark SHALL be round with an edge from sharp to soft, or a part of a picture in its color. Sparks that add SHALL
  make what is below brighter and SHALL NOT become darker in the dark.
- **SLT-014** Maps, sparks and lamps that do not fit together or exceed the limits SHALL be refused.
- **SLT-015** People SHALL be able to choose a map where it has a tile. Sparks SHALL NOT be choosable.

## Example

- **SLT-030** `scene-gallery` SHALL show a playable scene with tiles, lamps, shadows and particles in light and dark and at a width
  of 390 points.
- **SLT-031** It SHALL be playable with keys alone, with the pointer or by touch alone, and with a gamepad alone. No sound SHALL
  play before someone switches it on.

## Quality

- **Performance efficiency (time behavior):** a scene with 2,000 visible tiles and 12 lamps is prepared in at most 4 ms in a
  release build (`SLT-002`, `SLT-012`). Measured in `docs/performance.md`.
- **Compatibility (co-existence):** with and without a graphics card the same checks pass (`SLT-010` to `SLT-013`).

## Security and data

Maps and pictures may come from files, so they are untrusted. *Denial of service:* `SLT-014` bounds them, and only what the view shows is drawn. No secrets, no network, no files.
