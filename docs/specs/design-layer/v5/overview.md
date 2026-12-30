# design-layer: overview (feature, v5)

Non-normative. Requirements (`DSL-NNN`) are in `requirements.md`, names and values in `interfaces.toml`.

## Goal

A theme can define the complete look of an application once: type, spacing, shape, depth, sizes, motion, states and
colors. Every component of this library follows it, and a host can use the same values for its own screens.

## Why

Rune's `Kit` holds colors, a type scale for controls, corner radii, shadows, springs and the sizes of its own controls.
A brand defines more. The owner asked on 2026-12-23 for a layer on top of the Rune theme instead of a fix for spacing
alone. On that day about 50 distances, 2 corner radii and some 20 sizes were written as numbers in our views.

| Area | Brand (`brand-theme-hugo-vanilla`, 2026-08-26) | Rune `Kit` (`6e57ad7`) | This layer |
|---|---|---|---|
| Spacing | a scale of nine steps | none | `space`, by step and by purpose |
| Type | display, h1 to h5, large body, body, caption, overline, code; three families | control sizes 11 to 14, one mono style | `text`, with a family for each purpose |
| Shape | five radii with a full one | five radii, no full one, no line widths | `shape` |
| Depth | four levels of surface, light edge and shadow | shadows only | `level` |
| Sizes | touch target, reading width, content width, gutter | sizes of single controls | `size` |
| Breakpoints | four widths | none | `breakpoint` |
| Motion | four durations, two curves | springs, curves for hover and press | `motion` |
| States | focus ring, tints, text on solid status colors | hover, pressed, focus; no text on solid status colors | `state` |
| Control edges | border too weak for the edge of a field, by its own theme's notes | about 1.1 to 1 in dark | `state.control_edge`, at least 3 to 1 |
| Covers behind overlays | dialog, palette, image view | one | `scrim` |
| Icons | one outline set with fixed stroke and sizes | glyphs without sizes | `icon` |
| Code and terminal colors | ten roles, 16 terminal colors | syntax theme and ANSI palette exist | not here: Rune has them |
| Chart colors | no palette for data | none | not here: `ChartTokens` |
| Logo, voice, pictures | yes | no | not here: no component draws them |

## Who does what

- **This library** defines the types and neutral defaults, and uses them in every component.
- **A theme**, such as `rune-theme-projectious`, supplies brand values. Its frozen specification already says that this
  library defines the token types and the theme their values. No brand value is copied here (`UID-009`);
  the neutral numbers are common ones: a 4 point scale and usual screen widths.
- **Rune** keeps drawing its own controls from the `Kit`. Where the `Kit` has a field for a value, `Design::apply` passes it
  on, so that Rune's buttons and our components match.

## Design notes

- **Purpose before step.** Components ask for `space.control` or `space.section`, not for "8". A theme can then loosen
  sections without touching buttons. The steps exist for hosts.
- **The purpose is part of the contract.** On 2026-12-25 the toolbars of charts and plans used `space.control` between buttons. A
  theme could loosen them only by stretching every control. `space_use` says which purpose belongs where, and the
  distance between separate controls is measured.
- **Color themes need nothing here.** A theme that sets colors only gets all measures from `derive` (`DSL-019`), so many
  such themes can stand beside each other and differ in color alone.
- **Density is a choice, not a second theme.** `Density` scales the spacing by purpose and sets the row height, never below 24 points.
- **One group.** The layer is one `KitExt` group, `Design`, beside the groups for single areas in
  `token-contract-and-stories`. Those derive from it where they hold sizes, such as the row height of the grid.
- **What is new in v5.** The neutral values are those of the look that the owner accepted on 2026-12-30: headings from 15 to 40 points,
  16 points inside panels, 24 around pages, and the quietest edge of controls that can still be seen. `Design::look` adds in one call what
  Rune's own controls need for it.
- **`look` is a function of its own.** `apply` stays a plain transfer of the layer to the `Kit`, which themes with their own values use.
- **What is new in v4.** The header of a panel may hold more buttons than the close button. They stand before it, so that it
  stays in the corner.
- **What looked different in v3.** The default density is `Regular`: distances are a third larger and rows 28 points
  high instead of 24. Small text grows from 11 on 12 to 12 on 16 points. Panel headers lose the boxes around their buttons.

## Scope and non-goals

In scope: the values of the look and their use in the components. Not in scope: brand values, logos, pictures, the colors of
charts and of code.

## Success criteria

- A theme that fills the layer changes the look of every component without a change in this library.

## Assumptions and dependencies

- `Kit` of the pinned Rune revision has the fields of `kit_target`.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| New neutral values, so that every host gets them | a second layer beside the neutral one | two looks of one library would drift apart, and most hosts would keep the old one |
| `look` leaves dividing lines alone | the stronger lines of `Kit::increased_contrast` | they carry no information, and strong ones make a page restless |

## Risks

| Risk | Level | Response |
|---|---|---|
| Larger titles and distances leave less room for content in small panels | medium | density `Compact` scales the distances; a host can set `space.panel` |

## Open points

None. Question D3 below comes from v2 and is about reports to Rune, not about this version.

## Release and rollback

No name or type changes. Hosts without a layer of their own see the new look at once; `CHANGES.md` says how to keep the old one.

## Known limits

| Limit | What follows |
|---|---|
| `apply` settles the colour of the rings of a `Kit` from a palette | a later change of `c.border_base` does not reach cards and menus; change the palette first |
| Rune's table has no place for `GridTokens::header_bg` and `pinned_edge` | the grid header has the base colour, and the edge of pinned columns is a line |
| Many values have no reader yet (`use.not_read`) | a theme that sets them sees no change in the components; hosts can read them |
| Components draw headings with `text.h5` only; other text comes from `Kit::ty` | a change of `families.heading` reaches those titles, not the text of `Kit::ty` or of Rune's controls |
| `space_use` cannot be checked by a program in every case | a wrong purpose between things that are not controls is found only in review |
| `no-literal-size` looks at the calls of its rule | a number in a computed position or a size that is not in the rule is found only in review |
| The gallery has no control for the density | it shows `Regular`; the other densities are seen in the story and the tests |

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| D3 | Rune's own controls ignore some values, such as heading families. Report the gaps to Rune? | Yes, after the layer is built, each with a small example; the owner approves each report |

## Decisions of the owner

On 2026-12-23: the default look has readable control edges, not Rune's weak ones, and of the three densities `Compact`
is the default. On 2026-12-25, after trying the gallery: `Regular` is the default instead, components and gallery pages
take their distances from the layer by purpose, and `rune-theme-projectious` fills the layer next. The token group `Design` is part of `rune-kit-extended-architecture@v3`, approved and frozen before this.
