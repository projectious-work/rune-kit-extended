# rune-kit-extended-architecture: changes from v8 to v9

**Rationale:** version 1.1.0 brings several new parts: marks with comments over every view (F-159), an editor for LaTeX (F-160), commands from
scripts and agents (F-164), a mailbox (F-168), conversations between people (F-169), a form designer with conditions that need no table (F-170)
and an editor for rules (F-171). Games get path finding, tiles, particles, sound and gamepads (F-157).

**Added requirements:** `RKA-105`. The numbers `RKA-103` and `RKA-104` are kept for the next version (F-165).

**Changed requirements:** none. The package for commands is an adapter, so `RKA-101` covers it as it is.

**Retired requirements:** none.

**Catalog:**

- Features `marks` (modules `model.marks`, `view.marks`), `latex` (`model.latex`, `view.latex`), `commands` (`model.command`,
  `view.commands`), `mailbox` (`model.mailbox`, `view.mailbox`), `talks` (`model.talk`, `view.talk`), `rule-editor`
  (`model.rule`, `view.rules`), `conditions` and `form-designer` (both without a module of their own). They use only libraries that the crate has already.
- `view.charts`, `view.graph`, `view.map` and `view.canvas` may use `view.marks`, to tell what their parts are. `view.messages` may use
  `model.latex`. `view.stories` may use the new views. No other module that is there depends on the new ones.
- Packages `rune-kit-extended-adapter-commands` and `rune-kit-extended-devices`. `rune-kit-extended-sim` may use a library for path finding,
  `glam` and `serde_json` as options.

Feature specifications based on version 8 stay valid.

**Files that differ from v8:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md`,
`summary.md`. `FREEZE.sha256` of v8 is not copied.
