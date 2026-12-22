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
- **GAL-005** When the user drags a Gantt bar on the page `plot` or moves it with a button, the gallery SHALL
  accept or reject the proposal as the switch of `gantt_switch` says, and SHALL show the last proposal and the
  decision as text.
- **GAL-006** The page `video` SHALL play the clip of `clip` with Rune's `Player`, muted and only after the
  user starts it or the standard test does, with the controls of `clip.controls`. If the clip cannot be played, or the
  platform is not in `clip.platforms`, then the page SHALL show the text of `clip.failure`.
- **GAL-007** A page of a capability area without a component SHALL show the notice of `planned_notice` with
  its roadmap items, and no placeholder component.
- **GAL-008** The gallery SHALL offer the appearances and apply the selected one to every visible part at once,
  without losing the zoom of a plot.
- **GAL-009** Every page, control and navigation entry SHALL be usable by keyboard alone and SHALL have the
  role and name of `accessibility`.
- **GAL-010** The gallery SHALL take colors, sizes and fonts only from the selected `Kit`.

## Recordings

- **GAL-031** The native gallery SHALL accept the options of `recording.option`. With `--record` it SHALL record
  from the first frame until it is closed or `GAL-035` or `GAL-037` ends it. An invalid option or value SHALL
  be a usage error: usage on standard error, exit 2, no window.
- **GAL-032** In a browser, the gallery SHALL show the controls of `recording.controls` on every page. "Save
  recording" SHALL offer the finished recording as a download.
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
- **GAL-040** Tests SHALL check the lines and the summary of a recording from given frames and events, through the
  items of `test_entry`. Headless tests SHALL also check that a page change, an appearance change, a plot button
  and an accepted and a rejected proposal are recorded.
- **GAL-013** The headless tests SHALL write one PNG per page and appearance to the folder of `snapshots`.

## Documentation

- **GAL-023** `docs/gallery.md` SHALL explain, in at most five steps each, how to open the gallery in the browser
  and as a Mac application, and how to make a recording in each and hand it to an agent.

## Security and data

- **GAL-024** The scripts SHALL write only under `target/`, which Git ignores.
- **GAL-025** `scripts/build-macos.sh web` SHALL listen only on the loopback address.
- **GAL-026** The gallery SHALL show synthetic data only, and SHALL send no request except, in the browser, for
  its own files. The clip SHALL be made from the gallery's own pictures.
- **GAL-041** The gallery SHALL write no user name, host name, serial number, network address or path into a
  recording, and SHALL apply `recording.redaction`. The text of `--host` is written as given; its usage text
  SHALL say so. A recording SHALL leave the device only when a person passes it on.

**External surfaces and trust boundaries (*STRIDE*):** the gallery is a local review tool with built-in data
and no untrusted input. The local web server could disclose files to others on the network; `GAL-025` prevents
that, and it serves only `web.folder`. A tampered tool could change a build; the scripts install nothing and
name the official sources. A recording could disclose more about a computer than intended; `GAL-041` limits it
to its model, its capabilities and the use of the gallery, and it is plain text that a person can read first.

**Data and class:** synthetic data, the source code of this public repository, and recordings, which describe a
computer model and not a person; class public. **Retention:**
build output and recordings under `target/`, removed with that folder; downloaded recordings until the person
deletes them. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-018` (no cryptography).
