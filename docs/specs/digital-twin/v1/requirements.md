# digital-twin: requirements (feature, v1)

Normative, *EARS* style. IDs `DTW-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Page

- **DTW-001** Scene, table and chart SHALL read snapshots of one simulation. The scene and the table SHALL show the
  state of the same reading.
- **DTW-002** WHEN the user chooses a machine in the scene, the table or the plan, all four views SHALL show it as
  chosen, through one `LinkContext`.
- **DTW-003** The user SHALL be able to pause, to change the speed, and to switch a machine off, on and repair it.
  What the user does to a machine SHALL be a recorded command of the simulation; pause and speed belong to its clock.
- **DTW-004** State SHALL be told by words in the table and in the list of the scene, not by color alone.
- **DTW-010** The page SHALL show in light and dark and at a width of 390 points, where one of table, chart and plan
  stands below the scene.

## Quality

- **Compatibility (interoperability):** 0 private items of the crate are used (`DTW-002`).

## Security and data

All data are made up. No network, no files.
