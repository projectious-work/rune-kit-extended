# The gallery

The gallery shows every part of rune-kit-extended that exists so far. It runs in a browser and as
a Mac application. It can record how well it performs; hand that file to the agent.

The commands are for the Mac, in Terminal, in your checkout of this repository. First run
`scripts/build-macos.sh check`; it names everything that is missing and the command that fixes it.

## Workbenches to start from

The page **Workbenches** offers four: **Customers**, **Analytics**, **Project** and **Report**. The last three are
each one file, `examples/gallery/bench_<name>.rs`. To start an application from one, copy the file, keep its state in
yours, implement the two methods of its `Host` trait and call its `view`. The head of each file says which parts it
uses, where your data go in and which events it answers. **Commands** (Ctrl-K or Cmd-K) lists the main actions.

## See it in the browser

1. Ask the agent to build the browser gallery (it runs `scripts/build-web.sh` in the container).
2. Run `scripts/build-macos.sh web`.
3. The gallery opens on <http://localhost:8000>. Press Ctrl-C in Terminal when you are done.

## Run it as a Mac application

1. Run `scripts/build-macos.sh gallery`. The first build takes several minutes.
2. Run the `open …` command of its last line.

## Record in the browser and hand it over

1. Start the browser gallery as above.
2. Press **Run standard test** and wait until the word "Recording" disappears, or turn on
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

## The clip

`examples/gallery/assets/clip.mp4` is made from the gallery's own snapshot pictures. After
`cargo test --all-features --test gallery` has written them, this command makes it again:

```sh
ffmpeg -y -framerate 1 -pattern_type glob -i 'target/gallery/snapshots/[!v]*-light.png' \
  -vf 'scale=960:640,fps=30,format=yuv420p' -t 10 -an -c:v libx264 -preset veryslow -crf 28 \
  -movflags +faststart -map_metadata -1 examples/gallery/assets/clip.mp4
```
