# Gallery

> Try every component of the library in your browser.


The gallery is a program built with this library. It shows each component with made-up
data, and you can use all of them: sort a table, zoom a chart, drag a task in a plan.

{{< gallery-build >}}

{{< callout type="info" title="Ahead of v0.2.1" >}}
This gallery shows the development version. Editors, the free canvas, maps, drawings, notations and
other new pages are not in v0.2.1. The [reference](docs/reference.md) lists what v0.2.1 contains.
{{< /callout >}}

## Where to start

| Page | What you can try |
|---|---|
| {{< gallery-link "analytics" "Analytics" >}} | a workbench with charts and a table that follow each other |
| {{< gallery-link "data-grid" "Data grid" >}} | sort, filter, group, edit, copy and paste |
| {{< gallery-link "charts" "Charts" >}} | zoom, pan and read values, also by keyboard |
| {{< gallery-link "planning" "Gantt" >}} | move tasks and see how the plan answers |
| {{< gallery-link "forms" "Forms" >}} | fields that depend on each other and are checked |
| {{< gallery-link "documents" "Documents" >}} | read a document with outline and search |

The address names the open page, so you can send someone a link to it.

## What you type stays with you

The gallery runs in your browser. It has no server: nothing that you type or paste is sent
anywhere, and it is gone when you close the page. The gallery loads only its own files from this
site. If you turn on a recording of the drawing speed, it stays in your browser until you save it.

## Which browser

Use a current desktop browser with WebAssembly. The gallery draws with WebGPU. Where that is
missing, it draws on the processor, which is slower. Phones and tablets are not
supported.

## Licenses

The gallery and the library have the MIT License. The build also contains parts of others; here are
their {{< gallery-notices >}}.

## Run it yourself

[The guide to the gallery](https://github.com/projectious-work/rune-kit-extended/blob/main/docs/gallery.md)
explains how to build it, as a Mac application too.


---
Source: https://projectious-work.github.io/rune-kit-extended/gallery/index.md
