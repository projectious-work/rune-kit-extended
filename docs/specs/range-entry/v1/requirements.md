# range-entry: requirements (feature, v1)

Normative, *EARS* style. IDs `RGE-NNN` are unique in this slug and never reused. Names, limits and keys are in
`interfaces.toml`, which prevails for them.

## Model

- **RGE-001** A fill SHALL continue two or more numbers or dates with one step exactly by that step, in decimals without
  rounding.
- **RGE-002** A fill SHALL repeat all other values in their order.
- **RGE-003** A value that is filled into another column SHALL be read by that column. If a column cannot read it, then
  nothing SHALL be proposed.
- **RGE-004** A step past the largest number or date SHALL be an error, never a wrong value.
- **RGE-005** A paste SHALL fill the block again and again if the block is a multiple of what is pasted. Otherwise it
  SHALL start at the first cell of the block.
- **RGE-006** A block SHALL be counted and added up exactly, with its filled cells, sum and mean.

## View

- **RGE-010** Shift with the arrow keys, with a press and dragging SHALL select a block from the cursor. Each new block
  SHALL emit one `BlockChanged`.
- **RGE-011** Dragging the handle at the corner SHALL fill the cells that it passes, in the direction of the longer way.
- **RGE-012** Without a keyboard or mouse, a button SHALL make the next tap set the other corner, and buttons SHALL fill
  and empty the block.
- **RGE-013** The keys of `keys` SHALL fill and empty the block. Each step SHALL emit one `Edited` with all its changes,
  and none if nothing changes.
- **RGE-014** Typing SHALL open the editor with what was typed. Enter and Tab SHALL commit it and go on, with Shift
  back.
- **RGE-015** If the check of the host refuses a value of a step, then nothing SHALL be proposed, the reason SHALL be
  shown and the refused cells SHALL be marked. A refused entry SHALL stay in its editor.
- **RGE-016** Copy SHALL take the cells of the block, and paste SHALL go into it.
- **RGE-017** Group rows and details SHALL be no cells of a block. A block with a row that a provider has not loaded
  SHALL NOT be changed.

## Quality

- **Functional suitability (correctness):** 0 rounding in fills and sums of decimals (`RGE-001`, `RGE-006`).
- **Interaction capability (accessibility):** 0 steps need a pointer (`RGE-010`, `RGE-013`).

## Security and data

Pasted text may come from anyone. *Tampering:* it is read whole by the columns and checked by the host before anything
is proposed (`RGE-003`, `RGE-015`). *Denial of service:* the limits of a paste of `data-grid@v4` apply before it is
repeated, and a block is not added up beyond `added`. *Information disclosure:* the reasons are the words of the host.
*Spoofing*, *repudiation* and *elevation of privilege* do not apply: the host acts on events in its own process. **Data
and class:** cell values of the host, in memory only; class set by the host. **Retention and deletion:** nothing is
stored. **Secrets, authentication, cryptography:** none.
