---
title: Complete library for desktop and mobile
status: adopted
roadmap: E7
recorded: 2026-12-29
source: The owner's request on 2026-12-29, after agent sessions compared the library with the D3 gallery and 18 component libraries; no code was taken over
---

# Complete library for desktop and mobile

## Problem or opportunity

The owner wants a library for user interface elements of all kinds, as complete as possible, that works on desktop and on mobile.

Compared were the published component lists of PrimeReact, Mantine, shadcn/ui, Spectrum, Syncfusion, Kendo UI, AG Grid, Dockview, ECharts,
Plotly, DHTMLX, React Flow, Tiptap, PatternFly and Magic UI and the list of the D3 gallery. Some lists were shortened, and the examples were not
opened. Only a data sheet was found for Ext JS; Radix, Smart UI and Three.js were judged from general knowledge.

Mobile was checked at commit `ddcc806`: Rune runs on iOS and Android, and the crate with all features passes `cargo check` for
`aarch64-apple-ios` and `aarch64-linux-android`. It never ran on a device.

## Proposal

The phases E7 to E11 and the item F-120 of `roadmap.yaml`. Their targets give the order; all parts are built at the same time. They come
together on one branch and reach `main` after the owner's review.

Left out:

- a spreadsheet with formulas and an automatic project scheduler (`RKE-010` stays);
- streamgraph, circle packing, icicle, radial bars, word cloud and bar chart races, because they are harder to read exactly or an existing
  chart shows the same more clearly;
- purely decorative animations;
- basic controls that Rune Kit has already.

## Decisions by the owner on 2026-12-29

1. The selection and the order are accepted; the spreadsheet with formulas and the automatic scheduler are left out for now.
2. Everything up to v1.0 and after it is built at once and in parallel, with reviews in between.
3. At the end all designs are reviewed against general design rules and corrected. Only then the owner and the agents look at everything together.
