# token-contract-and-stories: overview (feature, v1)

Non-normative. Requirements (`TCS-NNN`) are in `requirements.md`; names, types and values in
`interfaces.toml`.

## Goal

A theme author can restyle every component from one documented set of design tokens and render every
story in their own gallery; a developer sees each story in light and dark (`RKE-012`, `RKE-013`,
`RKE-068`, `RKE-070`; `RKA-038`, `RKA-062` to `RKA-064`, `RKA-073`).

## What this feature delivers

- Six token groups in `view.tokens`, each compiled with the feature that uses it. Each is a plain struct that
  implements Rune's `KitExt`: without a theme it derives its values from the host's `Kit`; a theme sets
  another value with `Kit::with_ext`.
- `docs/token-contract.md` and the fitness function `token-contract-complete`, which stops being skipped.
- The type `Story`, the list `stories()`, and one specimen story for each token group.

## Design notes

- **Values were measured, not chosen by eye.** On 2026-12-23, with Rune `24916ef18c1f`, `Kit::neutral` in light has
  only 3.83:1 for `text_faint` and 3.99:1 for `text_accent` on `bg_base`. Both are too weak for text, so no
  token with the role `text` derives from them. `text_accent` is strong enough for lines and shapes.
- **Borders of the `Kit` are decoration.** `border_muted`, `border_base` and `border_strong` have about 1.3:1 in
  light and 1.2:1 in dark. A token that carries meaning, such as an axis or the edge of pinned columns,
  derives from an icon color instead.
- **The order of the series** puts the two blues of the neutral palette first and last. The trial's paint
  roles (`rendering-trial@v2`) have them side by side; F-10 moves the plot engine to `ChartTokens`.
- **Components come later.** F-06, F-08, F-09, F-10 and F-11 use these groups. They may add a field in a new
  version of this specification; removing or renaming one after E1 is a breaking change (`RKA-064`).

## Out of scope

- Components, and moving `view.render` to `ChartTokens` and `PlanningTokens` (F-10).
- Themes. A theme is a crate of its own (`no-theme-dependency`).

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| T1 | Contrast is promised for `Kit::neutral` only. A theme with weak colors gets weak tokens. Should the library warn? | No; the contract states the needed contrast for each field |
| T2 | Five series colors, then they repeat with another shape or pattern. Enough? | Yes; the neutral palette has no more distinct strong colors |
