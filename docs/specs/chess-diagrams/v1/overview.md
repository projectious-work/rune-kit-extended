# chess-diagrams: overview (feature, v1)

Non-normative. Requirements (`CHD-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read positions and games of chess as the *LaTeX* packages `xskak` and `chessboard` set them, and go through them (F-132).

## Scope and non-goals

1. **Model** (`model.chess`): positions and *FEN*, the rules, moves in short notation, games with side lines and *PGN*.
2. **View** (`view.chess`): the diagram, the board to play on, the moves, and all of it together.

**Non-goals:** an engine that rates moves, clocks that run, shuffled first rows (*Chess960*) and other variants, moves without a move
(*null moves*), fairy pieces, databases of openings.

## Success criteria

- A user finds the move with which the queen is given in the game of the gallery, and sees its position (CJ1).
- The counts of all positions after some moves agree with the published ones for six positions (`CHD-010`).
- A game of 4,000 moves scrolls without building what is out of view (`CHD-041`).

## Assumptions and dependencies

- *Rune* draws paths and lays out text with elements between its letters.
- The host brings the text of a game; it also answers for the rights in its comments.

## Decisions and alternatives

- **Rules of our own** instead of a crate: the best known one, `shakmaty`, stands under *GPL-3.0*, which this library cannot take. The
  published counts prove the rules.
- **Pieces of our own** instead of a font or a known set: the usual sets stand under licenses that ask for their name in every
  application, and nothing may be copied from the *LaTeX* fonts. They are paths, so an export as *SVG* or *PDF* stays sharp.
- **Bright squares in dark themes, too.** Black pieces need a contrast of 4.5 to 1 to the squares, as on a real board.
- **Figures in the text** by default, letters on demand: they need no language.
- **One stop of the Tab key** for the board and one for the moves, because 64 squares or 80 moves would be a long way.
- **Moves as links in running text.** They are smaller than a button; the buttons below lead to the same places in full size.

## Risks

| Risk | Level | Response |
|---|---|---|
| A text of a stranger exhausts memory or the stack | medium | Limits on bytes, games, moves and depth; no call for each level (`CHD-023`) |
| The rules have a gap in a rare position | low | Counts of six positions made for such cases (`CHD-010`) |

## Open points

None.

## Release and rollback

Everything is additive and stands behind the feature `chess`, which is off by default. It is taken back by a release without it; no
stored data depend on it.
