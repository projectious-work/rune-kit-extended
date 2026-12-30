# ribbon: requirements (feature, v1)

Normative, *EARS* style. IDs `RIB-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`. **Command** means a button, a
switch or a small menu. **Rank** means the number that the host gives with `keep`.

## Commands

- **RIB-001** The ribbon SHALL show the tabs of the host, and below them the groups of one tab, each with its name and its commands in the
  order of the host. If the state names a tab that is not there, then the first one SHALL show.
- **RIB-002** Each command that the user presses and each entry of a menu that they choose SHALL be reported once. A disabled command SHALL
  report nothing. The ribbon SHALL never change a switch or a checked entry by itself.
- **RIB-003** When the user chooses another tab, this SHALL be reported once. What the host sets SHALL be reported by no event.
- **RIB-004** A button SHALL hide everything but the tabs and show it again. While it is hidden, nothing of it SHALL be used by pointer,
  keyboard or assistive technology. Choosing a tab SHALL show the commands again.

## Room

- **RIB-005** If the groups of a tab do not fit, then groups SHALL get smaller one by one in three stages, until they fit: first those of the
  lowest rank, and of equal ones the last. All groups of one rank SHALL be small before one of them is a button. A stage that is no
  narrower than the one before SHALL be left out.
- **RIB-006** A group that is one button SHALL hold all of its commands in a menu, in the same order and with the same states.
- **RIB-007** If the room, a text or the commands change, then the ribbon SHALL fit again. The same room and the same content SHALL give the
  same picture, whatever was before, also in a window that has just opened. A menu that is open SHALL close when the room changes.
- **RIB-008** In a ribbon narrower than `breakpoint.small`, the commands SHALL stand in one line. What does not fit SHALL be in a menu at
  its end.

## Access and appearance

- **RIB-009** Every command SHALL be in reach of the keyboard in every stage. A command without a text SHALL have its text as accessible
  name and as help. After a menu closes, the focus SHALL be on its button.
- **RIB-010** Where the `Kit` has touch sizes, every control SHALL be at least 44 points high and wide. In a window of 360 points nothing
  SHALL stand outside it (`RKE-092`).
- **RIB-011** Distances, type and colors SHALL come from the design layer, texts from `WorkbenchMessages`, and movement SHALL follow
  `purposeful-motion`. The tab that shows SHALL have the ground of its commands, SHALL meet them without a gap, and SHALL have a line in the
  accent color.

## Quality

- **Interaction capability (operability):** in every width at least 360 points, 100 % of the commands of a tab can be used (`RIB-006`,
  `RIB-008`).
- **Reliability (maturity):** no width from 660 to 1,300 points makes the groups change back and forth (`RIB-007`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** none; names and commands are texts of the host, shown as text and never read as markup.

**Data and class:** the tab that shows and whether the commands are hidden; class set by the host. **Retention and deletion:** the library
stores nothing. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
