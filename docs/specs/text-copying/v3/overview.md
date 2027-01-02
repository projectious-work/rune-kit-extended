# text-copying: overview (feature, v3)

Non-normative. Requirements (`TXC-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

What a user reads they can select and copy, as on a web page (F-153). In Rune a text can be selected only if its view says so, and
most of ours did not. A formula is drawn as curves, so nothing of it could be copied at all.

## Scope and non-goals

1. **Formulas:** of their own, within a text, in documents and in algorithms.
2. **Algorithms:** all lines at once, each with its depth.
3. **Comments:** what somebody wrote.
4. **Color:** what is selected stands out, in these views and in those that could be copied before without showing it: answers of the
   assistant, log entries, and pages without a picture.
5. **Other views:** what the application or other people say in approvals, accesses, conflicts, banners, panels for states, the inspector,
   the version history, blocks of documents, failures of a table, reports of delivery charts, notices and activities. Most of them
   were released with v0.2.1.
6. **Everything else to read:** charts, maps, drawings, chord sheets, chemistry, sequences, trees, chess games, tables, lists and cards.
7. **Gallery:** all pages, also those with Rune's own components.

**Non-goals:** names on buttons, tabs, menus and other controls; objects on the free canvas, where a drag moves them and a double click
opens them; what Rune's own components draw and do not let us select, such as the names of fields and Mermaid diagrams.

## Success criteria

- A triple click and a copy on any formula of the gallery give its source.
- Every text on every page of the gallery can be copied, except the non-goals.

## Assumptions and dependencies

- Selecting, the keys, the menu for a finger and the clipboard come from Rune.
- Formulas come from `math-typesetting`, algorithms from `algorithms`, comments from `comments`.

## Decisions and alternatives

- **A formula is copied as its source.** That text can be put into LaTeX, Markdown or this library again. The alternative, readable
  signs such as `E = mc²`, has no form for a fraction or a matrix. A formula within a text keeps its dollar signs; one of its own is
  copied without them, except in a document, where the text around it is copied too.
- **A copy has the whole text.** A name that is drawn shorter, because it would be too much work or too wide, is copied whole.
- **A formula is one sign.** Half a fraction has no source that can be read.
- **Each view says it, not the window.** Rune can make every text of a window selectable at once. Then a drag on a button or a card
  would select words where it should move something.

- **An algorithm is copied as it reads.** Its keywords may be in German and the commands around them are gone, so a dollar sign in its
  words stays a dollar sign.

- **An approval is copied as it is shown.** Signs that cannot be seen are written out there, so that a copy holds nothing that the user
  did not read.

## Risks

| Risk | Level | Response |
|---|---|---|
| A drag selects words instead of moving the view | low | Rune lets a drag that moves something go first; the tests of the views cover it |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without it.
