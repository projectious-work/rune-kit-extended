# physics: requirements (feature, v2)

Normative, *EARS* style. IDs `PHY-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Bodies

- **PHY-001** A dynamic body SHALL fall, collide and come to rest according to gravity, density, friction and bounce.
- **PHY-002** `d2` and `d3` SHALL offer the same names with two and three coordinates.
- **PHY-003** A zone SHALL report bodies that enter and leave it and SHALL NOT hinder them.
- **PHY-004** WHEN a body is removed, its contacts SHALL end in the next step. An unknown identity SHALL give
  `unknown_id`, one that is taken `duplicate_id`.

- **PHY-005** Two bodies SHALL touch only where each is in a layer that the other meets.
- **PHY-006** A body SHALL have its own share of gravity, its own drag and its own spin. A push beside its centre SHALL
  turn it.
- **PHY-007** Bodies SHALL take hulls, meshes, heights, planes and groups of simple forms, in three dimensions also
  cylinders and cones. Bodies of one form SHALL share it.

## Search and movement

- **PHY-010** A ray SHALL find the nearest body with place, distance and direction of its surface. A shape SHALL find
  all bodies that it touches.
- **PHY-011** A body moved by the host SHALL push dynamic bodies. A body marked as fast SHALL NOT pass through a wall
  within one step.

- **PHY-012** A search SHALL choose by layers, SHALL leave out a named body, and SHALL find zones only when asked. A shape
  that is moved along a way SHALL find the first body that it meets.

## Joints

- **PHY-040** A joint SHALL hold two bodies as its kind says and SHALL leave only its own way free, within its limits. Limits
  of a hinge beyond half a turn to one side SHALL be refused.
- **PHY-041** A motor SHALL drive a hinge or a slider to a speed or a position, with no more than its strength. A motor
  that is off SHALL leave the joint free.
- **PHY-042** WHEN the force on a joint is larger than its strength, the joint SHALL break, and `broken` SHALL name it
  after that step.
- **PHY-043** WHEN a body is removed, its joints SHALL go with it. A joint of a body with itself SHALL be refused.

## Figures and vehicles

- **PHY-050** A figure SHALL go the way that the host asks for, SHALL stop at walls and SHALL slide along them.
- **PHY-051** A figure SHALL climb steps and slopes up to its limits and no others, and SHALL stay on ground that falls
  away up to `follow`.
- **PHY-052** A figure SHALL push bodies that move by themselves. Only a body that the host moves SHALL walk.
- **PHY-060** A vehicle SHALL stand on the springs of its wheels. Each wheel SHALL tell its place, its turn and whether
  it touches the ground.
- **PHY-061** A vehicle SHALL drive, steer and brake as its `Driving` says until the host says something else.

## Limits and repetition

- **PHY-020** Numbers that are not finite or larger than `MAX_NUMBER`, shapes without size and more than `MAX_BODIES`
  bodies SHALL be refused with a typed error, and the world SHALL stay as it was.
- **PHY-021** Forms without an area, with corners that are not there or beyond their limit, and parts of a group that are
  not simple and solid SHALL be refused with a typed error. A falling body SHALL need a form
  with an inside.
- **PHY-030** A run with physics SHALL repeat with the same fingerprint at every step.
- **PHY-031** Without the options, no part of the physics library SHALL be compiled.

- **PHY-032** A copy of a world SHALL go on like the original, to the bit.
- **PHY-033** With `physics-threads`, every number of threads SHALL give the same bits. Without this option the package
  SHALL start no thread.
- **PHY-034** Both dimensions SHALL count angles of hinges in the same way.
- **PHY-035** With `serde`, a stored world SHALL go on like the original, to the bit.
- **PHY-036** IF the version of a stored world is unknown, it holds more than a limit allows, or its bodies,
  joints and vehicles do not fit together, THEN reading SHALL fail with a reason. The documentation SHALL say that
  worlds are read only from a trusted source.

## Quality

- **Reliability (faultlessness):** 0 steps differ in a replay (`PHY-030`).
- **Performance efficiency (time behaviour):** a step of 1,000 falling bodies takes less than 8 ms on one core of the
  reference desktop (measured by the example `measure`).
- **Portability (installability):** 0 physics packages without the options (`PHY-031`).

## Security and data

Shapes and numbers can come from untrusted files. *Denial of service:* `PHY-020` and `PHY-021` bound bodies, forms and numbers. *Tampering:* a stored world holds the inner state of the solver, which cannot be checked completely; `PHY-036` finds what does not fit, and what comes from strangers is a recording instead (`HDS-024`). No secrets, no network, no files.
