---
title: Automation
description: "How scripts, tests and agents use an application by command: in a window, in a browser and through MCP."
weight: 19
icon: tool
---

A script, a test or an agent can press the buttons of an application, fill its fields and read what it shows. Rune brings this access for
developers. Every control of rune-kit-extended has a name for it.

{{< callout type="warning" >}}
Whoever has this access can do everything that a person at the screen can do, also approve the actions of an agent. Use it for tests and
development. Do not offer it in an application for users. Rune refuses it in a release build.
{{< /callout >}}

## Start the gallery

```sh
cargo run --example gallery --all-features -- --control /tmp/gallery.sock
```

The socket belongs to you alone. On Windows, give the name of a pipe, such as `\\.\pipe\gallery`. An application that leaves the command
line to Rune takes `--inspect-socket` instead of `--control`.

## Send commands

Rune's own tool sends them. Install it from the revision that
[`compatibility.toml`](https://github.com/projectious-work/rune-kit-extended/blob/main/compatibility.toml) names:

```sh
cargo install --git https://github.com/anomalyco/rune --rev <revision> rune-cli
```

1. See what is there. The answer also holds the `revision`, the state that the next command refers to:

   ```sh
   rune inspect --socket /tmp/gallery.sock tree
   ```

2. Press a button. If the window has changed since, the command is refused; read the tree again:

   ```sh
   rune inspect --socket /tmp/gallery.sock action --revision 4 --key tile/forms click
   ```

3. Find a field by what a screen reader says. The answer has its path, which you can use as its key:

   ```sh
   rune inspect --socket /tmp/gallery.sock call find '{"role":"textbox","label":"Name"}'
   ```

4. Write into it. A triple click selects what was there:

   ```sh
   rune inspect --socket /tmp/gallery.sock input \
     '[{"type":"triple-click","key":"order/field/name/input/value/input"},{"type":"type","text":"Ada"}]'
   ```

5. Take a picture:

   ```sh
   rune inspect --socket /tmp/gallery.sock snap forms.png
   ```

## Name a control

The name of a control is its key. Where several have the same key, put the keys around it in front, with `/` between them. All text fields
have the key `input`, so name them by their path; the key alone means the first one on the page.

Keys can change from one version to the next. For a test that should last, find the control by role and label.

## Let an agent do it

Rune's tool is also an MCP server. Add it to your agent, here for Claude Code:

```sh
claude mcp add gallery -- rune inspect --socket /tmp/gallery.sock mcp
```

## In a browser

Rune puts a mirror of all controls beside the canvas. Playwright can use it as an ordinary page if you say so before the page loads:

```js
await page.addInitScript(() => { globalThis.RUNE_AUTOMATION = true; });
await page.goto("https://projectious-work.github.io/rune-kit-extended/gallery/app/");
await page.getByLabel("Search pages").fill("forms");
await page.getByRole("button", { name: /^Forms/ }).first().click();
```

`getByRole`, `fill`, `click` and `toHaveValue` work as on other pages. Chromium needs WebGPU or falls back to drawing without a graphics
card, which is slower.
