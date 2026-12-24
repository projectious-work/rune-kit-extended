# design-layer: requirements (feature, v2)

Normative, *EARS* style. IDs `DSL-NNN` are unique in this slug and never reused. Names, types and values are in
`interfaces.toml`, which prevails for them. **Layer** means a value of the type `Design`.

## The layer

- **DSL-001** The module `view.tokens` SHALL provide the type `Design` with the groups of `group`, each with exactly the
  fields given there. Every field SHALL be public and documented.
- **DSL-002** `Design` SHALL implement `rune_kit::KitExt`. When a `Kit` carries a layer, `Kit::ext` SHALL return it
  unchanged; otherwise it SHALL return the neutral layer that `derive` makes from that `Kit`.
- **DSL-003** A theme SHALL be able to set some fields and derive the others, from outside the crate.
- **DSL-004** The steps of `space` SHALL increase. Purposes SHALL be values of their own, so that a theme can change one
  without the others.
- **DSL-005** Each text style SHALL name its family by purpose, so that a theme changes the family of all headings in one
  place.

## Reading and use

- **DSL-006** With each `Kit` of `contrast.kits` in `token-contract-and-stories`, each field of `state` with a `least` value
  SHALL reach that contrast.
- **DSL-007** Where the host says that the user works by touch, each control of this library SHALL be at least `size.touch`
  high and wide, its margin included.
- **DSL-008** `Breakpoint::class` SHALL give the largest class whose width is not above the given one, and `Narrow` below the
  first.
- **DSL-009** While the system asks for reduced motion, components SHALL change without movement.
- **DSL-010** `Design::apply` SHALL attach the layer and set the `Kit` fields of `kit_target`, so that Rune's text fields,
  boxes, radio buttons and neutral buttons show the same edges, and its controls the same corners, focus and quiet text.
  It SHALL change the look of no other field, such as those of `not_applied`. This holds for a `Kit` from a palette too.
- **DSL-011** Components SHALL take each distance, corner, line width, text size, duration and depth from the layer, a token
  group or the `Kit`. The fitness function `no-literal-size` SHALL report what its `rule` describes; it does not see a
  number in another place, such as in a position that a view computes.
- **DSL-012** The density SHALL scale what `density.scales` lists and set the row height of `density.row`; it is
  `Compact` unless the host or theme chooses another, with `Design::with_density`. A change SHALL keep selection, scroll
  position and focus.
- **DSL-013** `docs/token-contract.md` SHALL describe each field like those of the other token groups, and the catalogue of
  stories SHALL show each group of the layer and the densities.
- **DSL-014** Components SHALL use the purposes of `space` as scaled by the density. Where the host says that the user
  works by touch, a row SHALL be at least `size.touch` high, whatever the density and the theme say.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** none. The layer is constants and arithmetic of this library, called
by the host in its own process. *Spoofing*, *tampering*, *repudiation*, *information disclosure*, *denial of service* and
*elevation of privilege* do not apply, because no input comes from outside the process. The fitness function reads the
source of this repository and writes nothing.

**Data and class:** colors and sizes; class public. **Retention and deletion:** nothing is stored. **Secrets,
authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
