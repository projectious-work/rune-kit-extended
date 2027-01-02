# particles: requirements (feature, v1)

Normative, *EARS* style. IDs `SPK-NNN` are unique in this slug and never reused. Names, what they mean and
the reasons for a refusal are in `interfaces.toml`, which prevails for them.

## Movement

- **SPK-001** A particle SHALL move by its first speed, a steady pull and a drag, as the laws of motion say for the time since its
  start.
- **SPK-002** Directions SHALL lie within the cone of the emitter and fill it evenly.
- **SPK-003** Size and color SHALL change evenly from stop to stop over the life of a particle.

## Start and end

- **SPK-004** A flow SHALL give the same number of particles for a time, no matter into how many steps it is divided and how
  many other flows there are. They SHALL
  spread over the way and the time of each step.
- **SPK-005** The same seed and the same calls SHALL give the same particles.
- **SPK-006** There SHALL be at most `MAX_PARTICLES`; the oldest SHALL make room.
- **SPK-007** An emitter with numbers that make no sense SHALL be refused.

## Quality

- **Performance efficiency (time behavior):** 10,000 particles are placed in at most 2 ms in a release build (`SPK-001`).
  Measured in `docs/performance.md`.
- **Functional suitability (correctness):** the place differs from the sum of 100,000 small steps by less than 0.01 units (`SPK-001`).

## Security and data

Emitters are written by developers. *Denial of service:* `SPK-006` and `SPK-007` bound number and size. No secrets, no network, no files.
