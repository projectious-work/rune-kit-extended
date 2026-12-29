# The checks learn the two new theme features

## In short

A command checks before each change that the library keeps its own rules. The library is about to get two optional parts: a
collection of color themes and the look of projectious.work. The checks have to know both, otherwise they reject them.

## What changes

| Topic | Before | After |
|---|---|---|
| Fixed color values | Only among the design values | Also in the collection of color themes, because it consists of them |
| Packages with a theme | None allowed | Only that of projectious.work, only if a developer turns it on |
| Parts of Rune for the gallery | Only those the library itself needs | Also those its gallery shows as examples; the library does not get bigger |
| A planned part without code | An error | Accepted until its first piece exists; then it has to be complete |

## What it looks like

It is a command for developers: it prints one line for each check and has no screen.

```text
ok module-layout
FAIL no-theme-dependency
  no-theme-dependency: the theme rune-theme-projectious depends on rune-kit-extended itself
check: 15 passed, 1 failed, 0 skipped
```

## What you decide

| Point | What it means |
|---|---|
| One theme package | The checks let in the package of projectious.work and no other. |
| No way back | A version of that theme that needs this library is rejected. The current development version still does, so the look of projectious.work can be merged only when the theme has a version without it. |
| Planned parts | Parts can be merged one by one and in any order. If somebody deletes a finished part completely, the checks take it for a planned one again; only a review notices that. |
| Fixed colors | In the collection of color themes no check looks for fixed color values any more. |
| Later architecture | When the architecture document gets a new approved version, the checks follow it without a new version of this contract. |
| Exact version of the theme | It is pinned by its commit. A version name was rejected, because it can be moved to other content. |
| A remaining risk | If the theme used this library under another name, only a review would notice it. |

## Promises

| Promise | Kept by |
|---|---|
| Whoever does not turn on a theme does not get its package. | `WSC-018` |
| Nothing half-built is accepted. | `WSC-028` |
| The version of the theme cannot change unnoticed. | `WSC-002` |

## The contract in prose

The checks read which parts the library has from its architecture document. This version reads the current one. If a part is
described there but not begun, the checks stay silent about it. As soon as a file or a switch for it exists, everything about it
has to be right.

The theme of projectious.work is a package of its own. The checks make sure that it is optional, that only its own switch turns it
on, that its version is pinned exactly, and that it does not need this library itself.

Two sentences of the earlier version were wrong and are corrected: one fixed the version number of the library at 0.0.0, the
other promised a choice of a build tool that one kind of computer does not have.
