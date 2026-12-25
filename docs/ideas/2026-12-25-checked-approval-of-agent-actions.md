---
title: Checked approval of agent actions
status: adopted
roadmap: F-62
recorded: 2026-12-25
source: The owner's decision on 2026-12-25 after an agent session read github.com/MarvKalani/k-lani-desktop, commit 7c97d60, to learn from it; no code was taken over
---

# Checked approval of agent actions

## Problem or opportunity

An approval is worth little when the text shown comes from the agent itself. In the project that was read, a check accepts
known kinds of action only, limits their number and size, and builds what is shown and run from the checked values.
F-55 has approval as one part of a much larger item without a target.

## Proposal

- The host declares the kinds of action with their fields and limits.
- A check without interface code turns a proposal into a list of actions, or refuses it with a reason.
- The view shows that checked list. The decision reports the same checked values, so what was read is what runs.
- The library runs nothing and talks to no AI service. F-55 uses this part later.

## Open questions

- Are actions approved one by one, or as a list with exceptions?
- Can the declaration share the field types of the forms (F-05)?
