# projectious-theme: overview (feature, v1)

Informative. The requirements and the interface catalog are normative.

## Goal

A developer offers the projectious.work look as a choice, and the components of this library follow it like Rune's own.

## What this feature delivers

- A Cargo feature that is off by default, and a module with the `Kit` of the theme in Light, Navy Dark and Deep Dark.
- The brand's distances, text styles, levels, breakpoints and motion for `Design`, its series colors for charts, and
  quiet weekends for plans.
- A list of every token group of this library that says whether the brand assigns it or it follows from the theme's `Kit`. So the
  theme here is the one of `rune-theme-projectious`, extended by everything that this library adds to the theming of Rune.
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

On the same day the assignment was built against the theme's commit `d0fb9c7`, whose module `values` is public. `Design` and
`ChartTokens` were equal to those of the first trial in each appearance, with and without increased contrast. That commit
still has the old optional dependency on this crate, so it serves development only (`RKA-095`).

A second look on 2026-12-25 found two gaps, tried in the same trial. The nine steps alone had no effect, because components read
only the purposes of `space`; they are now assigned after the brand's rules. In Light, weekends were brighter than working days.
With the assignment of `planning`, every mark of a plan on a non-working day reaches at least 3.05 to 1 in the three appearances,
with and without increased contrast. All pages of the gallery were drawn again.

Not measured in the trial: the pairs of `fixtures/contrast.toml` other than quiet text, native windows, browsers, and the
change of fonts while the application runs.

## Design notes

- **Density of the brand.** The brand has a comfortable density for reading and a compact one for tools. The theme uses the
  compact control height of 32, so the distances here follow the compact rules: 16 inside of a card, 24 between sections.
- **The purposes are assigned here, not in the theme.** Only this library has purposes; the theme gives the steps.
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
| 2026-12-25 | What does the theme cover here? | everything that this library adds to the theming of Rune, distances included |

## Scope and non-goals

In scope: the assignment of the brand's values to the token groups of this library, with tests and documentation. Not in
scope: the values themselves, icons, a place where the choice of the user is stored, and any other brand.

## Success criteria

- An application gets the look with one feature and two calls, and its user can change it while the application runs.
- A new release of the theme needs no changed number here (journey J3).
- No contrast below the minimum except those of `deviation`, measured by the tests in each appearance.

## Assumptions and dependencies

- A version of `rune-theme-projectious` that depends on Rune only and publishes the values of `needs` for each appearance.
- Both packages pin the same Rune revision.
- `design-layer@v3` and the token groups of `groups` stay as they are.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| The assignment stands here, behind a feature | in the theme, as before | the theme shall serve applications that do not use this library |
| The values are read from the theme | a copy of the values here | two sources for one brand drift apart |
| Known contrast gaps are listed as deviations | other colors set here | the brand has to solve them, for Rune's own components as well |

`ADR-0009` holds the options for the direction in full.

## Risks

| Risk | Level | Response |
|---|---|---|
| Quiet text on dialog surfaces is hard to read in the two dark looks | medium | listed as a deviation and reported to the brand; no component of this library draws on that surface yet |
| A new Rune revision reaches this library late, because the theme has to change first | low | both belong to the same owner; the order is written down |
| A value of the brand changes and a component looks wrong | low | contrast tests, and pictures of every story in each appearance |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Which tag of the theme is used; it changes no requirement | the owner, with the project of the theme | before the release of v0.2.0 |

## Release and rollback

Nobody has to do anything: the feature is off by default. An application takes it back by removing the feature. This library
takes it back by removing the feature in a later minor version, with a line in the changelog.
