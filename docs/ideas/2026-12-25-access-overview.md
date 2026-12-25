---
title: Access overview
status: adopted
roadmap: F-63
recorded: 2026-12-25
source: The owner's decision on 2026-12-25 after an agent session read github.com/MarvKalani/k-lani-desktop, commit 7c97d60, to learn from it; no code was taken over
---

# Access overview

## Problem or opportunity

F-56 says whether the connection works and why an action is refused. It does not say what the application can reach. The
project that was read lists this in one place, with what each access allows and a button to end it.

## Proposal

- A list of the accesses that the host names: kind, name, what it allows, and whether it is active, remembered or missing.
- Each active access offers to end it; the host does that and reports the new state.
- A short form for a status bar shows the active accesses.
- A state is told by text and shape, never by color alone.

## Open questions

- Is this a new specification, or a new version of `connection-states`?
