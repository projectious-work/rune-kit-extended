# design-layer: requirements (feature, v5)

Normative, *EARS* style. IDs `DSL-NNN` are unique in this slug and never reused. Names, types and values are in
`interfaces.toml`, which prevails for them. **Layer** means a value of the type `Design`.

## The layer

- **DSL-001** The module `view.tokens` SHALL provide the type `Design` with the groups of `group`, each with exactly the
  fields given there. Every field SHALL be public and documented.
- **DSL-002** `Design` SHALL implement `rune_kit::KitExt`. When a `Kit` carries a layer, `Kit::ext` SHALL return it
  unchanged; otherwise it SHALL return the neutral layer that `derive` makes from that `Kit`.
- **DSL-003** A theme SHALL be able to set some fields and derive the others, from outside the crate.
- **DSL-019** For each `Kit` that differs from Rune's neutral one in colors only, `derive` SHALL give the neutral `space`,
  `text`, `shape`, `size`, `icon` and `density`, so that a theme of colors alone needs no layer of its own.
- **DSL-004** The steps of `space` SHALL increase. Purposes SHALL be values of their own, so that a theme can change one
  without the others.
- **DSL-005** Each text style SHALL name its family by purpose, so that a theme changes the family of all headings in one
  place.

- **DSL-020** Each neutral heading SHALL be at least 15 percent larger than the next lower one, and `h5` larger than the body text, at
  every text size of the system.

## Reading and use

- **DSL-006** With each `Kit` of `contrast.kits` in `token-contract-and-stories`, each field of `state` with a `least` value
  SHALL reach that contrast.
- **DSL-007** Where the host says that the user works by touch, each control of this library SHALL be at least `size.touch`
  high and wide, its margin included.
- **DSL-008** `Breakpoint::class` SHALL give the largest class whose width is not above the given one, and `Narrow` below the
  first.
- **DSL-009** While the system asks for reduced motion, components SHALL change without movement.
- **DSL-010** `Design::apply` SHALL attach the layer and set the `Kit` fields of `kit_target`, so that Rune's text fields,
  boxes, radio buttons and neutral buttons show the same edges, and its controls the same corners, focus, quiet text and
  small text.
  It SHALL change the look of no other field, such as those of `not_applied`. This holds for a `Kit` from a palette too.
- **DSL-011** Components SHALL take each distance, corner, line width, text size, duration and depth from the layer, a token
  group or the `Kit`. The fitness function `no-literal-size` SHALL report what its `rule` describes; it does not see a
  number in another place, such as in a position that a view computes.
- **DSL-012** The density SHALL scale what `density.scales` lists and set the row height of `density.row`; it is
  `Regular` unless the host or theme chooses another, with `Design::with_density`. A change SHALL keep selection, scroll
  position and focus.
- **DSL-013** `docs/token-contract.md` SHALL describe each field like those of the other token groups, and the catalogue of
  stories SHALL show each group of the layer and the densities.
- **DSL-014** Components SHALL use the purposes of `space` as scaled by the density. Where the host says that the user
  works by touch, a row SHALL be at least `size.touch` high, whatever the density and the theme say.

- **DSL-021** `Design::look` SHALL give the `Kit` that `look` describes: with the layer applied, and with dividing lines as quiet as in
  the given `Kit`. For a `Kit` with increased contrast, no line and no text SHALL get weaker than in it.

## Distances and small text

- **DSL-015** Components SHALL choose the purpose of a distance by what it separates, as `space_use` says, and not by the
  number that it has at a density.
- **DSL-016** Between two neighbours that are separate controls, the free distance SHALL be at least `space.related`, beside
  and below each other, also where a row wraps. `separate_controls` defines the term, the measure and the exceptions.
- **DSL-017** The neutral small text SHALL have at least the size and line height of `small_text`. Components SHALL draw
  small text with `text.caption` or `text.overline`.
- **DSL-018** The header of a panel SHALL be built as `panel_header` says. Its buttons SHALL have no edge or fill at rest,
  SHALL show a fill under the pointer and the focus ring, and SHALL keep their names, keys and least target.

## Quality

- **Interaction capability (accessibility):** each button in the header of a panel has a name, and on touch at least 44 by 44
  points (`DSL-007`, `DSL-018`).
- **Maintainability (modifiability):** a theme changes the distance between all separate controls with one value (`DSL-016`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** none. The layer is constants and arithmetic of this library, called
by the host in its own process. *Spoofing*, *tampering*, *repudiation*, *information disclosure*, *denial of service* and
*elevation of privilege* do not apply, because no input comes from outside the process. The fitness function reads the
source of this repository and writes nothing.

**Data and class:** colors and sizes; class public. **Retention and deletion:** nothing is stored. **Secrets,
authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
