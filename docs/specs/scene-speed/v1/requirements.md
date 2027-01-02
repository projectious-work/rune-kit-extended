# scene-speed: requirements (feature, v1)

Normative, *EARS* style. IDs `SPD-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## What stays between two pictures

- **SPD-001** WHEN objects of a 3D scene changed, the picture SHALL equal that of a new scene with the same objects: the
  differences of all color values, on the scale from 0 to 255, are below 0.01 on average. WHERE only place, turn, size,
  color, opacity between 0 and 1 or the joints of a posture changed, a view SHALL make only these objects anew, and with an
  object in a posture all others in a posture. It MAY make all anew after a change of shape, material or mirroring, when an
  object becomes solid, see-through or hidden or gets or loses a posture, after more than 2,048 changes since the last
  picture, after other colors of the theme, and when objects have moved far apart.
- **SPD-002** WHEN a 2D scene or its camera changed, the picture SHALL equal one that is made anew, also after a way of
  300,000 units: at most 1 of 200 pixels differs by more than 5 of 255 steps. WHILE the camera moves without a zoom, a
  view SHALL use its triangles again as far as they were made, which is the view and after a first move half a view around
  it. WHEN objects changed in their layer, it SHALL make only these and up to 255 neighbours each in the order anew. It MAY
  make all anew after a way of 50,000 points, after a change of a layer, after more than 2,048 changes since the last
  picture, after other colors of the theme, when the selection changes while more than 256 objects are selected, and after
  each zoom while the triangles in and near the view have fewer than 20,000 corners, each counted once. With more corners it
  SHALL use its triangles for zooms by a factor of 0.8 to 1.25; lines and round edges MAY then be up to a quarter wider or
  narrower, and the limit for pixels does not count until the next larger zoom.
- **SPD-003** `set_poses` SHALL move and turn neighbouring objects in the order of `objects()` without touching the
  others. On an error, or with more poses than objects, the scene SHALL stay as it was.
- **SPD-004** `set` with the same ids in the same order SHALL count as a change of these objects and not as a new scene,
  in 2D if their layers stay the same too, in 3D under the conditions of `SPD-001`.

## What does not show

- **SPD-010** A mesh with coarser levels SHALL be drawn with the coarsest one that is off by at most a quarter of a point
  of the view at the nearest place of its block. Balls, cylinders, cones and arrows SHALL have such levels, and so SHALL
  surfaces without holes from 2,048 corners on that have more than 4 rows and more than 4 columns.
- **SPD-011** `with_levels` SHALL refuse levels that do not go from the finest on, or that do not follow the same joints as the
  mesh. The reasons are in `interfaces.toml`.
- **SPD-012** Objects and points beside the view SHALL NOT reach the graphics card's list of work, apart from those in
  one block with something that shows.
- **SPD-013** Balls of a cloud with a radius below 0.4 points SHALL be drawn as fewer and larger ones. Together these SHALL
  cover at most the same area and more than half of it. Larger balls SHALL all be drawn.

## Under the pointer

- **SPD-020** The object, place and part under the pointer SHALL be the same as by a look at every triangle and point. At
  the same distance the first object in `objects()` counts, and within a mesh the first triangle. A ray along the side of
  a body that is not turned SHALL meet it.

## Measuring

- **SPD-030** The example `scene-speed` SHALL play each scene without a window and print the times of the host, the view,
  the painter and the graphics card, each as the median, and the 95th percentile of processor and graphics card.
- **SPD-031** The example `gallery_speed` SHALL print the time of a frame of each example of the gallery, and of each page
  that has none.

## Quality

On the reference desktop, release build, 2400 x 1600 pixels, as the median of `scene-speed`. These are goals; the measuring on the Mac is open
(`overview.md`):

- **Performance efficiency (time behaviour):** at most 1.5 ms of the processor for 100,000 objects in 2D or 3D while only
  the camera moves, and at most 4 ms while 10,000 objects move.
- **Performance efficiency (time behaviour):** at most 8.3 ms of the processor and of the graphics card each for 100,000
  cubes, for 10,000 balls and for 1,000,000 points, which is enough for a screen with 120 Hz.
- **Performance efficiency (resource utilization):** 0 paintings while nothing changes (`SCV-003`).

## Security and data

Numbers come from the host, also from untrusted files. *Denial of service:* the limits of `scene-views@v1` hold for
levels and poses too; the history of changes has a fixed length. No secrets, no network, no files.
