# scene-tools: requirements (feature, v1)

Normative, *EARS* style. IDs `SCL-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Tools

- **SCL-001** The tool Move SHALL show an arrow for each direction on a chosen movable object. Dragging one SHALL
  follow the pointer along its direction only. If a direction points at the viewer, its arrow SHALL NOT move the
  object. The result SHALL be a proposal (`SCV-033`).
- **SCL-010** A section SHALL hide what lies on its other side, and that SHALL NOT be found by a press.
- **SCL-020** Two presses on surfaces SHALL give a measurement with its distance and its parts along the three
  directions. A third SHALL start again. The host SHALL be able to write the length.
- **SCL-021** With this tool, Enter on a chosen object SHALL take its middle as a place, in the scene and in the list,
  so that measuring needs no pointer. A middle that a section cuts away SHALL give no place.

## Files

- **SCL-030** The library SHALL read glTF 2.0 as text and in one piece: meshes of triangles, places, turns and sizes
  of nodes, and plain colors. It SHALL open no file and no address; it SHALL ask the host for named buffers.
- **SCL-031** A file that is cut off or changed SHALL give an error or a result, never a panic.
- **SCL-032** Bytes, nodes and triangles SHALL be counted as often as they are used and SHALL be bounded by
  `FileLimits`; text, names, nesting and the number of bodies SHALL have fixed limits. A list SHALL be measured before
  it is read.
- **SCL-033** A required extension SHALL be refused by name. A name above 64 characters or with others than ASCII letters,
  digits and `_` SHALL stay out of the error. An unknown kind of numbers SHALL be refused. What is left out SHALL be
  listed in `left_out`.

## Quality

- **Security (resistance):** 0 crashes in all cuts and in thousands of changed files (`SCL-031`).

## Security and data

Files are untrusted. *Denial of service:* `SCL-032`. *Information disclosure:* the file can name addresses; the library opens none, and the host decides what a name means (`SCL-030`). *Tampering:* `SCL-031`. Errors hold no content of the file except the name of an extension.
