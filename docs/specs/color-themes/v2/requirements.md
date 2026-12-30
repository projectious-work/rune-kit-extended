# color-themes: requirements (feature, v2)

Normative, *EARS* style. IDs `CTH-NNN` are unique in this slug and never reused. Names, colors and rules of calculation
are in `interfaces.toml`, which prevails for them. **Theme** means an entry of `theme`; **family** one of `family`.

## Module and list

- **CTH-001** Where the feature `themes` is enabled, the module of `module` SHALL provide the items of `item`. The feature
  SHALL add no dependency and enable no other feature.
- **CTH-002** Where the feature is not enabled, the crate SHALL contain no name and no color of a theme.
- **CTH-003** `color_themes` SHALL give the themes of `theme`, in that order, each with the identity, name, family,
  appearance and colors given there.
- **CTH-004** Identities of themes SHALL be stable: removing or renaming one is a breaking change, adding one is not.
- **CTH-005** Each family SHALL have exactly one default theme for each appearance that its themes have.
- **CTH-006** `color_theme` and `family_theme` SHALL give the theme or `None` as `item` says, and SHALL NOT panic for any text.
- **CTH-007** The library SHALL NOT keep which theme is chosen, and SHALL NOT read the appearance of the system. The host
  does both.

## The Kit of a theme

- **CTH-010** `ColorTheme::kit` SHALL give the `Kit` that `mapping` describes, the same on each call.
- **CTH-011** With each theme and each of `contrast.variants`, the colors of `contrast` SHALL reach the contrast given
  there.
- **CTH-012** Where a color of a theme already reaches the contrast that its use needs, the `Kit` SHALL hold it unchanged.
- **CTH-013** Where charts or plans are enabled, the `Kit` SHALL carry `ChartTokens` with the five series colors that
  `series` gives.
- **CTH-014** The five series colors of a theme SHALL each have a contrast of at least 3 to 1 on every surface of `mapping`,
  and any two SHALL be at least `series.least_distance` apart.
- **CTH-015** A theme SHALL set colors only: the sizes, spacing, corners, fonts, motion and density of its `Kit` SHALL be those
  of Rune's neutral `Kit` of the same appearance, and it SHALL attach no `Design`.
- **CTH-016** The host SHALL be able to change the `Kit` further, such as with `Kit::increased_contrast`, `Design::look`,
  `Design::apply` and its own token groups.
- **CTH-022** The ground of the window SHALL be darker than the background of the theme, on which cards, tables and fields stand,
  except in a theme whose background is black.

## Tests and documentation

- **CTH-017** Tests SHALL check `CTH-003` to `CTH-005`, `CTH-010` to `CTH-015` and `CTH-022` for every theme, without a window.
- **CTH-018** A test SHALL draw the stories of `stories` with every theme and write the pictures there.
- **CTH-019** The documentation SHALL show how a host applies one theme, how it follows the system with a pair of a family, and a
  picture of each theme.

## Notice

- **CTH-020** The file of `notice` SHALL hold what `notice.shows` and `notice.own` list, and `NOTICE` SHALL be its text, so that a
  host can show it.
- **CTH-021** A test SHALL fail if a family has no entry in the notice.

## Quality

- **Interaction capability (accessibility):** in 75 of 75 themes, texts reach 4.5 to 1 and marks 3 to 1 on cards, and the texts and marks
  of `contrast.ground` on the window (`CTH-011`, `CTH-022`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** none. The themes are constants of this library, called by the host in
its own process. The only input is the text of an identity, which is compared and never run, stored or shown. *Spoofing*,
*tampering*, *repudiation*, *information disclosure*, *denial of service* and *elevation of privilege* do not apply.

**Data and class:** names, colors and license texts; class public. **Retention and deletion:** nothing is stored.
**Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
