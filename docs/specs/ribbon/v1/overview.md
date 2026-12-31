# ribbon: overview (feature, v1)

Non-normative. Requirements (`RIB-NNN`) are in `requirements.md`; names and formats in `interfaces.toml`.

## Goal

Users reach many commands with one press, in a window of any width (roadmap F-110).

## Scope and non-goals

Tabs with named groups of commands that get smaller when room is short, in `view.workbench` (feature `workbench`).

**Non-goals:** lists of pictures inside a group, letters shown on the commands while a key is held, and users who arrange the commands
themselves.

## Design notes

- **The ribbon measures before it decides.** It draws every group once in each stage where nobody sees it, all of them at the same time,
  and stores the widths. A width counts only for the content that it was measured with.
- **On a phone it is a toolbar.** Tabs with a panel of three lines would take half of the window. The line and its menu are the
  `FoldedToolbar` of `narrow-layouts`, so both fold in the same way.
- **The host keeps the switches.** A command changes the document, and the ribbon shows what the document says.

## Success criteria

- A host adds a tab with four groups with fewer than 40 lines; the page `ribbon` of the gallery is the measure.

## Assumptions and dependencies

- `narrow-layouts@v1` gives `FoldedToolbar`, `ToolItem` and `ToolChoice`.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| The host ranks its groups | the last group always goes first | the most used group is often not the first one |
| Large commands keep a text when they get small | signs only | the text says what the group is about |
| Every group of a rank gets small before one is a button | one group after the other | more commands stay in reach with one press |

## Risks

| Risk | Level | Response |
|---|---|---|
| Two groups change back and forth at one width | low | a group never gets larger while its content and the room stay the same |
| An application puts everything into one group | medium | the panel can be scrolled if even buttons do not fit |

## Open points

None.

## Release and rollback

The feature only adds. It is taken back by a release without it.
