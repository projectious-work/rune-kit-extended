# purposeful-motion: requirements (feature, v1)

Normative, *EARS* style. IDs `MOT-NNN` are unique in this slug and never reused. Names and values are in `interfaces.toml`, which prevails
for them.

- **MOT-001** The feature SHALL offer the movements of `movement` and no others. Each SHALL answer one question of the user, which is
  named there.
- **MOT-002** Durations and curves SHALL come from the group `MotionRoles` of `Design`, and distances from its spacing with the density. No movement SHALL
  last longer than the role `page`; a longer value of a theme SHALL be cut to it.
- **MOT-003** While reduced motion is asked for, nothing SHALL change its place or size step by step. A short fade MAY stay.
- **MOT-004** A movement SHALL NOT delay the use of a control: what appears SHALL accept input at once, and what leaves SHALL accept none.
- **MOT-005** When a movement is reversed before it ends, it SHALL continue from where it is.
- **MOT-006** No movement SHALL repeat by itself, and none SHALL run on the first frame of a window.
- **MOT-007** The movements SHALL hold no state, read no clock and change no key, role or name of the element that they are given.
- **MOT-008** What is folded SHALL be out of reach of pointer, keyboard and screen reader, from the moment it begins to close. The
  documentation of `unfold` SHALL say that the caller moves a focus that lies inside to the control that closes it.

## Quality

- **Interaction capability (inclusivity):** 0 steps of place or size under reduced motion (`MOT-003`).
- **Performance efficiency (time behaviour):** at most 0.4 s for each movement in the neutral look (`MOT-002`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** none; the functions take an element of the host and give it back. No threat of
the six kinds applies, because no data cross a boundary and nothing is kept.

**Data and class:** none. **Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
