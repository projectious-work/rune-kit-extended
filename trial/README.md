# The rendering trial (`rendering-trial@v2`)

Finds out whether Rune draws charts and Gantt bars fast enough on the reference desktop. The program
plays five workloads in a window, each three times, and records frame times, processor, memory and
start-up figures. It is a workspace of its own; `cargo xtask check` does not build it.

## Measure on the Mac

1. Recommended: restart the Mac and open only Terminal. The program records the time since the restart.
2. In the repository folder, run `scripts/build-macos.sh trial`. It checks what is needed and builds.
   Until that script is in the repository (it comes with the gallery, F-44), build with:

   ```sh
   cargo build --release --locked --manifest-path trial/Cargo.toml --target-dir target/macos
   ```

3. Run the command the script prints (`target/macos/release/rendering-trial measure`), and leave the
   Mac alone for about 4 minutes (5 workloads × 3 runs × about 13 s). Do not move the pointer over the
   window: it is input too.
4. Tell the agent the folder in the last line. The agent records the results and the verdict.

## Commands

```
rendering-trial measure [--seconds <n>]
rendering-trial run <chart-hover|chart-zoom|candles-live|gantt-drag|chart-history> [--seconds <n>]
```

`--seconds` is the measured time of a run, 1 to 60 (default 10), after 2 s of warm-up. Exit codes: 0
done, 1 a run failed, 2 wrong command line.

`measure` writes `trial-results/<UTC time>/` below the current folder: `results.toml` and one frame log
per run. It reads the computer's model, chip, memory, macOS version, display and uptime with `sysctl`,
`sw_vers` and `system_profiler`, and keeps only those values. Source file paths that Rune writes into
frame logs are removed. A session is evidence only if `results.toml` says `evidence = true`.

## Rehearse in the container

```sh
cargo build --release --locked --manifest-path trial/Cargo.toml
xvfb-run -a -s '-screen 0 1920x1080x24' trial/target/release/rendering-trial measure
```

Needs Xvfb and Mesa's Vulkan driver llvmpipe, which draws on the processor. A rehearsal shows only that
the program works; its figures are no evidence.

## Tests

```sh
cargo test --manifest-path trial/Cargo.toml
```
