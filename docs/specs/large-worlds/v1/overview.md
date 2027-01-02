# large-worlds: overview (feature, v1)

Non-normative. Requirements (`LWD-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

People move through a world that is too large to be loaded at once, without waiting and without trembling pictures far from its middle (roadmap F-158).

## Scope and non-goals

The module `regions`: which parts of the ground to load, in which grade of detail and in which order; and an origin that moves along.

**Non-goals:** loading itself, file formats, threads, grades of detail of a single object, parts above each other such as storeys, drawing. Distant parts as blocks are in `distant-blocks`.

## Success criteria

- On the page Large world a person flies without an end, 12,000 km from zero, and sees no gap in the ground near them.
- No frame waits long. Measured without drawing on one processor core of a server at 45 metres a second: half of all frames below 0.1 ms, the longest 25 ms, which is the time to make one part. In a browser and on the reference desktop: measurement on the Mac, outstanding. A host that loads on another thread does not have this time.

## Assumptions and dependencies

- The host loads or makes a part in any way, on any thread.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Squares of one size, each with a grade | a tree of squares | easier to store and to make; 10,000 squares suffice for some kilometres |
| The library only says what to load | it loads by itself | files, network and threads belong to the host |
| The coarse form stays until the fine one is there | a fade or an empty place | nothing flickers, and it costs nothing |
| Zero moves along | numbers of 64 bits everywhere | the GPU and the physics compute with 32 bits |

## Risks

| Risk | Level | Response |
|---|---|---|
| The host loads too slowly for the speed | medium | `Viewer::heading` loads ahead, near parts come first, coarse ones remain |
| Parts that the rules need arrive at different times | medium | the documentation says that they belong into the step or into a command |

## Open points

None.

## Release and rollback

A new option `regions`, off by default; nothing existing changes. It is taken back by a release without it.
