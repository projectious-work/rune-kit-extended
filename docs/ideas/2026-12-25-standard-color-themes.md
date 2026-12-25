---
title: Standard color themes
status: adopted
roadmap: F-59
recorded: 2026-12-25
source: The owner's request on 2026-12-25; themes read from projectious-work/aibox, branch lts/v0, commit 2bc1399; tried in an agent session
---

# Standard color themes

## Problem or opportunity

The library has one look without a theme: Rune's neutral light and dark. The owner wants the color themes of
aibox v0, such as Tokyo Night and Catppuccin, as standard themes that a host or user can choose, in v0.3.0.
The projectious theme stays in `rune-theme-projectious`.

### What aibox has

One file, `cli/assets/aibox-theme-corrections.toml`, holds 82 variants in 37 families. Without the six
projectious variants, **76 variants in 36 families** remain: 53 dark, 23 light. 19 families have both
appearances, 16 only dark, 1 only light. (aibox 0.26.5 spoke of 61 themes; more were added later.)

Each variant has ten colors: background, text, quiet text, accent, green, red, yellow, orange, cyan and
magenta, plus derived ones such as selection. aibox has already corrected them for contrast on the background.

### What a trial showed

A throwaway mapping on `930d971` built a `Kit` for all 76 with Rune's `Kit::from_palette_focus`, set the status
colors and `ChartTokens` from the theme, and checked the rules of `token-contract-and-stories@v1` plus status texts
and button labels. This is calculation, and six themes were looked at on two gallery pages.

| Finding | Number | Consequence |
|---|---|---|
| Colors taken over unchanged miss a contrast rule | 67 of 76 themes | the aibox colors are measured on the background only, not on raised surfaces and tints |
| The same after lifting colors with `legible_on_all` and limiting tints | 0 of 76 | the mapping can be one function; no theme needs values by hand for contrast |
| Two of the five series colors are equal | 18 of 76 | needs a rule for the series, see below |

## Proposal

1. **Data and one mapping.** A table with the ten colors of each theme, and one function that makes the `Kit`
   and the token groups. No theme has code of its own. The values are copied once, with the aibox commit noted.
2. **Colors only.** Spacing, type, shape and density come from the design layer (draft `DSL-019`,
   `design-layer@v3`), so a theme sets no `Design` fields but those derived from its colors.
3. **Optional.** A Cargo feature `themes`, off by default. Neutral stays the default look.
4. **Choice.** A list with identity, name, family and appearance. A host picks one theme, or one for light and one
   for dark, and follows the system. The gallery gets a searchable picker with color samples, grouped by family. The
   library stores no choice; the host does (`RKE-009`).
5. **Series colors.** Take accent, orange, green, magenta and cyan; replace a color that is too close to an earlier
   one by another of the theme or by a lightness step. Gray and phosphor themes keep to shape and pattern
   (`RKA-040`).
6. **Checks.** Every theme is tested against the contrast rules, and a picture of the stories is made for each.

### Specifications to change

- `RKE-008` forbids brand names and brand color values in library code. Names such as GitHub, Slack, VS Code,
  Borland and Norton are brands. A new concept version has to allow third-party color themes behind the feature, and
  keep the ban for defaults and for the projectious brand.
- `RKE-055` and `RKA-074` forbid a dependency on a theme. They can stay: the themes are a module, not a dependency.
  Their wording should say so.
- The architecture gets the feature and module; the gallery specification gets the picker. A new feature
  specification describes the themes.

Alternatives: a second crate in this repository keeps `RKE-008` for the main crate, but the gallery could not show the
themes without changing `RKE-055`. A repository of its own changes no specification, but the themes are then not
part of this library.

### Licenses

- The licenses of the published editor themes are mostly MIT, Apache-2.0 for Material and for `tokyonight.nvim`
  (source: the notice of `tm-themes`, and the repositories). The library should ship a notice file with
  source, copyright and license per family. aibox has no such file.
- **Aurora X is GPL-3.0**, and the aibox entry shares only the background with it; the rest are colors of
  VS Code Dark+. Recommendation: leave it out, which makes 75.
- The names say where the colors come from. The notice should state that there is no connection to the owners.
- This is a reading of the license files, not legal advice.

### To check before the values are taken

aibox itself marks five entries as doubtful: Aurora X, Dracula Soft, Min Dark, Min Light and Red. The four that
remain have to be compared with their sources.

## Decisions by the owner

- 2026-12-25: the themes live in this crate, behind an optional feature.
- 2026-12-25: Aurora X is left out, which leaves 75 themes.

## Open questions

None.
