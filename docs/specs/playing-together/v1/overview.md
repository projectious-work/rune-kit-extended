# playing-together: overview (feature, v1)

Non-normative. Requirements (`PLT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Several people take part in one simulation over a network, and each sees their own actions at once (roadmap F-158).

## Scope and non-goals

The module `together`: a server that decides, clients that compute ahead, and a feed that sends each player only what is near.

**Non-goals:** the connection itself, accounts and sign-in, finding other players, speech, a server program ready to run, play without a server.

## Success criteria

- Two players play on the page Together over a line that loses a quarter of its messages.
- The same busy world has the same digest on Linux (x86-64) and in WebAssembly. Measured: `df4317deebca08f2` on both. On Apple Silicon: measurement on the Mac, outstanding.

## Assumptions and dependencies

- The model of `headless-simulation` repeats to the bit on all computers that take part.
- The host encrypts, and knows who a player is, before it lets them join.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| The server decides | players among themselves (lockstep, rollback without a server) | one bad line would stop everybody, and nobody could stop a cheat |
| Send commands, compute the same steps | send all places each step | few bytes even with thousands of bodies, and the physics stays complete at each player |
| A feed of what is near, beside it | one way for everything | worlds too large for each player need it, small ones do not |
| No network in the library | WebSocket or WebRTC built in | each host has its own; the package stays free of them |

## Risks

| Risk | Level | Response |
|---|---|---|
| A platform computes differently | medium | the digest of each message finds it, the whole state is sent again, `Status` shows it; to be measured on Apple Silicon |
| Each player knows the whole state and could show what should be hidden | medium | it is named; the feed sends only what a player may see |

## Open points

None. The digest on Apple Silicon is a goal whose measurement is outstanding; if it differs, players on such computers cannot take part, and a new version says so.

## Release and rollback

A new option `together`, off by default; nothing existing changes. It is taken back by a release without it.
