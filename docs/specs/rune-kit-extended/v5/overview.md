# rune-kit-extended: overview (concept, v5)

Non-normative. The requirements are in `requirements.md`. This version widens the product to user interface
elements of all kinds, for desktop and mobile, as the owner asked on 2026-12-29.

## Goal

Rune developers find a maintained native component for nearly every part of an application, on the desktop and on a phone, and
pay only for the areas that they select.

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
| Mobile becomes supported one configuration at a time | Rune runs on iOS and Android and the crate passes the type check for both, but it never ran on a device |
| Touch and narrow windows are requirements of every component | Fitting them later would mean rebuilding each component |
| Adapters are packages of their own | They need network and file access, which the library must not have |
| Supported means: builds for the target and headless tests pass | No hosted CI and no native host of every platform; native checks are recorded where a machine is available |
| Color themes are part of the product, but optional (`RKE-083`) | Users know them from terminals and editors. A host without them stays free of names and values of others |
| Brand themes stay in their own packages | They hold fonts, icons and spacing, and follow the releases of their brand |
| This product knows `rune-theme-projectious`, not the reverse (`RKE-055`) | The theme serves every Rune application, also one without this product. Only one of the two may know the other |
| Other brands use the token contract | A theme that this product does not know can still set every token (`RKE-013`, `RKE-068`) |
| Stories are published as a catalogue | A theme renders them with its own `Kit` without this product depending on the theme |

## Scope and non-goals

The eighteen areas and the non-goals stand in `requirements.md`. New in this version: touch and narrow windows for every component, and the
areas editors, files and media, canvas, drawings, notation, maps, assistant, operations and host adapters. Still left out: a formula engine for tables and an automatic scheduler.

## Success criteria

- Every journey J1 to J23 can be completed, those of the views also by touch at a width of 360 points.
- An application that selects one area gets no package of another.
- The capability matrix shows no planned entry when v1.0.0 is released, except those that wait for others.

## Assumptions and dependencies

- `compatibility-record@v3`, which lets a mobile configuration become supported.
- Rune keeps its native iOS and Android hosts.
- The owner has a phone or tablet to run the gallery on; until then mobile stays investigated.
- Renderers for PDF and office files come from the host.

## Decisions and alternatives

The table under "Choices made in this concept" holds the choices with their reasons. Rejected: a separate mobile library, because two
sets of components would drift apart; one crate for each area, for the reasons of `ADR-0002`.

The concept keeps its 120 requirements, where 80 are advised (`SPL-049`): there is one concept for the product (`SPL-001`).

## Risks

| Risk | Level | Response |
|---|---|---|
| Rune changes daily and promises no stability | medium | one pinned revision and releases as Git tags |
| The product becomes tied to one brand | low | one named exception, optional and off by default; other brands use the token contract |
| The number of components outgrows the care that they get | high | one set of design rules, stories and tests for all; a design review before v1.0.0 |
| Many parts are built at the same time and drift apart | medium | shared tokens and page layout, a second reviewer for each part, reviews in between |
| The copied examples of Rune grow old | low | they are taken again with each new Rune revision |

## Open points

None.

## Release and rollback

The version is delivered in steps from v0.3.0 on. Existing users have to do nothing, because the areas are optional. A part is
taken back by removing its feature; no data are involved.

## Later, not in this version

A spreadsheet with formulas; an automatic scheduler that proposes dates; publication on crates.io, which waits for Rune.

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
| 2026-12-29 | How far should the product reach? | user interface elements of all kinds, as complete as possible, on desktop and mobile |
| 2026-12-29 | Spreadsheet formulas and automatic scheduling? | left out for now |
| 2026-12-29 | Who approves specifications and merges of these features? | until the joint review before v1.0.0, agents freeze and merge when all tests pass and a second thread has reviewed; releases, tags and publications stay with the owner |
