# geometry-figures: overview (feature, v1)

Non-normative. Requirements (`GMF-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Applications show figures of plane geometry, curves on the axes of a school book and diagrams of sets that look like
those of a good textbook (F-139).

## Scope and non-goals

1. **Model** (`model.drawing`): `Figure` with constructed points, lines, angles, lengths and braces; `SchoolAxes`;
   `Sets` for one to four sets.
2. **View**: `DrawingView`, which all drawings share. It gives zoom, selection, keys, a list and export.

**Non-goals:** moving points with the pointer, proofs, areas in proportion for more than two sets, more than four sets,
bodies in three dimensions.

## Comparison with the manual of TikZ

| Manual of PGF/TikZ 3.1.10 | Here |
|---|---|
| Unit circle and coordinates (sections 2.15, 2.16) | `FigurePoint::turned`, `foot`; `SchoolAxes` with a grid |
| Euclid: circles through points, crossings (section 4) | `FigurePoint::circles`, `on_circle`, `crossing` |
| Angles, markings, braces | `FigureMark::angle`, `equal`, `length`, `brace` |
| School book axes (section 82.3.3) | `SchoolAxes` |
| Circles that show through each other (section 23) | `Sets` |

The patterns were taken over, no code and no pictures.

## Success criteria

- An application shows a triangle with its angles and lengths without computing any place of a text.
- In all tested figures no text covers another one.

## Assumptions and dependencies

- The Cargo feature `drawings` and its pen exist (F-129).

## Decisions and alternatives

- **Points are constructed from earlier ones.** This rules out circles of points that depend on each other.
- **Signs instead of words** in the names of parts: ∠, ⊙, ∩ and \ are the same in every language.
- **Four ellipses for four sets.** Four circles cannot have all fifteen regions.
- **Proportion for two sets only.** Three circles can match three values and three shares only by chance; a picture that
  looks exact but is not misleads.

## Risks

| Risk | Level | Response |
|---|---|---|
| Very narrow angles leave no room for texts | low | The text covers as little as possible; a larger unit gives room |

## Open points

None.

## Release and rollback

All items are new and behind the Cargo feature `drawings`. It is taken back by a release without them; no stored data
depend on them.
