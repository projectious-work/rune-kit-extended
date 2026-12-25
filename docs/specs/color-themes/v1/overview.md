# color-themes: overview (feature, v1)

Informative. The requirements and the interface catalog are normative.

## Goal

A developer offers well-known color themes, such as Tokyo Night, Catppuccin, Gruvbox and Nord, and every component of
the library follows the one that the user chooses.

## What this feature delivers

- 75 themes in 35 families: 52 dark, 23 light. 19 families have both appearances.
- For each a `Kit` with readable colors, and five series colors for charts.
- A list for a choice in the host's settings, and pairs of a light and a dark theme for hosts that follow the system.
- A notice with the sources and licenses.

## Where the colors come from

The themes are those of aibox v0 (`projectious-work/aibox`, branch `lts/v0`, commit `2bc1399`,
`cli/assets/aibox-theme-corrections.toml`), without the projectious theme, which stays in
`rune-theme-projectious`, and without Aurora X, whose license is GPL-3.0.

The table takes over their colors except in ten themes. aibox colors a terminal, where "green" is the color of
strings; here it says "success". Its quiet color is that of comments in code; here it is that of labels. The values were compared with the published editor themes on 2026-12-25:

| Theme | Changed | Why |
|---|---|---|
| Dracula Soft | all but green | aibox held the background of another Dracula edition |
| Min Dark | quiet, green, cyan | green and cyan came from VS Code; Min has no green of its own in dark, so its light one is used |
| Min Light | all ten | nearly all values were those of VS Code Light+ |
| Red | quiet, green, red, yellow, orange, cyan, magenta | green and orange were pale pinks. Red has no cyan: its pale red stands in |
| SynthWave '84 | green | was pink |
| Vitesse Dark, Black | green, red, yellow, cyan, magenta | green was a reddish brown |
| VS Code Dark+, Light+ | quiet | comments are green in VS Code, labels are not |
| Vitesse Light | green, yellow, orange, cyan, magenta | the same; orange was blue |

Rosé Pine calls a blue-green its green, and the gray and phosphor themes have none. Both stay as they are, because no
component says anything by color alone (`RKE-018`, `RKA-040`).

## Evidence

A throwaway trial on 2026-12-25 built this mapping on the pinned Rune revision for all 75 themes. It calculated the
contrast and drew one page of the gallery with each theme; the other components were not looked at.

| Checked | Result |
|---|---|
| Contrast rules, for `kit()`, and for `kit().increased_contrast()` with the design layer applied | no miss in 75 themes |
| Five series colors with a distance of at least 7 | found for 75 themes; 13 of them, mostly gray, need the second step |
| The same with a distance of 10 | not possible for two themes |
| Colors of aibox taken over unchanged | 67 of 76 themes miss a rule |

## Design notes

- **One mapping, no code per theme.** A new theme is one row in the table.
- **Surfaces keep the hue of the background.** Rune tints them with the more colorful of background and text, which gave
  Everforest Dark brown rows on green.
- **No `Design` attached.** The design layer (`design-layer@v3`, `DSL-019`) gives a theme of colors alone the neutral
  measures. A host applies the layer to a theme as it does to the neutral `Kit`.
- **The choice belongs to the host**, as all state does. It stores the identity, which is why that is stable.
- **Code in documents** keeps the colors that Rune derives for code from the `Kit`; a mapping to the ten colors can follow.

## Out of scope

The choice in the gallery comes with a next version of `gallery-application`: a button in the title bar opens a
list with search, color samples and families, "Neutral" first. A ready-made component for choosing a theme, themes
that a user writes, and a terminal palette are not part of this version.

## Decisions by the owner

| Date | Question | Decision |
|---|---|---|
| 2026-12-25 | Which themes? | all color themes of aibox v0; the projectious theme stays separate |
| 2026-12-25 | Where do they live? | in this crate, behind an optional feature |
| 2026-12-25 | Aurora X? | left out |
