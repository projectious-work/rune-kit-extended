---
title: Version history
status: adopted
roadmap: F-64
recorded: 2026-12-25
source: The owner's decision on 2026-12-25 after an agent session read github.com/MarvKalani/k-lani-desktop, commit 7c97d60, to learn from it; no code was taken over
---

# Version history

## Problem or opportunity

Undo ends with the session, and the library has no view for earlier states. The project that was read keeps versions of
files, with notes, comparison and restoring.

## Proposal

- A list of the versions that the host supplies, with time, author and note.
- A comparison with the present version: by line for text, by field for records.
- Restoring asks first and reports the choice. The host stores versions and keeps the present one before it restores.

## Open questions

- Is comparison by line enough for Markdown, or is it needed by word?
- Can the comparison of values from the conflict view of F-56 be used again?
