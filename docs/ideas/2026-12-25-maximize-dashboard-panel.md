---
title: Maximize a dashboard panel
status: adopted
roadmap: F-60
recorded: 2026-12-25
source: The owner's decision on 2026-12-25 after an agent session read github.com/MarvKalani/k-lani-desktop, commit 7c97d60, to learn from it; no code was taken over
---

# Maximize a dashboard panel

## Problem or opportunity

A dashboard with several panels leaves little room for a wide grid or a detailed chart. Users can only drag dividers
and drag them back. The web desktop that was read fills the screen by a double click on a title bar.
`dashboard-layouts@v1` left this out as open question S4 and notes that Rune's `Dock` can maximize.

## Proposal

- A double click on the panel header, a button in it and a key maximize the panel; the same ways and Escape restore it.
- The layout itself does not change, so restoring gives back every divider as it was.
- Focus stays on the control that was used.

## Open questions

- Is the maximized panel part of the stored layout, or does a reload start with the normal view?
- Does Escape conflict with controls inside a panel that use it themselves?
