# Rune's own standard components

The gallery shows these 214 examples on 38 pages below the heading "Rune" (`gallery-application@v6`, `GAL-067` to
`GAL-071`). The library contains none of this code (`RKA-096`).

## Where it comes from

| Files | Source | License |
|---|---|---|
| `stories.rs`, `stories/`, `state.rs`, `fixtures/` | `examples/kit-gallery` of [Rune](https://github.com/anomalyco/rune) at `6e57ad774e94b3409cd24ba138678b43e7e9ff5a` | MIT, [`LICENSE-RUNE`](LICENSE-RUNE) |
| the examples whose identity begins with `projectious-`, those listed in `theme_example` of the specification, and all adaptations of Rune's examples to a single page | `demo/kitchen-sink` of [rune-theme-projectious](https://github.com/projectious-work/rune-theme-projectious) at `d0fb9c730d000f69705e21849de0fe6a7ffda4a8`; the charts, the height of select fields and the figures of the dashboard as in v1.0.0 (`4b16202f08c9851eb5c7b571f197b0fe1545ee4e`) | MIT, [`LICENSE-THEME`](LICENSE-THEME) |
| `mod.rs`, `pages.rs`, `icons.rs`, `looks.rs` | written here; the list of pages follows `standard_page` of the specification | MIT, that of this repository |

## What differs from the source

- Paths of modules and crates, and the state of the examples, which is part of the gallery's own state.
- Links name their target in a message instead of opening it.
- Icons come from Rune Kit and from the theme instead of `rune-theme-opencode`.
- No example takes the keyboard focus when it opens, so that the arrow keys go on through the navigation.
- The knobs panel, the page about rune-kit-extended and the tests of the source are left out.
- The row of SVG cards on the page "Images" wraps instead of leaving its frame.
- Texts can be selected and copied (`text-copying@v3`).
- Visible texts say "color", as the rest of the gallery does.

## Why the folder stands beside the gallery

The rules for distances and style hold for `examples/gallery/`. These files keep those of their source, and rustfmt leaves
them alone, so that a comparison with the next version of Rune shows only what changed there.
