# rune-kit-extended-architecture: overview (architecture, v1)

Non-normative. The structure follows *arc42*; sections without content are left out. Requirements
(`RKA-NNN`) are in `requirements.md`, names and values in `interfaces.toml`. This version follows the
repository briefing of 2026-12-20, which replaced the earlier combined briefing.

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

**Which packages exist, and who depends on whom?** C4 containers; here a container is a Cargo package. An
arrow means "depends on". Dashed boxes are outside this repository.

```mermaid
flowchart TD
    HOST["Host application"]
    GAL["rune-kit-extended-gallery<br/>story catalogue and gallery<br/>(RKA-002, RKA-063)"]
    THEME["A theme's gallery<br/>(RKE-070)"]
    VIEW["rune-kit-extended<br/>views, tokens, rendering<br/>(RKA-004)"]
    CORE["rune-kit-extended-core<br/>models, algorithms<br/>(RKA-003)"]
    KIT["rune, rune-headless, rune-kit<br/>one revision (RKA-009)"]
    JIFF["jiff<br/>(RKA-037)"]
    HOST -->|"features chosen by the host"| VIEW
    THEME -->|"renders stories with its own Kit, by tag"| GAL
    GAL -->|"all features"| VIEW
    VIEW -->|"re-exports"| CORE
    VIEW -->|"components and drawing"| KIT
    CORE -->|"dates and zones"| JIFF
    classDef ext stroke-dasharray: 5 5
    class HOST,KIT,JIFF,THEME ext
```

*Text alternative:* host and gallery depend on the view crate. A theme's gallery depends on the story
catalogue, never the other way round. The view crate depends on the core crate and on Rune. The core
crate depends on `jiff` and never on Rune.

### 5.2 Modules

**Which modules may use which?** C4 components of both crates. An arrow means "may depend on". Left out for
legibility: `core.base`, `view.tokens` and `view.messages`, which most modules use. The full list is
`module.depends_on` (`RKA-005`).

```mermaid
flowchart TD
    subgraph V["rune-kit-extended"]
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
    subgraph C["rune-kit-extended-core"]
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

*Text alternative:* charts and planning each use their own core model and share the render module and the
plot engine. They do not know each other. Grid, document, graph and workbench are independent of both.
Only the embed module joins documents with charts and planning. Grid and charts use the export module
only when the `export` feature is on (dashed arrows).

## 6. Runtime view

**What happens when a user moves a task?** Sequence across host, view and engine; solid arrows are calls,
dashed arrows are results.

```mermaid
sequenceDiagram
    participant U as User
    participant R as Rune
    participant G as GanttView
    participant P as core.plot and core.plan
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
| Tokens | `RKA-038` to `RKA-040`; schema here, values in the theme |
| Untrusted input | `RKA-055` to `RKA-060`, `limit`, `policy` |
| Accessibility | `RKA-045`, `RKA-046` |
| Theme handoff | `RKA-061` to `RKA-064`, `RKA-073`, `RKA-074`; `compatibility.toml`, `docs/token-contract.md`, story catalogue |
| Extension | `RKA-067`, list in `extension_point` |
| Cargo features | names as proposed by the briefing; `workbench` and `embeds` added; default set empty |

## 9. Decisions

| ADR | Decision |
|---|---|
| ADR-0001 | Modular monolith as architecture style |
| ADR-0002 | A core crate without Rune |
| ADR-0003 | One pinned Rune revision, releases as Git tags |
| ADR-0004 | Own plot engine on Rune's shapes |
| ADR-0005 | The host owns state; views emit proposals |
| ADR-0006 | `jiff` with a built-in time zone database |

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

Not yet checked: speed, keyboard focus within a drawing, native screen readers, other platforms. The cold
build took 24.5 minutes and more than 1 GB of memory per large crate, which supports ADR-0002.

## 11. Risks and technical debt

| Risk | Effect | Answer |
|---|---|---|
| Rune changes often and promises no stability | Upgrades cost time | One pin, a narrow render module, a core without Rune |
| Rune is not on crates.io | No registry release | Git tags; M5 waits for upstream |
| Building Rune needs much memory and time | Slow checks in small containers | Core tests without Rune; fewer parallel jobs; larger machine for view tests |
| Performance targets are unmeasured | A target may be out of reach | Spike F-03 before the engine is specified; a new version of this specification if a target changes |
| No native macOS or Windows host in the development container | Tier 1 cannot be shown there | Owner provides hosts for release checks (`RKA-053`) |
| Rune's table may not fit every grid need, such as several sort columns in the header | Extra work in the grid | Check in the inventory F-01 before the grid is specified |
| The built-in time zone database ages | Wrong future offsets | Update it with every release |

## Decisions for the owner

| No. | Question | Draft assumes |
|---|---|---|
| A1 | Two crates, with a core that does not need Rune? The briefing prefers one crate unless an accepted ADR shows the split is needed. | yes (ADR-0002) |
| A2 | Releases as Git tags until Rune is on crates.io? | yes (ADR-0003) |
| A3 | Is the style budget right: one team, life of over three years? | yes (ADR-0001) |
| A4 | Which machine is the reference desktop? | open; must be named before F-03 measures |
| A5 | `jiff` as the time library? | yes (ADR-0006) |
| A6 | The story catalogue as a third package, released by tag, so that a theme can render stories? | yes |
