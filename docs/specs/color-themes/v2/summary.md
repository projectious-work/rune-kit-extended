# The color themes get calmer surfaces

## In short

An application can offer 75 well-known color themes, such as Tokyo Night and Catppuccin. Until now the window and the cards on it had
the same color, so only lines set them apart. Now the ground of the window is a little darker, and cards, tables and fields stand out by
themselves. All other colors of the themes stay.

## What changes

| Topic | Before | After |
|---|---|---|
| Ground of the window | The background of the theme | A little darker than it |
| Cards, tables and fields | The background of the theme | The same |

## What it looks like

![A table in Tokyo Night](design/tokyo-night.png)

## What you decide

| Point | What it means |
|---|---|
| The window is darker than the theme says | The background that users know from their editor is now the color of the cards. |

## Status

| Step | State | Deviation |
|---|---|---|
| Colors and tests for all themes | done | None |
| Gallery in all themes | done | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want the old look | Fill the window with the color of the cards. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Texts and signs can be read in every theme. | `CTH-011` |
| A color that can be read already is not changed. | `CTH-012` |
| Cards stand out from the window. | `CTH-022` |

## The contract in prose

Each theme has ten colors. One rule makes the complete look from them: it takes a color as it is where it can be read, and otherwise the
nearest one that can. Each theme also has five colors for charts that can be told apart. A theme sets colors only; distances and text sizes
are the same in all of them. The application decides which theme is used, and whether it follows the light or dark setting of the system.
