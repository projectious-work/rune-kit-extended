# connection-states: overview (feature, v1)

Non-normative. Requirements (`CNS-NNN`) are in `requirements.md`; names and messages in `interfaces.toml`.

## Goal

Users see that they are offline, what is still being saved, which changes conflict and why an action is not
allowed (roadmap F-56). The host does the networking and the sign-in.

## Parts

Five controlled components in `view.patterns` (feature `patterns`): connection state, save state, conflicts,
permission notice and expired session. They hold no state, do no networking and read no clock.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| C1 | Is being offline an error (alert) or a state (status)? | Status: it is often expected, and the lost work shows in the save state |
| C2 | Should a conflict show the common earlier value too? | No in v1; mine and theirs only, as F-56 asks |
| C3 | Should the list of conflicts offer one decision for all of them? | No in v1: each decision is made knowingly |
| C4 | Should the save state list the pending changes by name? | No in v1: a count and a text of the host |
