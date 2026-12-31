# Color themes

> 75 color themes such as Tokyo Night, Catppuccin and Nord, and how an application offers them.


The library contains 75 color themes in 35 families. Every component
follows the theme that you choose: grids, charts, plans, documents and forms. Without a
theme the look stays neutral.

## Use one theme

1. Turn on the feature `themes`:

   ```toml
   rune-kit-extended = { git = "https://github.com/projectious-work/rune-kit-extended", rev = "<commit>", features = ["themes"] }
   ```

2. Take the `Kit` of the theme and draw with it as with any other `Kit`:

   ```rust
   use rune_kit_extended::view::themes::color_theme;

   let kit = color_theme("tokyo-night").map(|theme| theme.kit()).unwrap_or(kit);
   ```

3. Give Rune's own controls the look of this library too, such as filled checked boxes and
   edges that can be seen:

   ```rust
   use rune_kit_extended::view::tokens::Design;

   let kit = Design::look(kit);
   ```

`kit()` calculates the colors on each call, so keep the result while the theme is in use.

## Follow light and dark

Nineteen families have themes for both. `family_theme` gives the default one of each:

```rust
use rune_kit_extended::view::themes::{ThemeAppearance, family_theme};

let appearance = if dark { ThemeAppearance::Dark } else { ThemeAppearance::Light };
let kit = match family_theme("catppuccin", appearance) {
    Some(theme) => theme.kit(),
    None => Kit::neutral(dark),
};
```

`dark` comes from your application, for example from `Env` in Rune. A family without a
theme for the wanted look gives `None`.

## Offer a choice

`color_themes()` lists all themes. Each has a name, a family, an appearance and its ten
colors for a sample. Store the text of `id()`: it stays the same in later versions. The
library does not remember the choice.

## Change a theme further

A theme sets colors only. Distances, fonts and motion stay neutral. You can go on from its
`Kit`, for example with `Kit::increased_contrast()`. Do this before `Design::look`.

Some colors differ from the original theme. Where a text, a sign or a chart color would be
too hard to read, the library moves it until it reaches a contrast of 4.5 to 1 for text
and 3 to 1 for signs.

## Ship the notice

Most themes come from other projects under the MIT or Apache-2.0 license. An application
that offers them has to show their notices. The constant `NOTICE` holds the text, which is
also in
[`THIRD_PARTY_THEMES.md`](https://github.com/projectious-work/rune-kit-extended/blob/main/THIRD_PARTY_THEMES.md).

## All themes

| Family | Identity | Light | Dark |
|---|---|---|---|
| Andromeeda | `andromeeda` | — | Andromeeda `andromeeda` |
| Ayu | `ayu` | Ayu Light `ayu-light` | Ayu Dark `ayu-dark` (default), Ayu Mirage `ayu-mirage` |
| Catppuccin | `catppuccin` | Catppuccin Latte `catppuccin-latte` | Catppuccin Mocha `catppuccin-mocha` (default), Catppuccin Macchiato `catppuccin-macchiato`, Catppuccin Frappé `catppuccin-frappe` |
| Dracula | `dracula` | — | Dracula `dracula` (default), Dracula Soft `dracula-soft` |
| Everforest | `everforest` | Everforest Light `everforest-light` | Everforest Dark `everforest-dark` |
| GitHub | `github` | GitHub Light `github-light` (default), GitHub Light High Contrast `github-light-high-contrast` | GitHub Dark `github-dark` (default), GitHub Dark Dimmed `github-dark-dimmed`, GitHub Dark High Contrast `github-dark-high-contrast` |
| Gruvbox | `gruvbox` | Gruvbox Light `gruvbox-light` | Gruvbox Dark `gruvbox-dark` |
| Houston | `houston` | — | Houston `houston` |
| Kanagawa | `kanagawa` | Kanagawa Lotus `kanagawa-lotus` | Kanagawa Wave `kanagawa-wave` (default), Kanagawa Dragon `kanagawa-dragon` |
| LaserWave | `laserwave` | — | LaserWave `laserwave` |
| Material | `material` | Material Lighter `material-lighter` | Material `material` (default), Material Ocean `material-ocean`, Material Palenight `material-palenight`, Material Darker `material-darker` |
| Min | `min` | Min Light `min-light` | Min Dark `min-dark` |
| Monokai | `monokai` | — | Monokai `monokai` |
| Moonlight | `moonlight` | — | Moonlight `moonlight` |
| Night Owl | `night-owl` | Night Owl Light `night-owl-light` | Night Owl `night-owl` |
| Nord | `nord` | — | Nord `nord` |
| One | `one-dark` | One Light `one-light` | One Dark Pro `one-dark-pro` |
| Plastic | `plastic` | — | Plastic `plastic` |
| Poimandres | `poimandres` | — | Poimandres `poimandres` |
| Red | `red` | — | Red `red` |
| Rosé Pine | `rose-pine` | Rosé Pine Dawn `rose-pine-dawn` | Rosé Pine `rose-pine` (default), Rosé Pine Moon `rose-pine-moon` |
| Slack | `slack` | Slack Ochin `slack-ochin` | Slack Dark `slack-dark` |
| Snazzy | `snazzy` | Snazzy Light `snazzy-light` | — |
| Solarized | `solarized` | Solarized Light `solarized-light` | Solarized Dark `solarized-dark` |
| SynthWave '84 | `synthwave-84` | — | SynthWave '84 `synthwave-84` |
| Tokyo Night | `tokyo-night` | Tokyo Night Day `tokyo-night-day` | Tokyo Night `tokyo-night` (default), Tokyo Night Storm `tokyo-night-storm` |
| Vesper | `vesper` | — | Vesper `vesper` |
| Vitesse | `vitesse` | Vitesse Light `vitesse-light` | Vitesse Dark `vitesse-dark` (default), Vitesse Black `vitesse-black` |
| VS Code | `vscode` | VS Code Light+ `vs-code-light-plus` | VS Code Dark+ `vs-code-dark-plus` |
| Mono | `mono` | Mono Light `mono-light` | Mono Dark `mono-dark` |
| Contrast | `contrast` | Contrast Light `contrast-light` (default), Contrast Light Max `contrast-light-max` | Contrast Dark `contrast-dark` (default), Contrast Dark Max `contrast-dark-max` |
| Contrast Mono | `contrast-mono` | Contrast Mono Light `contrast-mono-light` (default), Contrast Mono Light Max `contrast-mono-light-max` | Contrast Mono Dark `contrast-mono-dark` (default), Contrast Mono Dark Max `contrast-mono-dark-max` |
| Borland | `borland` | — | Borland Classic `borland-classic`, Borland Optimized `borland-optimized` (default) |
| Norton | `norton` | — | Norton Classic `norton-classic`, Norton Optimized `norton-optimized` (default) |
| Phosphor | `phosphor` | — | Phosphor Classic `phosphor-classic`, Phosphor Optimized `phosphor-optimized` (default) |

### Light themes

![The 23 light themes, each with a price chart and a plan](light.webp)

### Dark themes

![The 52 dark themes, each with a price chart and a plan](dark.webp)


---
Source: https://projectious-work.github.io/rune-kit-extended/docs/color-themes/index.md
