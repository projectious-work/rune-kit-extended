# rune-kit-extended: overview (concept, v4)

Non-normative. The requirements are in `requirements.md`. This version offers the projectious.work theme as an optional
choice and shows Rune's standard components in the gallery, as the owner asked on 2026-12-25.

## Goal

Rune developers can build analysis, planning and document tools from maintained native components, and can
add 2D and 3D scenes and simulations to the same application when they need them.

## Why this product

Rune Kit is broad: it has a virtualized table, an editable grid, a frame-based media timeline, a node graph
and Markdown and Mermaid renderers. What is missing is the layer above: data analysis, continuous and
temporal scales, calendar-aware planning, and the state models that tie views together.

The owner plans a business application that also uses 3D and simulation, for serious simulation and for
games. Its value lies in the connection: the same vehicle is an object in the scene, a row in the grid, a
series in the chart and a task in the plan. That needs shared identities, selection and time, which this
product already defines for its other views.

## Boundaries

| Concern | Owner |
|---|---|
| Windows, layout, text, drawing, input, accessibility bridge, GPU access | Rune |
| Basic controls, table, Markdown and Mermaid rendering | Rune Kit |
| Analysis models, chart engine, planning, documents, patterns | this product |
| Scene views, simulation clock and snapshots, links to other views | this product |
| Rules of the simulated world, solver choice and its validation | the host |
| Well-known color themes, optional and off by default | this product |
| Brand values, fonts, icons, and a gallery of Rune's standard components in the brand | a theme, for example `rune-theme-projectious`, which depends on Rune only |
| The brand values of projectious.work for the components of this product, optional | this product |
| Gallery with Rune's standard components and those of this product | this product |
| Token contract, compatibility record, story catalogue | this product, for themes to consume |
| Data, persistence, permissions, undo, network, files | the host |

## Choices made in this concept

| Choice | Reason |
|---|---|
| The host owns data; views only propose changes | One place for permissions and undo; the same view works over any backend |
| No automatic scheduling | A wrong schedule that looks authoritative is worse than none. A critical path the host supplies can still be shown |
| Formula neutralization is on by default | Exports are often opened in spreadsheets; the safe choice costs little and can be turned off |
| Scenes and simulation are optional and separate (`RKE-082`) | A business application without them must not pay for them |
| A simulation runs without a window (`RKE-079`) | The same model serves tests, servers and the user interface |
| No game editor (`RKE-073`) | Existing tools create scenes; this product shows and links them |
| In browsers WebGPU, or the CPU renderer without it | Rune removed WebGL2 |
| Desktop browsers are supported; mobile is investigated | The owner's decision. Upstream calls its web target experimental |
| Supported means: builds for the target and headless tests pass | No hosted CI and no native host of every platform; native checks are recorded where a machine is available |
| Color themes are part of the product, but optional (`RKE-083`) | Users know them from terminals and editors. A host without them stays free of names and values of others |
| Brand themes stay in their own packages | They hold fonts, icons and spacing, and follow the releases of their brand |
| This product knows `rune-theme-projectious`, not the reverse (`RKE-055`) | The theme serves every Rune application, also one without this product. Only one of the two may know the other |
| Other brands use the token contract | A theme that this product does not know can still set every token (`RKE-013`, `RKE-068`) |
| Stories are published as a catalogue | A theme renders them with its own `Kit` without this product depending on the theme |

## Scope and non-goals

The nine areas and the non-goals stand in `requirements.md`. New in this version: one brand theme as an optional choice, and
Rune's standard components in the gallery. Not meant by that: other brands in this product, and copies of brand values.

## Success criteria

- An application with plain Rune can use `rune-theme-projectious` without loading this product.
- A user of an application with this product can choose that theme, and every component follows.
- A reviewer finds every standard component of Rune and every component of this product in one gallery.

## Assumptions and dependencies

- The theme gives up its dependency on this product before this product uses the theme.
- Theme and product use the same Rune revision; the theme changes it first.
- Rune's own gallery stays under a license that allows copies with a notice (MIT today).

## Decisions and alternatives

The table under "Choices made in this concept" holds the choices with their reasons, `ADR-0009` the options for the direction
between theme and product. Rejected: the theme depends on the product; a third package; copied values.

## Risks

| Risk | Level | Response |
|---|---|---|
| Rune changes daily and promises no stability | medium | one pinned revision and releases as Git tags |
| The product becomes tied to one brand | low | one named exception, optional and off by default; other brands use the token contract |
| The copied examples of Rune grow old | low | they are taken again with each new Rune revision |

## Open points

None.

## Release and rollback

The version is delivered with v0.2.0. Existing users have to do nothing, because both additions are optional or part of the
gallery. It is taken back by removing the feature and the pages; no data are involved.

## Later, not in this version

Pivot tables; spreadsheet-like entry; hierarchical, network, multidimensional, scientific and geographic
chart families; capacity analysis; critical-path calculation; portfolio views; Excel export; PDF pages;
conversation and approval views for AI; connection and sign-in states. They are ideas in `roadmap.yaml`.
Each needs a concept change only where it goes beyond the nine areas or a non-goal.

## Decisions by the owner

| Date | Question | Decision |
|---|---|---|
| 2026-12-20 | Are the areas and the non-goals of v1 right? | yes |
| 2026-12-20 | Supported platforms? | macOS, Windows, Linux and desktop browsers; builds for the target and headless tests pass |
| 2026-12-20 | Is mobile in scope? | investigated, no support claimed |
| 2026-12-20 | Are 100,000 rows, 100,000 samples and 10,000 tasks the right sizes? | yes |
| 2026-12-22 | Should 3D scenes, simulation and games be in the product? | yes, without conflict with grids, charts and planning |
| 2026-12-22 | WebGL2? | removed; WebGPU with CPU fallback |
| 2026-12-25 | Where do the color themes of aibox v0 live? | in this product, optional; the projectious theme stays separate |
| 2026-12-25 | Aurora X, whose license is GPL-3.0? | left out |
| 2026-12-25 | Which of the two knows the other, this product or `rune-theme-projectious`? | this product offers the theme as a choice; the theme depends on Rune only |
| 2026-12-25 | What do the two galleries show? | the one of the theme: Rune's standard components; the one of this product: the same and its own components |
