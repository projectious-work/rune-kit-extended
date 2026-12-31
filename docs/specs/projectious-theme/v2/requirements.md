# projectious-theme: requirements (feature, v2)

Normative, *EARS* style. IDs `PTH-NNN` are unique in this slug and never reused. Names and assignments are in
`interfaces.toml`, which prevails for them. **The theme** means the package `rune-theme-projectious` in the version of
`dependency`; **appearance** one of its appearances Light, Navy Dark and Deep Dark.

## Module and dependency

- **PTH-001** Where the feature `theme-projectious` is enabled, the module of `module` SHALL provide the items of `item`.
- **PTH-002** Where the feature is not enabled, the dependency tree of a host SHALL NOT contain the theme because of this
  crate, and the crate SHALL contain no item of the module.
- **PTH-003** With the feature, the dependency tree SHALL contain one `rune`, one `rune-kit`, one `rune-kit-extended` and
  one theme.
- **PTH-004** The module SHALL hold no color, distance, text size or duration as a literal. It SHALL take each from the theme
  or from the neutral derivation of the token group.

## Values

- **PTH-005** `kit` SHALL give the `Kit` of the theme for the choice and environment, with the token groups that
  `groups` calls assigned attached and its surfaces as `surfaces` says. Every other field of the `Kit` SHALL equal that of the
  theme's own `Kit`. Where another requirement derives a group, it derives it from the `Kit` with these surfaces.
- **PTH-017** The surfaces SHALL stand in this order: the ground of the window on `c.page`, cards, tables and fields on `c.bg_base`,
  headers, totals and other quiet bands on `c.layer_01` and `c.layer_02`. In Light no band SHALL be lighter than the card
  that it is on.
- **PTH-018** Where tables are enabled, `GridTokens` and `GridFormatTokens` SHALL have the values that `grid` assigns, so that a
  selection and the bars of values do not have the color family of an error.
- **PTH-006** `Design` SHALL have the values that `design` assigns. Every other field SHALL equal `Design::derive` of the
  theme's `Kit`.
- **PTH-007** Where charts or plans are enabled, `ChartTokens` SHALL have the values that `chart` assigns. Every other field
  SHALL equal `ChartTokens::derive` of the theme's `Kit`.
- **PTH-016** Where plans are enabled, `PlanningTokens` SHALL have the values that `planning` assigns, so that non-working days
  are never lighter than working days in Light, and the bars of ordinary work do not have the color family of critical work.
  Every other field SHALL equal `PlanningTokens::derive` of the theme's `Kit`.
- **PTH-008** Every token group of this library SHALL stand in `groups`, as assigned or as derived. The assigned ones SHALL be
  attached to the `Kit`, the derived ones SHALL NOT. A token group that is missing there SHALL fail a test, so that nothing
  that this library adds to the theming of Rune is left without a decision for this theme.
- **PTH-009** While increased contrast is requested, the assigned groups SHALL be derived from the theme's `Kit` with increased
  contrast, and the assigned fields SHALL keep the values of the brand, except shadows, which SHALL be those of that `Kit`.
- **PTH-010** `kit_theme` SHALL give a `KitTheme` whose `Kit` equals that of `kit` for each environment.
- **PTH-011** The library SHALL NOT keep which appearance is chosen, and SHALL NOT register fonts itself. The host does both.

## Contrast

- **PTH-012** In each appearance, with and without increased contrast, each pair of `fixtures/contrast.toml` SHALL reach
  its minimum, except those of `deviation`.

## Tests and documentation

- **PTH-013** Tests SHALL check `PTH-005` to `PTH-010`, `PTH-012` and `PTH-016` to `PTH-018` for each appearance, without a window. The expected
  values SHALL be read from the theme, not copied.
- **PTH-014** A test SHALL draw every story of the enabled features in each appearance and write the pictures of `stories`.
- **PTH-015** The documentation SHALL show how a host turns on the feature, gives the fonts to its application, offers the
  theme beside the neutral look, and changes between them while it runs.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Interaction capability: accessibility | text at least 4.5 to 1, edges at least 3 to 1, except the entries of `deviation` | `PTH-012` |
| Maintainability: modifiability | 0 literal colors, distances, text sizes or durations in the module | `PTH-004` |
| Flexibility: installability | 0 theme packages in the dependency tree without the feature, exactly 1 with it | `PTH-002`, `PTH-003` |

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** none for data. The dependency is a repository of the same owner; a
moved tag (*tampering*) cannot change a build with a committed lock file, and the compatibility record names the commit.
The module reads constants and gets no input from outside. The other threats do not apply.

**Data and class:** design values, class public. **Retention and deletion:** nothing is stored. **Secrets, authentication,
cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
