# color-themes: acceptance journeys (feature, v2)

Each journey is observable; the cited requirements make it testable.

## J1 A developer offers the themes

1. Enable the feature `themes`: no package is added to the dependency tree (`CTH-001`).
2. List `color_themes()`: 75 themes with name, family, appearance and colors for a sample (`CTH-003`).
3. Take `color_theme("tokyo-night")` and draw a grid, a chart and a plan with its `Kit`: all three follow, and their
   distances and fonts are those of the neutral look (`CTH-010`, `CTH-013`, `CTH-015`).
4. Ask for `color_theme("no such theme")` and for an empty text: `None` (`CTH-006`).
5. Disable the feature and search the program for "Tokyo Night": not found (`CTH-002`).

## J2 An application follows the system

1. Take `family_theme("catppuccin", Light)` and `family_theme("catppuccin", Dark)`: Catppuccin Latte and Catppuccin Mocha
   (`CTH-005`, `CTH-006`).
2. The system turns dark: the host draws with the second `Kit` (`CTH-007`).
3. Ask for the light theme of `nord`: `None`; the host keeps the look it wants for light (`CTH-006`).

## J3 A person reads a chart in each theme

1. In every theme, texts, marks and buttons reach their contrast, also with more contrast and with the design layer
   applied (`CTH-011`, `CTH-016`).
2. Five series can be told apart in every theme, also in Mono Dark and Phosphor Classic (`CTH-014`).
3. The accent of Tokyo Night in the chart is the color of the table, because it needed no change (`CTH-012`).

## J4 A reviewer checks the themes

1. Run the tests: every theme is checked, and a folder holds its pictures (`CTH-017`, `CTH-018`).
2. Rename an identity: the change is listed as breaking (`CTH-004`).
3. Open the notice: every family is named with source, copyright and license; `NOTICE` holds the same text
   (`CTH-020`). Remove one family from it: a test fails (`CTH-021`).
4. Read the documentation: both ways to apply a theme and a picture of each theme are there (`CTH-019`).

## J5 A person tells cards from the window

1. Open a page with a table in Tokyo Night: the table is a little lighter than the window, and its texts read as before (`CTH-022`).
2. Choose Contrast Dark Max, whose background is black: window and table are both black, and lines set them apart (`CTH-022`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `CTH-001`, `CTH-002` | test | J1, steps 1 and 5; the checks of the feature matrix |
| `CTH-003` to `CTH-007` | test | J1, J2, J4, `tests/color_themes.rs` |
| `CTH-010` to `CTH-016` | test | J1 and J3, `tests/color_themes.rs` |
| `CTH-017`, `CTH-018` | test | J4, `tests/color_themes.rs` and its pictures |
| `CTH-019` | inspection | J4, step 4 |
| `CTH-020`, `CTH-021` | test | J4, `cth020_and_cth021_the_notice_names_every_family` |
| `CTH-022` | test | J5, `cth022_cards_stand_out_from_the_window_which_stays_readable` |
