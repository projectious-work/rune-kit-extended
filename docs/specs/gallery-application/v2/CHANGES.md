# gallery-application: changes from v1 to v2

**Rationale:** v1 describes the gallery of stop 1, with notices for pages whose components exist now. This version
states what is built.

1. The pages `patterns`, `data-grid`, `charts`, `planning`, `documents` and `workbench` hold components. Only
   `scenes` is a notice. A built page says nothing about the parts of its area that are not built.
2. The appearances use `Kit::neutral` with more contrast, the design layer at compact density and stronger edges.
3. The gallery's own distances are steps of its own, not values of the `Kit`, which has none.
4. The user can now type and paste, so the security statement and `GAL-053` cover that input.
5. Ctrl+K or Cmd+K opens the command palette on the page `patterns`; `test_entry` names `on_key`.
6. The catalog references are those of architecture v3.

**Added requirements:** `GAL-042`, `GAL-043`, `GAL-044`, `GAL-045`, `GAL-046`, `GAL-047`, `GAL-048`, `GAL-049`,
`GAL-050`, `GAL-051`, `GAL-052`, `GAL-053`, `GAL-054`.

**Changed requirements:** `GAL-010`, `GAL-026`.

**Changed through `interfaces.toml` only:** `GAL-002`, `GAL-007`, `GAL-009`, `GAL-011`.

**Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`.
`FREEZE.sha256` of v1 is not copied.
