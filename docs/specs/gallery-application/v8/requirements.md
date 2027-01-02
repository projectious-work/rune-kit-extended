# gallery-application: requirements (feature, v8)

Normative, *EARS* style. IDs `GAL-NNN` are unique in this slug and never reused. Names, pages, commands and
texts are in `interfaces.toml`, which prevails for those values. **Catalog** means
`docs/specs/rune-kit-extended-architecture/v9/interfaces.toml`. **The gallery** is the example `gallery` of
the catalog (`RKA-002`, `RKA-053`). **Page** and **appearance** are entries of `page` and `appearance`. **The
Mac** is the reference desktop (`RKA-048`).

## The application

- **GAL-001** The gallery SHALL be the Cargo example of `example`, built with every feature of the catalog.
  It SHALL build as a native window application and for `wasm32-unknown-unknown`.
- **GAL-002** The gallery SHALL show a navigation of the pages below the headings of `group`, in the order of `page`,
  those of `standard_page` included, each page with an icon, and the open page beside it. The page `start` SHALL be open
  at start.
- **GAL-003** The page `overview` SHALL show the values of `overview`, among them how the current frame is
  drawn: the native graphics interface, WebGPU or the CPU renderer.
- **GAL-004** The page `plot` SHALL show the scenes of `plot_scene` with the plot view of the rendering trial
  (roadmap item F-03), each with the zoom, pan, hover and drag of that view, the values under the pointer as
  text, and the buttons of `plot_controls`, which do the same by keyboard.
- **GAL-005** When the user drags a Gantt bar on the page `plot` or moves it with a button, the gallery SHALL
  accept or reject the proposal as the switch of `gantt_switch` says, and SHALL show the last proposal and the
  decision as text.
- **GAL-006** The page `video` SHALL play the clip of `clip` with Rune's `Player`, muted and only after the
  user starts it or the standard test does, with the controls of `clip.controls`. If the clip cannot be played, or the
  platform is not in `clip.platforms`, then the page SHALL show the text of `clip.failure`.
- **GAL-007** A page of a capability area without a component SHALL show the notice of `planned_notice` with
  its roadmap items, and no placeholder component.
- **GAL-066** The gallery SHALL offer the themes of `theme_choice` and apply the chosen one, with its fonts, to every visible
  part at once, without losing the state of a page. It SHALL start with `neutral`. A `Kit` that a host sets (`GAL-055`) is
  the one of `neutral`.
- **GAL-074** Below these, the gallery SHALL offer the color themes as `color_theme_choice` says, with a search, and SHALL apply
  the chosen one as `GAL-066` says for those of `theme_choice`.
- **GAL-008** The gallery SHALL offer the choices of `choice` and apply the drawn appearance to every visible
  part at once, without losing the zoom of a plot. With "System" it SHALL follow the computer or browser.
  For a color theme, `color_theme_choice.appearance` says which appearance is drawn.
- **GAL-009** Every page, control and navigation entry SHALL be usable by keyboard alone and SHALL have the
  role and name of `accessibility`.
- **GAL-010** The gallery SHALL take colors and fonts only from the `Kit` of the selected theme and appearance. The
  distances of its own frame and pages SHALL come from the design layer of that `Kit`, by the purposes of `space_use` in
  `design-layer@v5` or, for the margins of a page, by its steps; the sizes of its own areas are constants of the
  example.
- **GAL-055** Every `Kit` that the gallery draws with SHALL come from one function, which a host of the gallery
  can replace (`test_entry`).
- **GAL-042** The `Kit` of the theme `neutral` and of each color theme, in each appearance, SHALL carry the design layer
  (`design-layer@v5`) at the density `Regular`, from which the components take their distances and row heights. A `Kit` that a
  host sets (`GAL-055`) and those of the other themes of `theme_choice` keep the layer and density that they carry. The gallery SHALL offer no choice of
  the density.
- **GAL-043** In each theme and appearance, the edges of fields, boxes, radio buttons and neutral buttons SHALL have a
  contrast of at least 3 to 1, and quiet text of at least 4.5 to 1, on the page and on a card.
- **GAL-063** With the theme `neutral` and the color themes, lines that only separate or frame, such as those of cards, panels, tables and
  the navigation, SHALL have the colors that the `Kit` of the theme has without raised contrast, unless the
  system asks for more contrast.
- **GAL-064** On the pages of the gallery, except inside the examples of `standard_page`, separate controls SHALL stand
  at least `space.related` apart, as `DSL-016` of `design-layer@v5` defines and measures it.
- **GAL-065** At the size of `example.window`, no control SHALL be cut off or reach into the margin of its page, except what
  a scrolling area holds.

## Frame and pages

- **GAL-056** The header SHALL be the window's title bar as `header` says: it keeps clear of the window's buttons
  and moves the window.
- **GAL-057** The navigation SHALL have the search and the options of `navigation`, list the examples of the open
  page below it, keep the line of the open page in sight, and be hidden or shown by its button. In a window
  narrower than 760 points it starts hidden.
- **GAL-058** The page `start` SHALL show what `start_page` says.
- **GAL-080** Every page SHALL begin with the same head, as `page_head` says.
- **GAL-081** Every page SHALL have the margin of `page_head.margin` and, at the same width of the window, the same left edge.
  Content that does not use the whole width SHALL begin at that edge.
- **GAL-082** On a page of `fills_page`, the controls of the gallery SHALL stand in one row that wraps where the room is short:
  choices first, then actions, and what happened last at the end. The settings of the component SHALL stand in one column at its
  right, in blocks with a heading.
- **GAL-083** At the size of `example.window`, the tables of `data-grid` and `data-grid-remote` SHALL show every column without
  scrolling to the side.
- **GAL-084** On the page `plot`, the labels of the axes SHALL stand beside the plot area and cover no data.
- **GAL-059** A component page SHALL be built as `component_page` says. Each of its examples SHALL open alone
  as a subpage. A page of `fills_page` SHALL fill the height of the window and not scroll as a whole.
- **GAL-060** In a browser, the address SHALL name the open page and example as `address` says, and the gallery
  SHALL open the one that the address names at start.

## Component pages

- **GAL-044** The gallery is the host of every component it shows: it SHALL decide about each proposal and apply the
  accepted ones to its own data. No answer SHALL depend on a clock or a network, except the samples of `GAL-054`; where
  a page shows that it waits for a server, a control that the user presses SHALL deliver the answer.
- **GAL-045** The data of the component pages SHALL be made up, built into the gallery and the same on each run.
- **GAL-046** The pages that `sample` names SHALL show its examples with what each lists.
- **GAL-047** On the pages of the group "Forms and patterns", the command palette SHALL open with Ctrl+K or Cmd+K, and
  on `commands` also with its button. It SHALL list the commands of `command_palette`, run the chosen one, open
  the page that it changes and bring the example into view.
- **GAL-048** The page `data-grid` SHALL show the data grid of `grid_page` with its filter bar, column manager
  and controls, and SHALL accept or reject each edit as the switch "Host accepts changes" says. The page
  `data-grid-remote` SHALL show the table of `remote_data`, whose rows arrive in blocks as `remote_does` says.
- **GAL-049** The pages `sparklines`, `charts`, `live`, `price`, `statistical`, `delivery` and `shares` SHALL show what
  `charts_page` lists for each, every chart with what its component offers.
- **GAL-054** The live chart SHALL get its samples by the time of the frames, from no clock or thread of the gallery.
  While its data are stopped or another page is shown, it SHALL cause no frame.
- **GAL-050** The pages of `planning_page.views` SHALL show the project of `planning_page`, each in its view, and
  keep the current task from one to the other. On `planning` the host SHALL answer each proposed change as the
  choice of `host` says, and an accepted change SHALL show in every view.
- **GAL-061** The pages `board` and `pivot` SHALL show what `board_page` and `pivot_page` say. On `board` the host SHALL answer
  each proposed move as `board_page.host` says and give its decision as text.
- **GAL-062** The pages `network` and `capacity` SHALL show what `network_page` and `capacity_page` say, with the plan of the page
  `project` as it is when they open, its accepted changes included.
- **GAL-075** The dashboards of the pages `workbench`, `analytics` and `project` SHALL let a person maximize a panel and show all
  panels again, as `dashboard-layouts@v2` says. The gallery SHALL use neither Alt+Enter nor Escape for itself while a dashboard
  needs them.
- **GAL-076** The page `approvals` SHALL run nothing. For a decision it SHALL show the actions that a host would run, with their
  values; for a refused proposal it SHALL show the reason that the agent gets, marked as such.
- **GAL-077** The example `access` SHALL end an access only when the person answers for the host. Until then the entry SHALL stay
  and say that it is ending.
- **GAL-078** The page `versions` SHALL keep each version that is replaced. A restored version SHALL become a new version at the
  top of the list, with a made-up time and a note that names its source. A version whose content is gone SHALL show the reason and
  SHALL NOT be restored.
- **GAL-051** The page `documents` SHALL show the document of `documents_page` with its outline, search and view. It
  SHALL say which link the user asked to open, and SHALL open none and load no image.
- **GAL-052** The page `workbench` SHALL show the dashboard of `workbench_page`: a grid of customers, with a chart and
  a note that follow the selected customer and never show an outdated answer as that of another.

- **GAL-115** On the page `chemistry`, the field of the example `notation-own` SHALL be drawn after each change. If its text cannot
  be read, then the page SHALL name the fault and its place, and the last drawing SHALL stay.
- **GAL-175** The page `chart-builder` SHALL offer four tables: orders, prices of a share, guests by country and temperatures at
  places. A map that the user chooses SHALL be drawn by the gallery, and names that are no country SHALL be counted.
- **GAL-180** The page `working-together` SHALL show the same document or board in two windows with made-up people. What the user changes
  in one window SHALL show in the other.
- **GAL-181** Each window SHALL show the place and the name of the other person and the list of the people.
- **GAL-182** WHEN the user turns off "Blue Heron is online", the windows SHALL no longer show each other. WHEN the user turns it on again, both
  windows SHALL have the changes of both.
- **GAL-183** Both windows SHALL have their own undo, and SHALL hide the others only for themselves.
- **GAL-184** On a phone the page SHALL show one window at a time, with a choice of the person.

## Changing what a page shows

- **GAL-190** Each page of `editing.text` SHALL have the source text of its drawing beside it, as `edit-beside@v2` says. A valid
  text SHALL change the drawing at once. WHILE a text is not valid, the last drawing SHALL stay, and the page SHALL name the
  mistake and its place.
- **GAL-191** Each page of `editing.values` SHALL have a table with the values of a chart or map beside it. A change in the table
  SHALL change the drawing at once.
- **GAL-192** On each page of `editing.drag` the user SHALL be able to move parts of the drawing with the pointer and, without
  one, with keys or buttons. WHERE the page has a text or a table, it SHALL follow in one step.
- **GAL-193** WHEN a part cannot go to a place, the page SHALL say so, and nothing SHALL change.
- **GAL-194** WHILE something on a page of `editing.reset` was changed, the page SHALL have a button that brings back what stood there at
  start.
- **GAL-195** On the pages `resources`, `capacity`, `network` and `portfolio` the host SHALL apply the proposed changes to the
  data of that page only, and on `data-grid-remote` the made-up server SHALL take them.
- **GAL-196** The page `tikz` SHALL draw the samples of `tikz_page` from their code and name each part of the code that it leaves
  out.
- **GAL-197** The title and the sentence of every page, and the texts that are there to be read, SHALL be able to be selected and
  copied.

## Pages of version 1.1

- **GAL-200** The pages `form-designer`, `talks`, `questions`, `mailbox`, `marks` and `latex` SHALL show what
  `form_designer_page`, `talks_page`, `mailbox_page`, `marks_page` and `latex_page` say; `talks_page` holds for `questions` too.
- **GAL-201** On `form-designer` the gallery SHALL apply each change that the designer proposes, and "Undo" and "Redo" SHALL take
  it back and make it again.
- **GAL-202** The pages `talks`, `questions` and `mailbox` SHALL send nothing, load nothing and open no link. They SHALL say at the
  start that the data are made up, and `mailbox` SHALL say what a host would do with a message, a link or a file.
- **GAL-203** WHEN "Change the text" removes the line that a mark is on, the mark SHALL stay in the list and say that its place is
  gone. The marks on the other lines SHALL stay at their words.
- **GAL-204** The page `latex` SHALL run no program. WHEN the user builds one of the texts of `latex_page.recorded`, it SHALL show
  the recorded page and problems. IF the text is another one, THEN the page SHALL say that the gallery has no LaTeX, and the last
  page SHALL stay.
- **GAL-205** The page `rules` SHALL carry out no rule. A trial run SHALL show what the rule would do and change nothing.
- **GAL-206** The example `programs` of `approvals` SHALL open no way for other programs. Its buttons SHALL hand over what a
  program would send, and the access SHALL be off at the start.

## Standard components

- **GAL-067** The gallery SHALL have a page for each entry of `standard_page`, with the examples listed there. The examples
  SHALL be those of Rune's own gallery with the same identity or, where `theme_example` lists them, those of the theme's kitchen
  sink (`RKA-096`), and SHALL react to pointer and keyboard as there.
- **GAL-068** The pages of `standard_page` SHALL be component pages (`GAL-059`) and SHALL be found by the search, reached by
  address and listed on the start page like the others.
- **GAL-069** The navigation and the start page SHALL show the groups in two parts, with the headings of `part`.
- **GAL-072** Every page that shows components of this library SHALL carry the mark of `mark` at each of its `places`, with the
  sentence of `adds` where `places` says so. No other page SHALL carry it. The mark SHALL be a text, not a color
  alone, and SHALL be part of the accessible names that `mark.name` says.
- **GAL-073** The start page SHALL explain the mark as `mark.legend` says, and the search SHALL find the marked pages as
  `mark.search` says.
- **GAL-070** Each table and list of a standard example SHALL show its rows, and each example SHALL fit into its frame at the
  size of `example.window`, except what a scrolling area holds.
- **GAL-071** Standard examples SHALL take icons only from Rune Kit and from the theme's package, SHALL load nothing from a
  network, and SHALL report the target of a link instead of opening it.

## Recordings

- **GAL-031** The native gallery SHALL accept the options of `recording.option`. With `--record` it SHALL record
  from the first frame until it is closed or `GAL-035` or `GAL-037` ends it. An invalid option or value SHALL
  be a usage error: usage on standard error, exit 2, no window.
- **GAL-032** In a browser, the gallery SHALL show the controls of `recording.controls` on every page, at the
  foot of the navigation or, while that is hidden, in a footer. "Save recording" SHALL offer the finished
  recording as a download.
- **GAL-033** A recording SHALL be a text file of the lines of `recording.line`, in the order in which they
  happened. A value that the platform does not give SHALL be `null`, never an estimate.
- **GAL-034** The gallery SHALL record every event of `recording.event`, and the last line SHALL hold the
  figures of `recording.summary`.
- **GAL-035** The standard test SHALL play the steps of `standard_test` with the same data and times on every
  platform. After its last step the recording SHALL end; the native gallery SHALL then quit with 0.
- **GAL-036** The native gallery SHALL write each line within 1 s, so that a recording is usable up to a crash,
  and SHALL NOT overwrite a file. If the file cannot be written, then it SHALL print the reason and exit
  with 1. In a browser the recording is kept in memory until it is saved.
- **GAL-037** A recording SHALL end at the first limit of `recording.limits`, with the reason in its last line.
- **GAL-038** While it records, the gallery SHALL show the text of `recording.indicator`. While it does not, it
  SHALL collect nothing.
- **GAL-039** The command `record` of `scripts/build-macos.sh` SHALL start the native gallery with `--record`, a new
  file as `recording.mac_file` names it and the host text of `recording.mac_host`, pass on `--standard-test`,
  and print the path of the file at the end. If the gallery fails, then the script SHALL still print the path,
  and exit with 1.

## Browser build

- **GAL-027** `scripts/build-web.sh` SHALL build the gallery in the development container into the folder of
  `web.folder`: static files that need no server program, including the clip.
- **GAL-028** If a tool of `web.tools` is missing or has another version, then `scripts/build-web.sh` SHALL
  exit with 1 and print the tool and the command that installs it.
- **GAL-079** `scripts/build-web.sh` SHALL put the files of `web.notices` into `web.folder`, each with what is said there. If a crate of
  the build has no license text, then the script SHALL exit with 1 and name the crate.
- **GAL-085** The browser build SHALL work from any folder of a web server and load nothing from outside of that folder.
- **GAL-029** Where the browser has no WebGPU, the gallery SHALL work with Rune's CPU renderer, except that
  the page `video` MAY show `clip.failure`.

## Script for the Mac

- **GAL-018** `scripts/build-macos.sh` SHALL run on the Mac and have the commands of `macos.command`. Without a
  command it SHALL print its usage and exit with 2.
- **GAL-019** Before each command, the script SHALL check every entry of `macos.prerequisite` that the command
  needs, print one line for each, and for each missing one the line of `macos.output.missing` with its fix. If
  one is missing, then the script SHALL exit with 1 and build nothing.
- **GAL-030** The script SHALL install nothing and change no setting of the Mac.
- **GAL-020** When a build fails, the script SHALL print the last 40 lines of the build log and the path of the
  whole log, and exit with 1.
- **GAL-021** The command `web` SHALL serve `web.folder` on the address of `web.address` until it is stopped,
  and open it in the default browser. If the folder is missing, then it SHALL say that the agent builds it in
  the container, and exit with 1.
- **GAL-022** Native builds SHALL use the build folder of `macos.build_folder`, so that the container's builds
  stay untouched.

## Tests

- **GAL-011** Headless tests of the gallery SHALL run in `cargo test` without a window or GPU and SHALL check,
  for every page in every theme of `theme_choice` and appearance, that it renders and has the roles and names of
  `accessibility`. For each color theme they SHALL check the start page and, on its `Kit`, the contrasts of `GAL-043`.
- **GAL-012** Headless tests SHALL reach every page by keyboard alone, zoom a plot with its buttons, and move
  a Gantt bar by drag and by button, each once with an accepting and once with a rejecting host.
- **GAL-040** Tests SHALL check the lines and the summary of a recording from given frames and events, through the
  items of `test_entry`. Headless tests SHALL also check that a page change, an appearance change, a plot button
  and an accepted and a rejected proposal are recorded.
- **GAL-013** The headless tests SHALL write one PNG per page, theme of `theme_choice` and appearance to the folder of `snapshots`.

## Documentation

- **GAL-023** `docs/gallery.md` SHALL explain, in at most five steps each, how to open the gallery in the browser
  and as a Mac application, and how to make a recording in each and hand it to an agent.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Interaction capability: accessibility | edges of controls at least 3 to 1, quiet text at least 4.5 to 1, in each theme and appearance | `GAL-043` |
| Interaction capability: operability | every page and control by keyboard alone | `GAL-009` |
| Reliability: recoverability | a recording holds everything up to 1 s before a crash | `GAL-036` |
| Security: confidentiality | 0 requests to other computers | `GAL-026` |

## Security and data

- **GAL-024** The scripts SHALL write only under `target/`, which Git ignores.
- **GAL-025** `scripts/build-macos.sh web` SHALL listen only on the loopback address.
- **GAL-026** Apart from what the user types or pastes and the names of files that the user drops or chooses, the gallery SHALL show synthetic data only, and SHALL send no
  request except, in the browser, for its own files. The clip SHALL be made from the gallery's own pictures.
- **GAL-110** The page `chess` MAY show moves and names of players from before 1900 beside synthetic data. The comments SHALL be written for
  the gallery.
- **GAL-041** The gallery SHALL write no user name, host name, serial number, network address or path into a
  recording, and SHALL apply `recording.redaction`. The text of `--host` is written as given; its usage text
  SHALL say so. A recording SHALL leave the device only when a person passes it on.
- **GAL-053** Text that the user types or pastes into a component page, and the names of files that the user drops or chooses
  there, SHALL stay in memory. The gallery SHALL write them neither into a recording nor into a file, and SHALL send them
  nowhere. It SHALL NOT read the content of such a file.

**External surfaces and trust boundaries (*STRIDE*):** the gallery is a local review tool with built-in data. Its
only input from outside is what the user types or pastes and, on the page `forms`, the names and sizes of files that the user
drops or chooses (`GAL-053`); a paste on the pages `data-grid` and `workbench` goes to
their grid, which checks each value. Copying in a grid or a document writes to the clipboard on the user's command.
The built-in document holds links and an image address as samples; `GAL-051` keeps them unused. The local web
server could disclose files to others on the network; `GAL-025` prevents that, and it serves only `web.folder`. A
tampered tool could change a build; the scripts install nothing and name the official sources. A recording could
disclose more about a computer than intended; `GAL-041` limits it to its model, its capabilities and the use of the
gallery, and it is plain text that a person can read first.

**Data and class:** synthetic data, the source code of this public repository, and recordings, which describe a
computer model and not a person; class public. **Retention:**
build output and recordings under `target/`, removed with that folder; downloaded recordings until the person
deletes them. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-018` (no cryptography).
