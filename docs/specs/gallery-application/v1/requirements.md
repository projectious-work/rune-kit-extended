# gallery-application: requirements (feature, v1)

Normative, *EARS* style. IDs `GAL-NNN` are unique in this slug and never reused. Names, pages, commands and
texts are in `interfaces.toml`, which prevails for those values. **Catalog** means
`docs/specs/rune-kit-extended-architecture/v2/interfaces.toml`. **The gallery** is the example `gallery` of
the catalog (`RKA-002`, `RKA-053`). **Page** and **appearance** are entries of `page` and `appearance`. **The
Mac** is the reference desktop (`RKA-048`).

## The application

- **GAL-001** The gallery SHALL be the Cargo example of `example`, built with every feature of the catalog.
  It SHALL build as a native window application and for `wasm32-unknown-unknown`.
- **GAL-002** The gallery SHALL show a navigation list of the pages, in the order of `page`, and the selected
  page beside it. The page `overview` SHALL be selected at start.
- **GAL-003** The page `overview` SHALL show the values of `overview`, among them how the current frame is
  drawn: the native graphics interface, WebGPU or the CPU renderer.
- **GAL-004** The page `plot` SHALL show the scenes of `plot_scene` with the plot view of the rendering trial
  (roadmap item F-03), each with the zoom, pan, hover and drag of that view, the values under the pointer as
  text, and the buttons of `plot_controls`, which do the same by keyboard.
- **GAL-005** When the user drags a Gantt bar on the page `plot` or moves it with a button, the gallery SHALL accept or reject the
  proposal as the switch of `gantt_switch` says, and SHALL show the last proposal and the decision as text.
- **GAL-006** The page `video` SHALL play the clip of `clip` with Rune's `Player`, muted and only after the
  user starts it, with the controls of `clip.controls`. If the clip cannot be played, or the
  platform is not in `clip.platforms`, then the page SHALL show the text of `clip.failure`.
- **GAL-007** A page of a capability area without a component SHALL show the notice of `planned_notice` with
  its roadmap items, and no placeholder component.
- **GAL-008** The gallery SHALL offer the appearances and apply the selected one to every visible part at once,
  without losing the zoom of a plot.
- **GAL-009** Every page, control and navigation entry SHALL be usable by keyboard alone and SHALL have the
  role and name of `accessibility`.
- **GAL-010** The gallery SHALL take colors, sizes and fonts only from the selected `Kit`.

## Browser build

- **GAL-027** `scripts/build-web.sh` SHALL build the gallery in the development container into the folder of
  `web.folder`: static files that need no server program, including the clip.
- **GAL-028** If a tool of `web.tools` is missing or has another version, then `scripts/build-web.sh` SHALL
  exit with 1 and print the tool and the command that installs it.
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
  for every page in every appearance, that it renders and has the roles and names of `accessibility`.
- **GAL-012** Headless tests SHALL reach every page by keyboard alone, zoom a plot with its buttons, and move
  a Gantt bar by drag and by button, each once with an accepting and once with a rejecting host.
- **GAL-013** The headless tests SHALL write one PNG per page and appearance to the folder of `snapshots`.

## Documentation

- **GAL-023** `docs/gallery.md` SHALL explain, in at most five steps each, how to open the gallery in the browser
  and as a Mac application.

## Security and data

- **GAL-024** The scripts SHALL write only under `target/`, which Git ignores.
- **GAL-025** `scripts/build-macos.sh web` SHALL listen only on the loopback address.
- **GAL-026** The gallery SHALL show synthetic data only, and SHALL send no request except, in the browser, for
  its own files. The clip SHALL be made from the gallery's own pictures.

**External surfaces and trust boundaries (*STRIDE*):** the gallery is a local review tool with built-in data
and no untrusted input. The local web server could disclose files to others on the network; `GAL-025` prevents
that, and it serves only `web.folder`. A tampered tool could change a build; the scripts install nothing and
name the official sources.

**Data and class:** synthetic data and the source code of this public repository; class public. **Retention:**
build output under `target/`, removed with that folder. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-018` (no cryptography).
