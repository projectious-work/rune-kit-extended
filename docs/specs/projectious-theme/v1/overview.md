# projectious-theme: overview (feature, v1)

Informative. The requirements and the interface catalog are normative.

## Goal

A developer offers the projectious.work look as a choice, and the components of this library follow it like Rune's own.

## What this feature delivers

- A Cargo feature that is off by default, and a module with the `Kit` of the theme in Light, Navy Dark and Deep Dark.
- The brand's distances, text styles, levels, breakpoints and motion for `Design`, and its series colors for charts.
- Contrast tests and pictures of every story in the three appearances.

## Where it comes from

Until now `rune-theme-projectious` held this assignment behind its features `extended` and `charts` and depended on this
crate. The owner turned the direction round on 2026-12-25: the theme serves every Rune application and depends on Rune only.
The assignment moves here with its tests; the values stay in the theme.

## Evidence

A throwaway trial on 2026-12-25 built the module on the pinned Rune revision against a copy of the theme without its
dependency on this crate and with public values.

| Checked | Result |
|---|---|
| The assignment of the theme's features `extended` and `charts`, moved here | compiles; the only change is how a value is chosen for an appearance |
| Every page of the gallery, neutral and in the theme | builds without an error |
| Edges of controls on the page and on a card | 3.13 to 4.06 to 1 in the three appearances |
| Dependency tree without the feature | holds no theme |

Not measured in the trial: the pairs of `fixtures/contrast.toml` other than quiet text, native windows, browsers, and the
change of fonts while the application runs.

## Design notes

- **Order of releases.** First the theme without its dependency on this crate, then this feature. The other way round Cargo
  would find a circle.
- **`Appearance` of the theme may grow** (it is `non_exhaustive`), so the theme gives its values for an appearance and this
  module does not choose among them.
- **Fonts belong to the application** in Rune. A host registers those of the theme at start and changes the families with
  `Tx::set_font_families` when the user chooses another look.
- **Another brand** does the same outside of this crate, with the token contract.

## Decisions by the owner

| Date | Question | Decision |
|---|---|---|
| 2026-12-25 | On what may `rune-theme-projectious` depend? | on Rune only |
| 2026-12-25 | Where is it offered? | here, as one of the themes to choose from |
