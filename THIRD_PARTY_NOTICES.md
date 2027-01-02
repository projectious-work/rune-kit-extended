# Third-party notices

The library rune-kit-extended contains no third-party code, fonts or icons. Its optional color themes come from
others and are named below. Its example gallery contains copies of Rune's own examples (MIT,
`examples/standard_components/README.md`).
Its page Forest loads scans of ground, stone and bark from [Poly Haven](https://polyhaven.com/license) (CC0, no notice
needed) when `scripts/scene-gallery.sh run` starts it; they are not part of this repository.
It fetches its dependencies through Cargo. All of them have permissive licenses, and `deny.toml` keeps it that way.

An application that you build with it does contain third-party parts. **Ship their copyright notices and
license texts with your application**, for example on an "About" page or in a file next to the program.
This also holds for an application whose own source is closed.

## Parts that a Rune application can contain

As of Rune `6e57ad774e94`. The full texts are in Rune's
[`THIRD_PARTY_NOTICES.md`](https://github.com/anomalyco/rune/blob/6e57ad774e94b3409cd24ba138678b43e7e9ff5a/THIRD_PARTY_NOTICES.md)
and in the crates named here. Some of these crates declare only MIT, so a tool that reads
`Cargo.toml` files does not find the part.

| Part | License | Contained when | Where |
|---|---|---|---|
| Rune and Rune Kit | MIT | always | `LICENSE` |
| Unicode data tables | Unicode-3.0 | always | `rune-unicode` |
| Code derived from AccessKit, kurbo and Chromium | MIT or Apache-2.0; BSD-3-Clause for Chromium | always | `rune-a11y` |
| Cursor pictures from Chromium | BSD-3-Clause | Windows and Linux | `rune-el` |
| Code derived from `windows-sys` and `windows-link` | MIT | Windows | `rune-win32` |
| Path code derived from Skia and `tiny-skia-path` | BSD-3-Clause | always | `rune-svg` |
| Fonts Inter and IBM Plex Mono | OFL-1.1 | Rune feature `embedded-fonts`, on by default in Rune | `rune-text-fonts` |
| Decoder for Brotli, from Dropbox and the Brotli Authors | BSD-3-Clause and MIT | Rune feature `woff2`, which reads WOFF2 fonts, for example those of a theme | `rune-brotli` |
| Fonts Plus Jakarta Sans, Source Sans 3 and IBM Plex Mono | OFL-1.1 | feature `theme-projectious` | `rune-theme-projectious`, folder `brand` |
| Icons from Tabler Icons | MIT | feature `theme-projectious` | `rune-theme-projectious`, folder `brand` |
| Syntax highlighter `@pierre/highlights` | Apache-2.0 | Rune Kit feature `syntax`, on by default in Rune Kit | `rune-highlights` |
| KaTeX fonts, RaTeX, wasmi | OFL-1.1, MIT, MIT or Apache-2.0 | Rune Kit feature `math` | `rune-kit-core` |
| RaTeX, a port of KaTeX, and the unmodified fonts of KaTeX 0.19 | MIT; OFL-1.1 | feature `math` of this library, which does not turn on the one of Rune Kit | `ratex-parser`, `ratex-layout`, `ratex-types`; `ratex-katex-fonts` |

The time zone database in `jiff-tzdb` (features `data-grid`, `charts-core` and `planning`) is in the
public domain. So are the borders and names of countries in the feature `maps`, made with
[Natural Earth](https://www.naturalearthdata.com/) 5.1.1, which asks for no notice. rune-kit-extended turns none of `embedded-fonts`, `syntax` and `math` on, and `woff2` only with
`theme-projectious`. Another theme can bring
fonts and icons of its own; it names their licenses itself.

The feature `themes` adds color themes that others made. [`THIRD_PARTY_THEMES.md`](THIRD_PARTY_THEMES.md) names
their sources and licenses; the constant `view::themes::NOTICE` holds that text for your application.

The feature `math` brings RaTeX and the fonts of KaTeX. The crates of RaTeX leave out the text of their license, so
[`THIRD_PARTY_FORMULAS.md`](THIRD_PARTY_FORMULAS.md) has all texts; the constant `view::math::NOTICE` holds them for your application.

Besides these, name the crates from your `Cargo.lock`.
[`cargo-about`](https://github.com/EmbarkStudios/cargo-about) collects their license texts. It reads what
the crates declare, so add the parts from the table by hand.

## Packages of their own

What the packages in `crates/` add, beside the crates that `cargo-about` finds from your `Cargo.lock`:

| Part | License | Contained when | Where |
|---|---|---|---|
| SQLite | public domain, no notice needed | `rune-kit-extended-adapter-sqlite` | `libsqlite3-sys` |
| Names and layouts of gamepads from SDL_GameControllerDB | Zlib | feature `gamepad` of `rune-kit-extended-devices` | `gilrs` |
| Recast Navigation, whose port is Rerecast | Zlib | feature `navigation-mesh` of `rune-kit-extended-sim` | `rerecast` |

The physics engine Rapier with its helpers (`rapier2d`, `rapier3d`, `parry2d`, `parry3d`, `nalgebra`, `nalgebra-macros`,
`simba`, `approx`; Apache-2.0) comes with the features `physics-2d` and `physics-3d` of `rune-kit-extended-sim`. This license
asks you to pass on its text. The crates of Rapier and Parry hold no file with it, so take the text from
<https://www.apache.org/licenses/LICENSE-2.0.txt> if your tool does not add it.

`rune-kit-extended-adapter-http` adds the HTTP client `ureq` and its helpers (MIT or Apache-2.0; `bytes` only MIT), without TLS.
Beside each release, a bill of materials for every package names all its crates with their licenses.

## Browser build of the gallery

`scripts/build-web.sh` puts `THIRD_PARTY_NOTICES.txt` and `RUST_LIBRARY_NOTICES.html` beside the program,
with the license texts of every crate in the build and of the Rust standard library. They have to stay
with it wherever it is served or passed on.

## Documentation site

The site serves the browser build of the gallery with its notices, under `gallery/app/`.

The published site contains the fonts Plus Jakarta Sans, Source Sans 3 and IBM Plex Mono (OFL-1.1, texts
under `fonts/licenses/` on the site), icons from Tabler Icons (MIT) and Mermaid (MIT, with its
dependencies; notices in `vendor/mermaid/mermaid.min.js`). Mermaid contains
[elkjs](https://github.com/kieler/elkjs), unmodified, under EPL-2.0; `vendor/mermaid/NOTICE.txt` on the site
says where its source code is, and its license text is beside it.
