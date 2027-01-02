# scene-speed: requirements (feature, v1)

Normative, *EARS* style. IDs `SPD-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## What stays between two pictures

- **SPD-001** WHEN objects of a 3D scene changed, a view SHALL make only these anew, and the picture SHALL equal that of
  a new scene with the same objects: over all pixels, red, green, blue and opacity differ by less than 0.01 of 255 steps on
  average.
- **SPD-002** WHILE only the camera of a 2D scene moves, a view SHALL use its triangles again. WHEN an object changed, it
  SHALL make only the triangles of that object and its neighbours in the order anew. The picture SHALL look like one
  that is made anew: figures stand at most 0.05 points beside their place there, also after a way of 300,000 units. In scenes
  with more than 20,000 corners of triangles, lines and round edges MAY be up to a quarter wider or narrower after a zoom.
- **SPD-003** `set_poses` SHALL move and turn neighbouring objects in the order of `objects()` without touching the
  others. On an error, or with more poses than objects, the scene SHALL stay as it was.
- **SPD-004** `set` with the same ids in the same order SHALL count as a change of these objects and not as a new scene.

## What does not show

- **SPD-010** A mesh with coarser levels SHALL be drawn with the coarsest one that is off by at most a quarter of a point
  of the view at the nearest place of its block. Balls, cylinders, cones, arrows and surfaces without holes SHALL have
  such levels.
- **SPD-011** `with_levels` SHALL refuse levels that do not go from the finest on, or that do not follow the same joints as the
  mesh. The reasons are in `interfaces.toml`.
- **SPD-012** Objects and points beside the view SHALL NOT reach the graphics card's list of work, apart from those in
  one block with something that shows.
- **SPD-013** Balls of a cloud with a radius below 0.4 points SHALL be drawn as fewer and larger ones that cover the same
  area. Larger ones SHALL all be drawn.

## Under the pointer

- **SPD-020** The object, place and part under the pointer SHALL be the same as by a look at every triangle and point. A ray
  along the side of a body meets it.

## Measuring

- **SPD-030** The example `scene-speed` SHALL play each scene without a window and print the times of the host, the view,
  the painter and the graphics card, each as the median, and the 95th percentile of processor and graphics card.
- **SPD-031** The example `gallery_speed` SHALL print the time of a frame of each page of the gallery.

## Quality

On the reference desktop, release build, 2400 x 1600 pixels, as the median of `scene-speed`:

- **Performance efficiency (time behaviour):** at most 1.5 ms of the processor for 100,000 objects in 2D or 3D while only
  the camera moves, and at most 4 ms while 10,000 objects move.
- **Performance efficiency (time behaviour):** at most 8.3 ms of the processor and of the graphics card each for 100,000
  cubes, for 10,000 balls and for 1,000,000 points, which is enough for a screen with 120 Hz.
- **Performance efficiency (resource utilization):** 0 paintings while nothing changes (`SCV-003`).

## Security and data

Numbers come from the host, also from untrusted files. *Denial of service:* the limits of `scene-views@v1` hold for
levels and poses too; the history of changes has a fixed length. No secrets, no network, no files.
