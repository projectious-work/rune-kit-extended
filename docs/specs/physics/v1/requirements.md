# physics: requirements (feature, v1)

Normative, *EARS* style. IDs `PHY-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Bodies

- **PHY-001** A dynamic body SHALL fall, collide and come to rest according to gravity, density, friction and bounce.
- **PHY-002** `d2` and `d3` SHALL offer the same names with two and three coordinates.
- **PHY-003** A zone SHALL report bodies that enter and leave it and SHALL NOT hinder them.
- **PHY-004** WHEN a body is removed, its contacts SHALL end in the next step. An unknown identity SHALL give
  `unknown_id`, one that is taken `duplicate_id`.

## Search and movement

- **PHY-010** A ray SHALL find the nearest body with place, distance and direction of its surface. A shape SHALL find
  all bodies that it touches.
- **PHY-011** A body moved by the host SHALL push dynamic bodies. A body marked as fast SHALL NOT pass through a wall
  within one step.

## Limits and repetition

- **PHY-020** Numbers that are not finite or larger than `MAX_NUMBER`, shapes without size and more than `MAX_BODIES`
  bodies SHALL be refused with a typed error, and the world SHALL stay as it was.
- **PHY-030** A run with physics SHALL repeat with the same fingerprint at every step.
- **PHY-031** Without the options, no part of the physics library SHALL be compiled.

## Quality

- **Reliability (faultlessness):** 0 steps differ in a replay (`PHY-030`).
- **Portability (installability):** 0 physics packages without the options (`PHY-031`).

## Security and data

Shapes and numbers can come from untrusted files. *Denial of service:* `PHY-020` bounds bodies and numbers. No secrets, no network, no files.
