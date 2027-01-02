---
title: Stability
description: "What you can rely on from version 1.0.0, what may change, and on which platforms."
weight: 16
icon: shield-check
---

From version 1.0.0, your application keeps compiling and keeps reading its stored data
with every later 1.x version. This page says what that covers and what your code has to do for it.

To move from v0.2.1 or v0.2.2, follow [Upgrade from v0.2](upgrade-from-v0-2-1.md).

## What a version number tells you

Versions follow [Semantic Versioning](https://semver.org/).

| Change | Example | What you do |
|---|---|---|
| Patch | 1.0.0 to 1.0.1 | Nothing. It corrects errors |
| Minor | 1.0 to 1.1 | Nothing, if your code follows [the two rules](#two-rules-for-your-code). It adds functions |
| Major | 1.x to 2.0 | Follow the upgrade guide of that version |

## What is covered

- All items that the API documentation of `rune-kit-extended` shows: modules, types, fields, functions and traits.
- The names of the Cargo features, and that each of them is off until you turn it on.
- The codes of errors, the names of the [design tokens](reference.md#design-tokens) and the identities of stories.
- Stored data, such as table arrangements, dashboards and canvases. Every 1.x version reads what v0.2.1 and any
  earlier 1.x version stored. An older version may not read what a newer one stored: it then says so and changes nothing.
- The revision of Rune and the minimum version of Rust, see [Rune](#rune).

## What is not covered

- **The look:** sizes, distances, colors, line widths, and where things stand.
- **The words** on the screen and for screen readers. `Messages` lets you set your own.
- **Identities of elements** inside a component, as tests read them from the element tree.
- **Limits** on texts and files from others. They can become stricter in any version to close a weakness.
- The gallery, the other examples, the tests and the tools of the repository.
- The [packages of their own](#packages-of-their-own).

An error that contradicts the documentation is corrected in a patch, even if some code relies on it.

## Two rules for your code

**1. Give every `match` a last arm** where the documentation calls an enum non-exhaustive. The compiler asks for it.
A minor version can add values to these enums, such as a new event or filter.

```rust
match event {
    BoardEvent::Proposed(proposal) => self.decide(&proposal),
    BoardEvent::CurrentChanged(card) => self.current = card,
    _ => {}
}
```

Ignoring an unknown *event* is right. Do not ignore an unknown *filter* or *change*: answer with an error or reject the
proposal. Otherwise the user sees rows that the filter should hide, or a change that was never stored.

**2. Build a struct with its `new` or `default`**, where it has one, and set the other fields after that. A minor version can add
fields to such a struct. The same holds for `Design` and its parts and for the token groups, which have `derive`.

```rust
let card = BoardCard { due: Some("Friday".into()), ..BoardCard::new("7", "doing", "Write the offer") };
let query = Query { sort, ..Query::default() };
let tokens = GridTokens { focus: my_color, ..GridTokens::derive(&kit) };
```

Where you take a struct apart, end the pattern with `..` for the same reason.

All other structs with public fields, such as `Candle`, get new fields only in a major version, unless the documentation calls
them non-exhaustive. Most of those come from the library, and you only read them. `FieldSpec` is the exception: build it with
`FieldSpec::new` and its methods, because `..FieldSpec::new(…)` does not compile outside the library.

## When something goes away

An item that will go is first marked `#[deprecated]` in a minor version, with the name of what replaces it. It keeps working
until the next major version, which removes it. The changelog lists both under "Breaking changes and migration".

## Rune

Rune has no releases, so each version of this library works with exactly one revision of it. Types of Rune are part of this
interface. A version with another Rune revision is therefore always a **major** version, even if nothing else changes.
The minimum version of Rust follows Rune and changes only together with it.

[`compatibility.toml`](https://github.com/projectious-work/rune-kit-extended/blob/main/compatibility.toml) names the revision.
To stay on it, use Rune as `rune_kit_extended::rune` and `rune_kit_extended::rune_kit`.

## Platforms

| Platform | Level | What is checked before a release |
|---|---|---|
| Linux, x86-64 | supported | compiled, all tests without a window |
| Linux, ARM | supported | compiled and linked |
| macOS, Apple silicon | supported | compiled, all tests without a window |
| macOS, Intel | supported | type check only, because no such computer is available |
| Windows, x86-64 | supported | type check only, because no such computer is available |
| Desktop browsers, with WebGPU or without | supported | the gallery is built and opened |
| iOS, Android, browsers on phones | investigated | type check only; no promise |

*Supported* means that an error there is an error of the library, and that a minor version does not drop the platform.
*Investigated* means that it may work. The record of each release is in `compatibility.toml`.

## Packages of their own

The promise holds for the package `rune-kit-extended`. These four packages in
[`crates/`](https://github.com/projectious-work/rune-kit-extended/tree/main/crates) have version 0.1.0 and are **not stable yet**:

| Package | Contents |
|---|---|
| `rune-kit-extended-sim` | simulation and physics |
| `rune-kit-extended-scene` | 2D and 3D scenes |
| `rune-kit-extended-adapter-sqlite` | tables from an SQLite file |
| `rune-kit-extended-adapter-http` | tables from an HTTP service |

Any new version of them can change their interface. Name a tag in your `Cargo.toml`, and read the changelog before you change it.
