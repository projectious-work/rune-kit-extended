# Themes

> How an application turns on the projectious.work theme, loads its fonts and lets people choose.


Without a theme, every component uses Rune Kit's neutral look. The feature `theme-projectious` adds the look of
[projectious.work](https://github.com/projectious-work/rune-theme-projectious), with values also for grids, charts and
plans, which the theme's own package does not know.

## Turn it on

Add the feature to the entry of `rune-kit-extended` in your `Cargo.toml`:

```toml
features = ["charts-core", "data-grid", "theme-projectious"]
```

Only this feature brings the theme's package into your program.

## Use it

Give the fonts to your application, and take the `Kit` of each frame from the theme:

```rust
use rune_kit_extended::rune::{AppSpec, Cx, El, col};
use rune_kit_extended::rune_kit::{Button, KitEnv};
use rune_kit_extended::view::theme_projectious::{self as projectious, AppearanceChoice};

fn view(_: &(), cx: &mut Cx<()>) -> El {
    let env = KitEnv::new(cx.system_dark()).increased_contrast(cx.system_increased_contrast());
    let k = projectious::kit(AppearanceChoice::System, &env);
    col().fill(k.c.bg_base).child(Button::new("Save").build(&k))
}

fn main() {
    let mut app = AppSpec::without_init("Example", (800.0, 600.0), view);
    app.fonts = projectious::FONTS;
    app.families = projectious::FAMILIES;
    app.with_state(()).run();
}
```

`AppearanceChoice` has these values:

| Value | Look |
|---|---|
| `System` | light or dark, as the computer says |
| `Light` | light |
| `NavyDark` | dark on navy, the usual dark look |
| `DeepDark` | a darker one, close to black |

## Rune's own charts

The charts of this library take the brand's colors by themselves. `BarChart` and `LineChart` of Rune's kit draw their series in
the accent and the status colors, so give them a `Kit` of their own:

```rust
use rune_kit_extended::view::theme_projectious::rune_theme_projectious::ThemeOptions;

let options = ThemeOptions::new().with_appearance(AppearanceChoice::System);
let bars = BarChart::new("hours").bar("Design", 310.0).build(&options.chart_kit(&k));
```

## Let people choose

The library does not keep which theme is chosen; your state does. To change it while the program runs, draw the next frame
with the other `Kit` and change the fonts in the same handler:

```rust
s.branded = !s.branded;
let (text, code) = if s.branded { projectious::FAMILIES } else { ("Inter", "ui-monospace") };
tx.set_font_families(text, code);
```

The gallery does this with the list in its title bar, see `examples/gallery/themes.rs`.

## Before you ship

The theme brings the fonts Plus Jakarta Sans, Source Sans 3 and IBM Plex Mono (SIL Open Font License 1.1) and icons from
Tabler Icons (MIT). Ship their license texts with your application. `THIRD_PARTY_NOTICES.md` in the repository lists them.


---
Source: https://projectious-work.github.io/rune-kit-extended/docs/themes/index.md
