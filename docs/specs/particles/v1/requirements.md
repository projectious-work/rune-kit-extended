# particles: requirements (feature, v1)

Normative, *EARS* style. IDs `PTC-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Movement

- **PTC-001** A particle SHALL move by its first speed, a steady pull and a drag, as the laws of motion say for the time since its
  start.
- **PTC-002** Directions SHALL lie within the cone of the emitter and fill it evenly.
- **PTC-003** Size and color SHALL change evenly from stop to stop over the life of a particle.

## Start and end

- **PTC-004** A flow SHALL give the same number of particles for a time, no matter into how many steps it is divided. They SHALL
  spread over the way and the time of each step.
- **PTC-005** The same seed and the same calls SHALL give the same particles.
- **PTC-006** There SHALL be at most `MAX_PARTICLES`; the oldest SHALL make room.
- **PTC-007** An emitter with numbers that make no sense SHALL be refused.

## Quality

- **Performance efficiency (time behavior):** 10,000 particles are placed in at most 2 ms in a release build (`PTC-001`).
- **Functional suitability (correctness):** the place differs from the sum of 100,000 small steps by less than 0.01 units (`PTC-001`).

## Security and data

Emitters are written by developers. *Denial of service:* `PTC-006` and `PTC-007` bound number and size. No secrets, no network, no files.
