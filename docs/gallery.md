# The gallery

The gallery shows every part of rune-kit-extended that exists so far. It runs in a browser and as
a Mac application. It can record how well it performs; hand that file to the agent.

The commands are for the Mac, in Terminal, in your checkout of this repository. First run
`scripts/build-macos.sh check`; it names everything that is missing and the command that fixes it.

The documentation site has a gallery too, at
<https://projectious-work.github.io/rune-kit-extended/gallery/>, as of the last time the site was published.

## Find your way

The start page has a tile for each page; the navigation beside it lists the same pages in groups and
has a search. An example of a page opens alone with **Open**. The header hides or shows the
navigation, changes the size (also Ctrl or Cmd with plus, minus and zero) and chooses System, Light
or Dark. In a browser the address names the open page, so that you can send someone a link.

## Workbenches to start from

The group **Workbenches** has four pages: **Customers**, **Analytics**, **Project** and **Report**. The last three are
each one file, `examples/gallery/bench_<name>.rs`. To start an application from one, copy the file, keep its state in
yours, implement the two methods of its `Host` trait and call its `view`. The head of each file says which parts it
uses, where your data go in and which events it answers. **Commands** (Ctrl-K or Cmd-K) lists the main actions.

## Where the newer parts are

- **Delivery charts** (group Charts, `#delivery`): burn-down with the records it left out, burn-up, cumulative flow,
  cycle time and throughput of a made-up team. One example alone: `#delivery/flow`.
- **Plan** (group Planning, `#planning`): create, rename, delete and arrange tasks by drag, buttons or keys. On
  **Roadmap** and **Calendar** move tasks and their ends. **Undo** takes steps back, **Reset** brings the plan of the
  start back. On **Resources** and **Capacity** (`#resources`, `#capacity`) drag work to other days or to someone else,
  change its amount, add and remove people. On **Portfolio** (`#portfolio`) drag a project to another time.
- **Drawings** (`#state-machines`, `#circuits`, `#geometry`, `#mind-maps`, `#proofs`, `#feynman`): drag a part to another
  place, or move it with Alt and the arrow keys; the text beside it changes too. An entry of a set goes into another set, a
  concept of a mind map onto another one.
- **Board** (group Planning, `#board`): move cards by drag, buttons or keys. The gallery refuses a move from **To do**
  straight to **Done** and says why; **Undo last move** takes accepted moves back.
- **Network** (group Planning, `#network`): the plan of the **Project** workbench as a network of its dependencies,
  with some tasks and links marked critical. It opens fitted into the window, or at its start where fitting would
  leave no titles. Drag from one box to another to link them; create, rename and delete tasks with buttons or keys.
- **Remote data grid** (group Data and documents, `#data-grid-remote`): change cells and paste; the page holds each edit
  until you let the server store or refuse it.
- **Diagrams** (group Data and documents, `#diagrams`): a flowchart and a sequence from Mermaid text, a text of a kind
  that is not drawn, shown with the reason, and a graph of made-up services whose selected node or link is named above
  it. One example alone: `#diagrams/graph`.
- **Forms** (group Components): below the order form, single inputs for a number with German or English separators
  (`#forms/number`), tags, two lists, a tree whose folders arrive when you press **Host: load folder**, and a place
  for files that only lists their names (`#forms/files`).
- **Form designer** (same group): a registration to change without code. Drag a kind into the form or press it, choose
  a field to see its settings, and turn on **Preview** to fill in the form itself. Fields with made-up answers ask
  before these are lost.

## See it in the browser

1. Ask the agent to build the browser gallery (it runs `scripts/build-web.sh` in the container).
2. Run `scripts/build-macos.sh web`.
3. The gallery opens on <http://localhost:8000>. Press Ctrl-C in Terminal when you are done.

The folder `target/gallery/web` holds the notices of third parties. Pass them on with it.

## Loaded in parts

In a browser the gallery comes in parts. The first file, `app_bg.wasm`, holds Rune, the frame, the start page and the
names of all pages. Each group of the navigation is a file of its own with the views and the state of its pages; what
several groups use is in `shared`. The part of the page you open is loaded first. The others follow while the browser
has nothing to do, unless it asks to save data. Until its part is there, a page says that it is loading; if the part
does not come, it says why and offers **Try again**. The Mac application has everything from the start.

If you add a page:

1. Give it a view and a state as before. Hold a state that costs code in a `Later<…>` field of `Gallery`.
2. Fill the state and name the view in `examples/gallery/brought.rs`, in the part of its group. Examples on a page of
   examples stand in the lists of `examples/gallery/catalog.rs`.
3. Do not name the view or the state's constructor anywhere else. A name in the frame brings the code into the first
   file; `scripts/build-web.sh` stops if that file grows above its limit.
4. Do not read the state of a page from another group, or fill it in both parts. `tests/gallery_loading.rs` opens each
   page with its own part only.

In a browser a page lays out and draws only the examples near the visible part (`examples/gallery/near.rs`, with
Rune's `El::virtualize`). A new page with a list of examples needs nothing for it.

### In your own application

Rune does the splitting, and nothing of it is particular to the gallery:

1. Turn on the feature `split` of `rune` for `wasm32`.
2. Write a function for each part: `#[rune::split("reports")] async fn load_reports() -> &'static Reports`, which
   returns functions of the part, such as its view. Everything that only this function reaches goes into the part.
3. Keep a `rune::split::SplitSlot` for each part in your state. Call `load` when the part is needed and `poll` once per
   frame, and call `rune::split::prefetch_idle()` once the open page is there. `examples/gallery/loading.rs` is a
   complete example.
4. Build with Rune's `scripts/web-build.sh … --split --opt-level none`, with `RUNE_CLI` naming the built `rune-cli`.
   It optimizes for size; with `CARGO_PROFILE_RELEASE_OPT_LEVEL=s` the gallery drew about a tenth faster and its
   first file was a fifth larger.
   If your workspace forbids unsafe code, add `RUSTFLAGS="--cap-lints=warn"` for this build only: the attribute
   allows it for its own glue.

Serve the folder as a whole, and compressed. The names of the parts change with their content, so publish all files of
a build together.

## Run it as a Mac application

1. Run `scripts/build-macos.sh gallery`. The first build takes several minutes.
2. Run the `open …` command of its last line.

## Record in the browser and hand it over

1. Start the browser gallery as above.
2. At the foot of the navigation, press **Run standard test** and wait until the word "Recording" disappears, or turn on
   **Record**, use the gallery and turn it off.
3. Press **Save recording**.
4. Give the agent the saved file `gallery-….jsonl`.

A browser does not tell the gallery which computer it runs on; say so when you hand the file over.

## Record the Mac application and hand it over

1. Run `scripts/build-macos.sh record --standard-test` and leave the window in front until it
   closes by itself. Without `--standard-test`, use the gallery and then close the window.
2. Give the agent the file named in the line `recording ok: …`, in
   `target/gallery/recordings/`.

## What a recording holds

Times of frames, processor time, memory, what you did in the gallery, the version, and a
description of the computer (on a Mac: model, chip, memory, macOS version, display). It holds no
user name, host name, serial number, network address or path. It is written only when you ask for
it, one JSON object per line, and nothing sends it anywhere.

The program itself takes `--record <file>`, `--standard-test` (with `--record`) and
`--host <text>` (with `--record`; at most 200 characters, written into the recording as given).

Two things to keep in mind when you read the figures. A frame that takes longer than half a
second can stand after events that happened later than its time. And the first frame of a new
page or step counts for the one before, because its time is the time it started; so `idle` can
look slow in the standard test.

## Use it by command

`cargo run --example gallery --all-features -- --control /tmp/gallery.sock` lets scripts and agents on your computer open pages, press
buttons and fill fields (`outside-control@v1`). It works in a debug build only. The guide
[Automation](../docs-site/content/docs/automation.md) has the commands, also for a browser.

## The gallery in another look

Another repository, such as that of a theme, can show this gallery with its own Kit. It needs a checkout of this
repository (a submodule will do) and the same revision of Rune, and declares an example like the `gallery` example in
`Cargo.toml`, with its features and dev-dependencies. That example includes `examples/gallery/app.rs` with `#[path]`,
is otherwise a copy of `examples/gallery/main.rs`, and calls `gallery.set_kit(its_kit)` before it runs, where
`its_kit` is a `fn(dark: bool) -> Kit`. Every page draws with that Kit, its distances and density
included. In the list of themes it takes the place of "Neutral".

## The clip

`examples/gallery/assets/clip.mp4` is made from the gallery's own snapshot pictures. After
`cargo test --all-features --test gallery` has written them, this command makes it again:

```sh
ffmpeg -y -framerate 1 -pattern_type glob -i 'target/gallery/snapshots/[!v]*-light.png' \
  -vf 'scale=960:640,fps=30,format=yuv420p' -t 10 -an -c:v libx264 -preset veryslow -crf 28 \
  -movflags +faststart -map_metadata -1 examples/gallery/assets/clip.mp4
```
