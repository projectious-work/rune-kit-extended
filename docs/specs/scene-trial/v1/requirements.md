# scene-trial: requirements (feature, v1)

Normative, *EARS* style. IDs `SCT-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Measuring

- **SCT-001** The trial SHALL play these scenes: in 3D 1, 1,000 and 10,000 objects, 1,000 moving objects, a surface
  with about 1,000,000 triangles and 100,000 points; in 2D 10,000 objects and 1,000 moving objects.
- **SCT-002** Each scene SHALL play for 1 second before it counts and then for 5 seconds. The camera SHALL move, so
  that every frame is drawn anew.
- **SCT-003** A scene SHALL count as fast enough if 95 of 100 frames come within 1.5 intervals of the screen. A screen
  SHALL count as one with at least 60 and at most 120 frames for each second, one that is not known as 60.

## Result

- **SCT-004** The result SHALL name system, kind of build and size of the window, and for each scene frames for each
  second and the 95th percentile of the time between frames, of the application and, where known, of the graphics
  card. A build without optimization SHALL be named as not fit for a verdict.
- **SCT-005** The result SHALL leave the program only when the user copies it.
- **SCT-006** Results from the reference desktop and from one browser SHALL be stored in `docs/performance/` before
  `scene-views` is frozen.

## Quality

- **Performance efficiency (time behaviour):** the verdict of `SCT-003`; scenes that miss it get lower limits or a faster drawing.

## Security and data

The result names the operating system and no person, path or computer. No network, no files.
