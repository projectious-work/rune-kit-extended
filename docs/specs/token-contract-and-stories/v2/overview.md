# token-contract-and-stories: overview (feature, v2)

Non-normative. Requirements (`TCS-NNN`) are in `requirements.md`; names, types and values in
`interfaces.toml`.

## Goal

A theme author can restyle every component from one documented set of design tokens and render every
story in their own gallery; a developer sees each story in light and dark (`RKE-012`, `RKE-013`,
`RKE-068`, `RKE-070`; `RKA-038`, `RKA-062` to `RKA-064`, `RKA-073`). New in v2: the series of a chart have colors of
their own, which can be told apart and do not look like a state.

## What this feature delivers

- Six token groups in `view.tokens`, each compiled with the feature that uses it. Each is a plain struct that
  implements Rune's `KitExt`: without a theme it derives its values from the host's `Kit`; a theme sets
  another value with `Kit::with_ext`.
- `docs/token-contract.md` and the fitness function `token-contract-complete`.
- The type `Story`, the list `stories()`, and one specimen story for each token group.

## Design notes

- **Values were measured, not chosen by eye.** On 2026-12-23, with Rune `24916ef18c1f`, `Kit::neutral` in light has
  only 3.83:1 for `text_faint` and 3.99:1 for `text_accent` on `bg_base`. Both are too weak for text, so no
  token with the role `text` derives from them. `text_accent` is strong enough for lines and shapes.
- **Borders of the `Kit` are decoration.** `border_muted`, `border_base` and `border_strong` have about 1.3:1 in
  light and 1.2:1 in dark. A token that carries meaning, such as an axis or the edge of pinned columns,
  derives from an icon color instead.
- **Why the series got colors of their own.** Until v1 they were the accent and the colors of warning, success,
  error and information. Measured on 2026-12-25 with Rune `6e57ad774e94`: green and red were 1.1 (light) and 1.2
  (dark) apart for people without green vision. A brown or red line also looked like a warning or an error.
- **How the new ones were found.** A search over hue, lightness and saturation kept 3:1 on the background and
  maximized the smallest distances, with the accent of `Kit::neutral` as the first color:

| Smallest distance | Light | Dark | Limit |
|---|---|---|---|
| any two series | 16.3 | 16.1 | 15 |
| any two series without red or green vision | 12.1 | 10.7 | 9 |
| a series and a state | 11.3 | 11.1 | 10 |

- **Components use these groups.** A later feature may add a field in a new version of this specification;
  removing or renaming one after E1 is a breaking change (`RKA-064`).

## Scope and non-goals

In scope: the token groups, their document and the stories. Not in scope:

- Components, and the colors of `view.render` (`plot-engine`).
- Themes. A theme with another accent sets `ChartTokens::series` itself, as `color-themes` does. The distances are
  promised for `Kit::neutral` only.
- The toolbar and the legend of charts (`core-charts`), and the colors of ramps, gain and loss.

## Success criteria

- Five series in one chart can be told apart in light and dark, also without red or green vision, by the measures of
  `series_distance`.
- A theme that sets its own series colors looks the same as before.

## Assumptions and dependencies

- `Kit::neutral` of the pinned Rune revision keeps its accent and its colors of states; a test notices a change.
- Dash patterns and marks still tell series apart as well (`RKA-040`).

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Four fixed colors for each appearance | colors of the `Kit`, as in v1 | the `Kit` has only the accent and colors of states |
| The first series follows the accent | five fixed colors | a chart with one series should fit the buttons and links around it |
| Five colors, then repeated with another shape | eight colors | more colors get too close to each other or to a state |
| Contrast is promised for `Kit::neutral` only | a warning by the library for weak themes | the contract states the needed contrast of each field |

## Risks

| Risk | Level | Response |
|---|---|---|
| A theme changes only the accent, and it comes close to one of the four fixed colors | low | shape or pattern still differs; the token contract tells theme authors to set all five |
| People without blue vision see teal and blue closer together | low | very rare; shape or pattern still differs |

## Open points

None.

## Release and rollback

Nobody has to do anything. Applications that kept the default colors see new ones from the second series on; the changelog
says so. Who wants the old ones sets `ChartTokens::series`. The change is taken back by restoring the derivation of v1.
