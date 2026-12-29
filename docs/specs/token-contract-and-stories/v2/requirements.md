# token-contract-and-stories: requirements (feature, v2)

Normative, *EARS* style. IDs `TCS-NNN` are unique in this slug and never reused. Names, types and
values are in `interfaces.toml`, which prevails for them. **Group** means a type of `token_group`,
**field** one of its fields, **story** a value of the type `Story`.

## Token groups

- **TCS-001** The module `view.tokens` SHALL provide the groups of `token_group` with exactly the fields and
  types given there, and derive the traits of `tokens.derives`.
- **TCS-002** Each group SHALL be compiled where its feature is enabled, and only there. `ChartTokens` and
  `PlanningTokens` are one exception: the plot surface, which charts and planning views share, draws with both, so
  either of `charts-core` and `planning` compiles both, each with its specimen.
- **TCS-003** Each group SHALL implement `rune_kit::KitExt`. `derive` SHALL give each field the value of its
  `derive` entry, taken from the `Kit` it gets; the entry of `ChartTokens::series` also uses `series_colors`.
- **TCS-004** When a `Kit` carries a group that a theme set with `Kit::with_ext`, `Kit::ext` SHALL return that
  group unchanged. When it carries none, `Kit::ext` SHALL return the derived group.
- **TCS-005** A theme SHALL be able to set some fields and derive the others with struct update syntax, from
  outside the crate.
- **TCS-006** With each `Kit` of `contrast.kits`, each derived field SHALL meet what `role` asks for, computed as
  `contrast` says.
- **TCS-007** When the base `Kit` changes and carries no group, the derived fields SHALL follow it: a changed
  palette field changes exactly the token fields that derive from it.
- **TCS-008** `view.tokens` SHALL contain no literal color except those of `series_colors`. *(The architecture
  allows literal colors there; a `Kit` has no colors for data.)*
- **TCS-020** The first color of `ChartTokens::series` SHALL be the accent of the `Kit`, the other four those of
  `series_colors` for the appearance of the `Kit`, in that order.
- **TCS-021** With each `Kit` of `series_distance.kits`, any two series colors SHALL be at least
  `any_two_series` apart, and at least `any_two_series_red_green` as people without red or green vision see them.
- **TCS-022** With each `Kit` of `series_distance.kits`, each series color SHALL be at least `series_to_state`
  away from each color of `states`, so that a series does not look like a warning, a success or an error.

## Contract document

- **TCS-010** `docs/token-contract.md` SHALL have the sections and tables of `contract`, with one row for each
  field of each group.
- **TCS-011** Each row SHALL state purpose, type, unit, neutral derivation, the appearances and states the field
  covers with the contrast it needs, and what happens when a theme omits it.
- **TCS-012** The fitness function `token-contract-complete` SHALL check the rule of its `fitness` entry and
  report each break as in `check.messages`. It SHALL read only the files of `check.reads`, and derive the
  fields from the source, not from this catalog.

## Stories

- **TCS-013** Where the feature `stories` is enabled, `view.stories` SHALL provide the type of `story` and the
  function of `stories.list`.
- **TCS-014** The list SHALL hold the stories of every enabled feature and no others, in the order of
  `stories.order`. The `feature` of a story SHALL name the feature that compiles it.
- **TCS-015** Each `id` SHALL match `stories.id_pattern` and be unique in the list.
- **TCS-016** The list SHALL hold the specimen stories of `specimen` for the groups that are compiled.
- **TCS-017** Each story SHALL be drawn, in tests without a window, with neutral light, neutral dark and the
  `Kit` of `test_kit`; its accessibility tree SHALL hold each role and name of `expected`.
- **TCS-018** `build` SHALL take every color from the `Kit` it gets and the groups of that `Kit`. When a theme
  overrides a token field, the specimen SHALL show the overriding value; the other rows SHALL stay as they were.
- **TCS-019** The same story built twice with the same `Kit` SHALL give the same picture. A story SHALL use no
  clock, random source, file or network.

## Quality

- **Usability (*ISO/IEC 25010*, inclusivity):** the contrasts of `contrast` (`TCS-006`) and the distances of
  `series_distance` (`TCS-021`, `TCS-022`).
- **Maintainability (testability):** a test measures each of these values without a window (`TCS-006`, `TCS-017`,
  `TCS-021`, `TCS-022`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** none. The tokens and stories are code and constants
of this library, called by the host in its own process. The fitness function reads two places of the
repository with the contributor's rights and writes nothing; *tampering* with either is visible in review.
*Spoofing*, *repudiation*, *information disclosure*, *denial of service* and *elevation of privilege* do not
apply, because no input comes from outside the process.

**Data and class:** colors, sizes and synthetic text; class public. **Retention and deletion:** nothing is
stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
