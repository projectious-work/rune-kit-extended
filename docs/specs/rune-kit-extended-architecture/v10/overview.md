# rune-kit-extended-architecture: overview (architecture, v10)

Non-normative. The structure follows *arc42*; sections without content are left out. Requirements
(`RKA-NNN`) are in `requirements.md`, names and values in `interfaces.toml`. Version 10 adds the package
of the TeX engine (F-166). Version 9 gave the parts of version 1.1.0 their modules and features. Version 8 let the notations use the base module. Version 7 gave
the new areas of `rune-kit-extended@v5` their modules and features.

## Goal

Feature specifications can start from fixed module boundaries, state rules and a shared plot engine, and a
Rune upgrade touches as little as possible.

## 1. Quality goals

1. **Modifiability.** Rune is at 0.0.1 and changes daily. An upgrade must stay a small task.
2. **Performance efficiency.** Large data sets must scroll, zoom and hover at 60 Hz.
3. **Testability.** Rules for data and time are tested in seconds, without a window.

The scenarios with measures are in `quality_goal`.

## 2. Constraints

One pinned Rune revision; no pull requests upstream; no hosted CI; MIT license; no network, files or
processes in the library; the owner approves merges and releases.

## 3. Context and scope

**Who uses the library, and what does it depend on?** C4 system context. Boxes are people or software;
an arrow points from the one that acts to the one that is used.

```mermaid
flowchart TD
    USER["Application user<br/>(RKE-002)"]
    DEV["Host application<br/>(RKE-014)"]
    THEME["Theme, e.g. rune-theme-projectious<br/>(RKE-013)"]
    LIB["rune-kit-extended<br/>(RKE-001)"]
    RUNE["Rune<br/>(RKE-006)"]
    OS["Operating system:<br/>window, input, accessibility"]
    USER -->|"uses"| DEV
    DEV -->|"passes data and state, receives events"| LIB
    DEV -->|"applies"| THEME
    THEME -->|"sets token values"| LIB
    LIB -->|"builds elements, shapes, semantics"| RUNE
    DEV -->|"runs the window with"| RUNE
    RUNE -->|"uses"| OS
```

*Text alternative:* the user works with the host application. The host passes data to the library, gets
events back and applies a theme that sets the library's tokens. The library builds on Rune, which talks to
the operating system. The library itself reaches neither the operating system nor the network.

## 4. Solution strategy

- Split what can be computed without a window from what needs Rune (ADR-0002).
- Build one plot engine and use it for charts and planning (ADR-0004).
- Reuse Rune's table, editable grid, Markdown, Mermaid, node graph and overlays.
- Let the host own everything that matters (ADR-0005).
- Enforce the structure with checks, not with discipline.

## 5. Building blocks

### 5.1 Containers

**Which packages exist, and who depends on whom?** C4 containers; here a container is a Cargo package. This
repository has one (ADR-0002). An arrow means "depends on". Dashed boxes are outside this repository.

```mermaid
flowchart TD
    HOST["Host application"]
    PT["rune-theme-projectious<br/>(RKA-094, RKA-095)"]
    THEME["Another theme's gallery<br/>(RKE-070)"]
    CRATE["rune-kit-extended<br/>model and view layers, story catalogue<br/>gallery example (RKA-002, RKA-063)"]
    KIT["rune, rune-headless, rune-kit<br/>one revision (RKA-009)"]
    JIFF["jiff<br/>(RKA-037)"]
    HOST -->|"features chosen by the host"| CRATE
    THEME -->|"feature stories, by tag; renders with its own Kit"| CRATE
    CRATE -->|"view layer: components and drawing"| KIT
    CRATE -->|"only with feature theme-projectious, by tag"| PT
    PT --> KIT
    CRATE -->|"model layer: dates and zones"| JIFF
    classDef ext stroke-dasharray: 5 5
    class HOST,KIT,JIFF,THEME,PT ext
```

*Text alternative:* a host and the gallery of another theme depend on `rune-kit-extended`, never the other way round;
such a theme turns on the feature `stories`. Only with the feature `theme-projectious` the crate depends on
`rune-theme-projectious`, which depends on Rune and Rune Kit alone. The crate's view layer depends on Rune and Rune Kit. Its model
layer depends on `jiff` and never on Rune.

**Later packages (ADR-0008).** `rune-kit-extended-sim` (no Rune) and `rune-kit-extended-scene` (uses the crate,
and the simulation package if wanted) join in roadmap phase E6. The crate never depends on them, so a host
with only grids, charts and plans cannot be affected by them (`RKA-086`).

**Adapter packages.** `rune-kit-extended-adapter-<name>` connect the data requests of the crate with one source. They may open
connections and files, which the crate must not (`RKA-101`); the crate never depends on them.

**Commands from other programs.** `rune-kit-extended-adapter-commands` opens a local socket for scripts and agents, which the crate must not
(`RKA-101`). What the lines mean and what is allowed stands in the crate (`model.command`).

**Sound and gamepads.** `rune-kit-extended-devices` reaches the sound card and the gamepads of a computer for games. Its sound library runs a
thread of its own (`RKA-105`). Neither the crate nor the packages for simulation and scenes depend on it.

### 5.2 Modules

**Which modules may use which?** C4 components of the two layers. An arrow means "may depend on". Left out for
legibility: `model.base`, `view.tokens` and `view.messages`, which most modules use, and `view.stories`,
which uses every enabled view module. The full list is
`module.depends_on` (`RKA-005`).

```mermaid
flowchart TD
    subgraph V["view layer (uses Rune)"]
        VE["embed"]
        VD["document"]
        VC["charts"]
        VP["planning"]
        VG["grid"]
        VN["graph"]
        VW["workbench"]
        VX["export"]
        VPA["patterns"]
        VR["render"]
    end
    subgraph C["model layer (no Rune, RKA-003)"]
        CE["embed"]
        CC["chart"]
        CP["plan"]
        CG["grid"]
        CF["form"]
        CX["export"]
        CPL["plot"]
        CT["time"]
    end
    VE --> VD & VC & VP & CE
    VC --> CC & VR & VPA
    VP --> CP & VR & VPA
    VG --> CG & VPA
    VD --> VPA
    VN --> VPA
    VW --> VPA
    VG -.->|"with export"| VX
    VC -.->|"with export"| VX
    VX --> CX
    VPA --> CF
    VR --> CPL
    CE --> CC & CP
    CC --> CPL
    CP --> CPL
    CPL --> CT
    CG --> CT
```

*Text alternative:* charts and planning each use their own model module and share the render module and the
plot engine. They do not know each other. Grid, document, graph and workbench are independent of both.
Only the embed module joins documents with charts and planning. Grid and charts use the export module
only when the `export` feature is on (dashed arrows).

**New areas (version 7).** Each has a model module without Rune where it computes something, and a view module: maps, schedules, editors
with comments, files and viewers, notices, assistant, operations, print and the phone frame. Editors and assistant build on `document`,
maps on the chart features, schedules on the planning features. Print can use every area that it prints. Otherwise the new areas do not
know each other, except that editors use comments and operations can use graphs. Formulas (`math`) are a module of their own that any
view with text may use; their setting and their fonts come from RaTeX, which Rune uses too.

## 6. Runtime view

**What happens when a user moves a task?** Sequence across host, view and engine; solid arrows are calls,
dashed arrows are results.

```mermaid
sequenceDiagram
    participant U as User
    participant R as Rune
    participant G as GanttView
    participant P as model.plot and model.plan
    participant H as Host
    U->>R: press and drag
    R->>G: pointer events
    G->>P: hit test, snap (RKA-034)
    P-->>G: preview interval
    G-->>R: draw preview only (RKA-031)
    U->>R: release
    G->>H: one proposal, old and new (RKA-016)
    alt host accepts
        H->>H: change the plan
    else host rejects
        H->>H: keep the plan
    end
    R->>G: next frame with the host's plan
    G-->>R: draw the host's data
```

*Text alternative:* while dragging, only the preview is drawn. On release the host gets one proposal and the
preview ends. The next frame shows the host's plan, changed or not.

**Plot engine:** data, transform, scale, scene, paint. New data starts at the first step, a zoom at the
scale, a new theme at paint, and hover touches only an overlay (`RKA-028`, `RKA-031`).

## 7. Deployment view

The library is compiled into the host. Its release is a Git tag (ADR-0003). There is no service.

## 8. Crosscutting concepts

| Concept | Rule |
|---|---|
| State and events | `RKA-014` to `RKA-019`, shape `view` |
| Errors | `RKA-026`, codes in `error` |
| Values | `RKA-023` to `RKA-025`, kinds in `value` |
| Time | `RKA-035` to `RKA-037` |
| Tokens | `RKA-038` to `RKA-040`, `RKA-092`; schema here, values in the theme |
| Color themes | `RKA-093`; optional data in `view.themes`, which no other module uses |
| projectious.work theme | `RKA-094`, `RKA-095`; optional assignment in `view.theme_projectious`, values in the theme |
| Untrusted input | `RKA-055` to `RKA-060`, `limit`, `policy` |
| Accessibility | `RKA-045`, `RKA-046` |
| Theme handoff | `RKA-061` to `RKA-064`, `RKA-073`, `RKA-074`; `compatibility.toml`, `docs/token-contract.md`, story catalogue |
| Extension | `RKA-067`, list in `extension_point` |
| Cargo features | names as proposed by the briefing; `workbench` and `embeds` added; default set empty |

## 9. Decisions

| ADR | Decision |
|---|---|
| ADR-0001 | Modular monolith as architecture style |
| ADR-0002 | One crate with a model layer that does not use Rune |
| ADR-0003 | One pinned Rune revision, releases as Git tags |
| ADR-0004 | Own plot engine on Rune's shapes |
| ADR-0005 | The host owns state; views emit proposals |
| ADR-0006 | `jiff` with a built-in time zone database |
| ADR-0007 | Lean build settings |
| ADR-0008 | Scenes and simulation in packages of their own |
| ADR-0009 | This crate knows the projectious.work theme, not the reverse |

## Scope and non-goals

In scope: packages, modules, features, shared rules and checks of the whole crate. New are the modules and features of the new areas,
the rules for touch and narrow windows, and the adapter packages. Not in scope: the behavior of single features, which their own
specifications hold.

## Success criteria

- Several features can be built at the same time, each in files of its own.
- `cargo xtask fitness` proves that a feature compiles alone and brings only its own packages.
- The type check for iOS and Android passes.

## Assumptions and dependencies

- `compatibility-record@v3`, which knows when a phone counts as supported.
- `workspace-and-checks@v6`, which allows the packages under `crates/` and knows which features use dates.
- Rune's hosts for iOS and Android.

## Decisions and alternatives

The decisions stand in section 9 and in the records it names. For this version: the new areas are features of the one crate, as
`ADR-0002` decided. Rejected: one crate for each area, because shared tokens and drawing would become public interfaces. Adapters are
companions, because `RKE-050` forbids the crate network and files.

The contract keeps its 104 requirements, where 80 are advised (`SPL-049`): every feature specification builds on one architecture.

## 10. Evidence

A trial crate outside the Rune repository was compiled against `834d403` on 2026-12-20 (Linux, aarch64,
debug build). Its headless tests passed:

| Checked | Rune interface | Result |
|---|---|---|
| Token group with neutral default, and override | `KitExt`, `Kit::ext`, `Kit::with_ext` | passed |
| Lines, rectangles and polyline, clipped | `canvas`, `Shape`, `El::clip_rounded` | passed |
| Painting to pixels | `Runtime::paint_subtree_at_scale` | passed |
| Pointer position in element points, element size | `El::on_pointer_move_local` | passed |
| Wheel events on a drawing | `El::on_wheel`, `Runtime::wheel_event` | passed |
| Role and name in the accessibility tree | `El::role`, `El::label`, `Runtime::accessibility_json` | passed |
| Text measurement | `rune::text::measure` | passed |

Not yet checked: speed, keyboard focus within a drawing, native screen readers, other platforms.

Build time of the same trial, in the development container (8 cores, 10 GB memory, 6 parallel jobs,
Rune's sources already downloaded):

| Settings | Crates | Cold build | Rebuild after a test change |
|---|---|---|---|
| Rune's default features, full debug information, GNU `ld`, memory swapping | 98 | 24 min 35 s | 19 to 28 s |
| Only the needed features | 48 | 6 min 10 s | not measured |
| Needed features with accessibility, dependencies without debug information, `lld` | 51 | 2 min 26 s | 1.8 to 2.3 s |

The settings were changed together, so the table shows their combined effect. They are ADR-0007 and
`RKA-076` to `RKA-080`. With them, build time no longer argues for a second crate (ADR-0002).

## Risks

| Risk | Level | Response |
|---|---|---|
| Rune changes often and promises no stability | medium | one pin, a narrow render module, a model layer without Rune |
| Eighteen new modules raise the time of a full build | medium | features stay separate; the build budget is measured again before v1.0.0 |
| Touch works in tests and not on a device | medium | mobile stays investigated until the gallery ran on one (`RKE-046`) |

Section 11 has the further risks of the whole crate.

## Open points

None.

## Release and rollback

Existing users have to do nothing: the new features are off by default. One is taken back by removing it with its modules;
no older module needs them.

## 11. Risks and technical debt

| Risk | Effect | Answer |
|---|---|---|
| Rune changes often and promises no stability | Upgrades cost time | One pin, a narrow render module, a model layer without Rune |
| Rune is not on crates.io | No registry release | Git tags; E5 waits for upstream |
| Building Rune needs much memory and time | Slow checks in small containers | Lean features, dependencies without debug information, `lld`, `target/` in the workspace (ADR-0007); a build budget (`RKA-080`) |
| Performance targets are unmeasured | A target may be out of reach | Spike F-03 before the engine is specified; a new version of this specification if a target changes |
| Supported means: builds and headless tests pass (`RKA-079`) | Faults of one platform (graphics drivers, screen readers, browser events) can reach users | Native inspection where a machine is available (`RKA-053`); a reproducer and a test for each reported fault |
| Drawing 3D through Rune's compositor was tried only on a software renderer | 3D may be slow or incomplete on real GPUs | A trial on the reference desktop before the scene package is specified |
| Rune calls its web target experimental | Some features may not build or work in a browser | Platform trial in E0; the capability matrix shows web status per capability |
| Cross-building for macOS and Windows from Linux may fail where a dependency compiles C code | `RKA-079` cannot be shown in the container | Platform trial in E0 finds out; otherwise build on the owner's Mac |
| The build folder is in the folder shared with the host | Builds may be slower than measured | Measure against `build_budget` in E0 |
| Rune's table may not fit every grid need, such as several sort columns in the header | Extra work in the grid | Check in the inventory F-01 before the grid is specified |
| The built-in time zone database ages | Wrong future offsets | Update it with every release |

## Decisions for the owner

Answered by the owner on 2026-12-20.

| No. | Question | Decision |
|---|---|---|
| A1 | One crate, with a model layer kept free of Rune by a check? | yes (ADR-0002) |
| A2 | Releases as Git tags until Rune is on crates.io? | yes (ADR-0003) |
| A3 | Is the style budget right: one team, life of over three years? | yes (ADR-0001) |
| A4 | Which machine is the reference desktop? | MacBook Air 15-inch, M2, 2023, 16 GB memory, built-in display (completed 2026-12-22) |
| A5 | `jiff` as the time library? | yes (ADR-0006) |
| A6 | The story catalogue as the feature `stories` of the crate? | yes |
| A7 | Lean build settings and `lld`, with a budget of 5 minutes cold and 10 seconds for a rebuild? | yes, with the build folder in the workspace instead of a volume (ADR-0007) |

Answered by the owner on 2026-12-21.

| No. | Question | Decision |
|---|---|---|
| A8 | Our own plot engine on Rune's shapes, shared by charts and planning, instead of a charting library? | yes (ADR-0004) |
| A9 | The host owns all data and state; views only propose changes? | yes (ADR-0005) |

Answered by the owner on 2026-12-22.

| No. | Question | Decision |
|---|---|---|
| A10 | Scenes, simulation and games in this product? | yes, without conflict with the other areas (ADR-0008) |
| A11 | WebGL2? | removed; WebGPU with CPU fallback |

Answered by the owner on 2026-12-25.

| No. | Question | Decision |
|---|---|---|
| A12 | Color themes in this crate, in a second crate or in a repository of their own? | in this crate, behind a feature |
| A13 | Does the projectious.work theme know this crate, or this crate the theme? | this crate knows the theme (ADR-0009) |

Answered by the owner on 2026-12-29.

| No. | Question | Decision |
|---|---|---|
| A14 | Build all areas of the roadmap at once, for desktop and mobile? | yes |
