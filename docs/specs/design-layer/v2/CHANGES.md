# design-layer: changes from v1 to v2

**Rationale:** v1 was frozen before the layer was built. This version states what is built.

1. The type of the group `shape` is `ShapeRoles`. The fitness function `render-boundary` keeps the name `Shape`, Rune's,
   to `view.render`.
2. The catalog names what v1 left open: `TypeStyle`, `FontPurpose`, `Families`, `TextRoles::style`, `Design::spacing`,
   `Design::with_density`, `Density::scale` and `row`, the units of `motion` and the neutral derivations in detail.
3. `state.focus` is not `border_focus` as it is: it is moved toward `text_base` until it reaches 3 to 1.
4. `apply` also gives checked boxes, radio buttons and neutral buttons the readable edge, which v1 left to the host, and
   it works on a `Kit` from a palette, whose own ring colour hid the edge of fields.
5. `no-literal-size` covers the calls that its rule now lists, not every number in a view.
6. Many values of the layer have no component that reads them (`use.not_read`).
7. The density is changed with `with_density`; setting the field alone leaves the row height.

**Added requirements:** `DSL-014`.

**Changed requirements:** `DSL-010`, `DSL-011`, `DSL-012`, `DSL-013`.

**Changed through `interfaces.toml` only:** `DSL-001`, `DSL-005`, `DSL-006`, `DSL-008`, `DSL-009`.

**Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`.
`FREEZE.sha256` of v1 is not copied.
