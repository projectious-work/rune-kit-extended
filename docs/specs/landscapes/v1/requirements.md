# landscapes: requirements (feature, v1)

Normative, *EARS* style. IDs `LND-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## The land

- **LND-001** A landscape SHALL have about as many trees as its plan names, up to `MAX_TREES`. Trees SHALL stand neither
  in the water nor on the path.
- **LND-002** The trees of each square of 128 metres SHALL follow each other in one list, so that a square is drawn at once.
- **LND-003** WHEN only the number of trees changes, the ground SHALL stay the same and SHALL NOT be computed anew. The
  same plan SHALL always grow the same landscape on the same kind of computer.
- **LND-004** The landscape SHALL tell the height of its ground at every place. Beyond its edge and for numbers that are
  not finite it SHALL give a finite number.

## The view

- **LND-010** WHEN a scene has a landscape and a camera with perspective, the view SHALL show ground, water, trees,
  smaller plants, grass, sky and clouds. Objects of the scene SHALL stand in it: they hide it and are hidden by it.
- **LND-011** WHEN the landscape is taken away, nothing of it SHALL stay. A scene without a landscape SHALL look as
  `scene-views@v1` and `lit-scenes@v1` say.
- **LND-012** Trees SHALL get simpler with their distance: three grades of their form, then pictures, then a closed cover
  of the wood. The change SHALL happen pixel by pixel and not at once.
- **LND-013** The sun SHALL cast shadows of trees, plants and hills. It SHALL light leaves from behind, and its light SHALL
  fall through gaps of the crowns as spots and beams.
- **LND-014** WHERE the detail draws fewer pixels than show, the others SHALL come from the pictures before.
- **LND-015** WHEN the camera gets from a bright into a dark place, the brightness SHALL follow within some seconds.

## Limits

- **LND-020** Weather and detail with numbers that are not finite or out of range, and plans with more than `MAX_TREES`
  trees SHALL be refused with a typed error, and the scene SHALL stay as it was.
- **LND-021** A landscape SHALL keep to `LSC-052` of `lit-scenes@v1`.
- **LND-022** The package SHALL make all forms, and all pictures for which the application gives no scan. It SHALL load no
  file and open no connection for them.
- **LND-023** WHEN an application grows a landscape with scans, the parts that they name SHALL look like them, with their
  depth near the camera. A scan whose side is not a power of two from 4 to `MAX_SCAN`, whose bytes do not fit its side
  or whose lengths are not finite or out of range SHALL be refused with a typed error.

## The page Forest

- **LND-030** The page `Forest` of `scene-gallery` SHALL offer a tour of seven places, a walk and a free flight, four times
  of the day, three grades of detail and 1, 4 or 10 million trees. WHILE a landscape grows, the page SHALL say so.
- **LND-035** The page SHALL use free scans of ground, stone and bark where `scene-gallery.sh` loaded them, and SHALL work
  without them. The script SHALL keep only files with the expected SHA-256 digest.
- **LND-031** WHEN a person starts the measurement, the page SHALL show each place for 1.5 seconds before it counts and
  then for 5 seconds, and SHALL then give for each: frames per second, the gap between frames and the time of the
  application that 95 of 100 frames keep, and the median time of the graphics card where the system tells it. It SHALL
  do so for the chosen detail at noon and in the morning, so that short and long shadows are measured in one run.
- **LND-034** WHEN an application asks for it, the stage SHALL tell how many milliseconds the graphics card worked on
  shadows, trees, smaller plants, grass, ground, light and the last steps, on average of the frames since then. WHERE
  the graphics card cannot tell it, there SHALL be no times. The measurement SHALL use this after the frames of a place
  were counted, because it costs time itself.
- **LND-033** WHILE the system does not draw the window, because another covers it, the measurement SHALL wait and say
  so. The place SHALL then start again, and frames that were not drawn SHALL NOT count.
- **LND-032** The result SHALL be copied as text together with the system, the size of the window, the detail and the
  number of trees.

## Security and data

Nothing is read from outside, stored or sent. What an application gives are numbers and pixels; `LND-020` and `LND-023`
refuse those that do not fit, and `MAX_TREES` bounds the memory for trees to 96 MB.

## Quality

- **LND-040** A landscape SHALL hold no more than 8 bytes for each tree, besides what it sorts of the at most 48
  blocks around the eye.
- **LND-041** Sorting near trees SHALL only save time: WHEN a tree is near and in the view, it SHALL show.
- **LND-042** Far trees that a hill or a dense wood hides MAY be left out. What is left out SHALL be hidden.

How many frames per second a landscape has to reach is not part of this version: it is measured with `LND-031` on the
reference desktop first.
