# Troubleshooting

> Errors you can meet when you build with rune-kit-extended, and how to solve them.


This page helps when a program from [Getting started](getting-started.md) does not build
or start.

## Cargo finds no package named rune

Cargo stops with ``no matching package named `rune` found``. The message misleads: your
Rust is older than 1.99.1. Run `rustup update` and check with `cargo --version`.

## Types of Rune do not match

The compiler reports that two types with the same name differ. Two revisions of Rune are in
your build. Use the revision that
[`compatibility.toml`](https://github.com/projectious-work/rune-kit-extended/blob/v0.2.2/compatibility.toml)
names, or use Rune through `rune_kit_extended::rune` and `rune_kit_extended::rune_kit`.
`cargo tree -d` lists packages that occur twice.

## The build is slow

Rune is large. Build its crates without debug information, with this in the `Cargo.toml` of
your application:

```toml
[profile.dev.package."*"]
debug = false
codegen-units = 16
```

On Linux, linking with `lld` also saves much time. The repository does it with
[`scripts/cc-lld.sh`](https://github.com/projectious-work/rune-kit-extended/blob/v0.2.2/scripts/cc-lld.sh).

## No window opens on Linux

On Debian or Ubuntu, install `libxkbcommon-x11-0` and `mesa-vulkan-drivers`.

## A diagram shows only its text in the browser

The message says that the diagram renderer is not available. In a browser, Rune draws
Mermaid diagrams with a program of its own, `mermaid.wasm`:

1. Build it with `scripts/build-mermaid-wasm.sh` of the Rune revision that you use, and
   serve it beside your page. For another address, call
   `rune_kit::mermaid::set_web_mermaid_url`.
2. Wake your window when a drawing is ready: pass a callback to
   `rune_kit::mermaid::set_web_waker`.
3. Build the view again when `rune_kit::mermaid::web_ready_generation` has changed.

## Report a problem

[Open an issue](https://github.com/projectious-work/rune-kit-extended/issues) with the
version of the library, the output of `cargo --version`, your operating system and the
message. Remove private data first. Report vulnerabilities privately, as the
[security policy](https://github.com/projectious-work/rune-kit-extended/blob/main/SECURITY.md)
says.


---
Source: https://projectious-work.github.io/rune-kit-extended/docs/troubleshooting/index.md
