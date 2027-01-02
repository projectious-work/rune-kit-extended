# gallery-application: changes from v7 to v8

**Rationale:** version 1.1 brings components that need a page of their own in the gallery.

1. Seven new pages: "Form designer", "Rules", "Team messages", "Questions and answers" and "Mailbox" in the group "Forms and
   patterns", "Marks" in "Documents and files", and "LaTeX" in "Notation".
2. A second example on the page "Agent actions": commands from other programs (`host-commands@v1`).
3. The source texts beside the drawings have numbers of lines (`edit-beside@v2`).
4. The basis is `rune-kit-extended-architecture@v9`.

**Added requirements:** `GAL-200` to `GAL-206`.

**Changed:** `GAL-190` (it names `edit-beside@v2`).

**Changed through `interfaces.toml` only:** `GAL-002`, `GAL-046`, `GAL-059`, `GAL-072`.

**Retired requirements:** none.

**Files that differ from v7:** `CHANGES.md`, `SPEC.toml`, `interfaces.toml`, `journeys.md`, `overview.md`, `requirements.md` and
`summary.md`. The pictures `design/form-designer.png`, `design/mailbox.png` and `design/marks.png` are new;
`design/compare.png`, `design/docking.png` and `design/phone.png` are gone. `FREEZE.sha256` of v7 is not copied.
