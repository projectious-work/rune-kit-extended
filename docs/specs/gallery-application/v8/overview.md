# gallery-application: overview (feature, v8)

Informative. The requirements and the interface catalog are normative.

## Goal

At every stop point the owner tries what exists, in a browser or as a Mac application, and decides from what
they see instead of from reports.

## What this feature delivers

- One example, `gallery`, that builds for the browser and as a native application.
- A small website in the window: a title bar with size and appearance, a navigation in groups with search, a start
  page with tiles, and component pages whose examples also open alone.
- Under the hood: the values of the build, a plot page with zoomable lines, bars, points, candles and draggable
  Gantt bars, and a video page.
- A choice of themes: neutral, and the projectious.work theme with Navy Dark or Deep Dark.
- 38 pages with 214 examples of Rune's standard components: 191 from Rune's own gallery and 23 from the kitchen sink of
  `rune-theme-projectious`, for components that Rune's gallery does not show. So this gallery holds everything that the kitchen
  sink of the theme shows, which has the standard components only.
- A mark, "Extended", on every page with components of this library, with a sentence that says what they add to Rune.
- Pages by topic for the components that exist: workbenches, forms, properties, navigation, command palette,
  states, the data grid with local and remote rows, charts, planning in four views with editing, and documents.
- A page for every feature up to version 1.0: panels to dock, a ribbon, notifications, activity and first steps; an AI conversation
  and phone layouts; task list and budget; editors for Markdown and blocks, export, print, files, pictures and paged documents;
  networks, node editor, log and services; ten more pages of charts, and maps; appointments, bookings, portfolio and project files.
- Editing on almost every page: a source text or a table of values beside the drawing, and parts that move by a drag or by keys.
- Pages for what version 1.1 adds: a form designer, rules, conversations of a team, questions and answers, a mailbox, marks on any view
  and LaTeX with its problems at the line; and commands from other programs beside the actions of agents.
- Dashboards whose panels can fill the whole dashboard for a while.
- The color themes of `color-themes` in the choice of themes, with a search.
- One layout for all pages: the same head, margin and left edge, one row of controls, settings at the right.
- One notice, "Scenes and simulation", for the area that has no component.
- `scripts/build-web.sh` for the container, and `scripts/build-macos.sh` for the Mac with the commands
  `check`, `web`, `gallery`, `record` and `trial`. It checks everything first and says how to install what is missing.
- Recordings: a switch in the browser and `--record` on the command line write frame times, the computer,
  processor and memory use and an event log to a text file. A standard test makes computers comparable.
- Headless tests of every page, with pictures an agent can look at.

## Design notes

- **Browser first.** The owner needs no Rust for it. A trial on 2026-12-22 built Rune's `web-hello` in the
  container: 310 s cold, 9.2 MB with gzip. It was not opened in a browser yet.
- **The Mac application matters for speed.** Frame times count only there (F-03).
- **Recordings are not the evidence of F-03.** Its measuring program decides whether a speed target is met. A
  recording shows how the whole gallery behaves on any computer, browsers included. It counts the processor's
  work per frame and the gaps between frames, not the moment a frame reaches the display.
- **Browsers tell little about the computer.** They give the browser's name, the number of processors and
  perhaps the graphics adapter, but no memory use and no refresh rate.
- **The recording interfaces were tried.** On 2026-12-22 a prototype with Rune's frame report, the save dialog,
  `procwatch` and `web-sys` passed `cargo check` for Linux and `wasm32`; it was not run.
- **The pages are small applications.** They show the components as a host uses them, not the story catalogue.
- **A page says what exists.** A built page has no notice for the parts of its area that are not built yet.
- **The gallery raises the contrast where it counts.** Edges of controls and quiet text are made stronger; lines that only
  separate stay quiet. Version 2 raised all lines, which made every card and table look boxed in.
- **Distances come from the design layer.** On 2026-12-25 the pages set about 100 distances of their own, so neither the
  density nor a theme reached them. With this version both do, and a theme repository can show the gallery in its look.
- **Without WebGPU** Rune draws on the CPU. Rune draws video with WebGPU, so the video page may only show its
  message there.
- **The manifest was tried.** On 2026-12-22 an example with these Rune features, revision `24916ef`, passed
  `cargo check` for Linux and `wasm32`. The Mac was not tried: the container has no Mac target.

- **Two kinds of pages.** Tools such as tables, plans and boards fill the window; everything else is a page of examples. Both
  begin with the same head, so that nothing jumps from page to page.
- **Network and capacity take the plan of the project.** So a person sees that several views show the same plan.
- **Color themes are drawn on one page only in the tests.** All pages in 75 themes would be thousands of pictures; the stories of
  `color-themes` already show each theme.
- **One specification, although it has more than 80 requirements.** Its pages share the frame, the head, the themes and the
  recordings, and one test entry; a split would repeat them.
- **Two ways to the same change.** A text or table is exact and works without a pointer; a drag is quick. Both change the same data,
  so neither can fall behind the other.
- **The new pages have no one on the other side.** Messages, mail, LaTeX and other programs need a service. The gallery answers in its
  place with made-up or recorded data, and says so on the page.
- **One application, not two.** The gallery already has navigation, search, start page and subpages like the kitchen sink of
  the theme. A second application would need all of it again.
- **Own components first.** They are what this repository is about; the standard ones serve comparison.
- **The mark is quiet.** A trial on 2026-12-25 showed it filled in the accent color first: 21 red badges looked like warnings. With
  more than 60 pages an edge and a text in that color, on every line of the navigation, was still too much (review of 2026-12-30). The
  mark is now grey and stands at the head of a page only; the headings of the navigation say where a page belongs, and the
  accessible name of its line has the whole word.
- **Groups that open and close.** More than 100 pages in one list hide each other. One group is open at a time, unless the
  reader opens more.
- **The mark means the page, not each part.** The buttons and fields inside of a marked page are Rune's own.
- **Copied, not shared.** Rune's handlers know one type of application state, so the examples of another application cannot
  be put into this one as a library. A trial on 2026-12-25 took about 7,800 lines of examples over almost unchanged; every
  page was drawn in both themes, and a switch reacted. Two tables showed no rows; the theme repository has solved that. The 23
  examples of the theme's kitchen sink were not part of the trial; they run there on the same Rune revision.

## Scope and non-goals

In scope: the gallery with its pages, its choice of themes, its recordings and its build scripts. Not in scope:

signing for distribution, Windows and Linux applications, an Intel Mac build, pages for the story catalogue
and a control for the density. How the documentation site offers the gallery is described by `gallery-on-site`.

## Success criteria

- The owner sees at a glance which components come from this library and what they add.
- The owner finds each standard component of Rune and each component of this product in one application.
- Changing the theme changes every visible part at once and loses nothing.
- Each page is drawn by a test in each theme of `theme_choice` and appearance, and the start page in each color theme, without a
  cut-off control.

## Assumptions and dependencies

- The features of the new pages are implemented as their own specifications say, and `color-themes@v2` too.
- `projectious-theme@v2` is implemented, and the theme is there in a version without a dependency on this crate.
- The examples of Rune's gallery at the pinned revision and those of the theme's kitchen sink, both under the MIT license.
- The distances of `design-layer@v5` are implemented in the gallery.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Extend the gallery | a second application as kitchen sink | navigation, search, start page and subpages would exist twice |
| Copy Rune's examples | use Rune's gallery as a library | its handlers know one type of application state |
| Own components first, Rune's below | Rune's first | this repository is about the own ones |
| A mark with a sentence on each own page | headings of the two parts alone | an open page or a search result did not show where it comes from |
| Three entries for the theme, light and dark apart | one entry for each appearance | light, dark and system stay one choice for every theme |
| One contract with 104 requirements, where 80 are advised (`SPL-049`) | one for each part of the frame | pages, search and navigation share one state |

## Risks

| Risk | Level | Response |
|---|---|---|
| 38 more pages make the gallery slower to build and to load | low | the build of the pages is part of the budget that `RKA-080` measures |
| Fonts do not change while the gallery runs in a browser | medium | tried in headless tests only; checked in a browser before the release |
| Some examples of Rune do not fit into the frame | low | a test looks at each; two tables are known, and the theme's repository has solved them |

## Open points

None.

## Release and rollback

The gallery is an example, so users of the library have nothing to do. Addresses of existing pages stay valid. The pages and the
choice can be removed without a change in the library.

## Decisions by the owner

| Date | Question | Decision |
|---|---|---|
| 2026-12-21 | Where is the Mac application built? | on the Mac, by a script |
| 2026-12-22 | Browser or native? | both: browser for every stop, native where speed matters |
| 2026-12-22 | Prerequisites on the Mac? | the script checks them first and explains what to install |
| 2026-12-22 | Measuring on other computers? | a command line switch, and a switch in the browser, record speed, computer and events for the agent |
| 2026-12-25 | Look of the gallery? | distances from the design layer, density `Regular`; then page layouts and chart colors |
| 2026-12-25 | Which standard components? | all that the kitchen sink of the theme shows |
| 2026-12-25 | How does one see what this product adds? | its elements are marked in the gallery |
| 2026-12-29 | When are the new features built? | in parallel and as soon as possible, all in v0.2.0 if they are done quickly |
| 2026-12-31 | What can be changed in the gallery? | everything in some form: text and data tables beside the drawings, and dragging in the drawings too |
| 2027-01-02 | What comes with version 1.1? | marks and LaTeX, commands from other programs, and the form designer, rules, messages and mailbox of issues 261 to 264 |
| 2026-12-25 | What does the gallery show? | a kitchen sink like that of `rune-theme-projectious`, extended by the components of this product, with that theme as a choice |
