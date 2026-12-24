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

7. The frame is a small website (title bar, grouped navigation with search, start page, examples as subpages,
   address in a browser), after the demonstrator of a sister repository, without its theme.
8. Pages by topic replace the long pages: `patterns` is now `forms`, `properties`, `navigation`, `commands` and
   `states`; `charts` is also `sparklines`, `live`, `price` and `statistical`; `planning` is also `roadmap`,
   `calendar` and `resources`; the source of the grid is the pages `data-grid` and `data-grid-remote`. The page
   `start` is new and open at start; `overview` keeps its values under the title "Build and computer".
9. The appearance has the choice "System", the default. The view has sizes and a choice of less motion.
10. Every `Kit` comes from one function that a host can replace.
11. The four workbenches of `workbench-examples@v1` are four pages, `workbench` (now titled "Customers"),
    `analytics`, `project` and `report`. `documents` stands in the group "Data and documents", so that no group
    has one page. The navigation follows the open page, and its search says "Search pages".

**Added requirements:** `GAL-055`, `GAL-056`, `GAL-057`, `GAL-058`, `GAL-059`, `GAL-060`, `GAL-042`, `GAL-043`, `GAL-044`, `GAL-045`, `GAL-046`, `GAL-047`, `GAL-048`, `GAL-049`,
`GAL-050`, `GAL-051`, `GAL-052`, `GAL-053`, `GAL-054`.

**Changed requirements:** `GAL-002`, `GAL-007`, `GAL-008`, `GAL-010`, `GAL-026`, `GAL-032`.

**Changed through `interfaces.toml` only:** `GAL-009`, `GAL-011`.

**Retired requirements:** none.

**Files that differ from v1:** `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`.
`FREEZE.sha256` of v1 is not copied.
