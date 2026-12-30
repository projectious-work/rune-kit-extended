# The product becomes a library for user interface elements of all kinds

## In short

This is the basic agreement about what the product is. Until now it covered tables, charts, plans, documents and scenes on the
desktop. It now covers nearly everything that an application shows, and works on phones and tablets too.

## What changes

| Topic | Before | After |
|---|---|---|
| Areas | Nine | Eighteen: editors, files and media, canvas, drawings, notation, maps, assistant, operations and adapters are new |
| Mobile | Only investigated | Every component works by touch and in narrow windows; support is stated once it ran on a device |
| Tables, forms, charts, plans | The basics | What the large component libraries offer, except calculated cells |
| Languages | English | English and German |

## What it looks like

![An application uses the product, which can use the theme; the theme needs only Rune](diagrams/context.toml)

## What you decide

| Point | What it means |
|---|---|
| Mobile support | A device counts as supported only after the gallery ran on it. |
| No calculated cells, no automatic planning | Both stay out for now, as decided. |

## Promises

| Promise | Kept by |
|---|---|
| Everything can be done with a finger. | `RKE-091` |
| Nothing is too small to hit or cut off on a phone. | `RKE-092`, `RKE-093` |
| An application pays only for the areas that it selects. | `RKE-004`, `RKE-082` |
| The library itself still opens no connection and reads no file. | `RKE-050` |
| Answers of an AI are treated as untrusted. | `RKE-108` |

## The contract in prose

The product gives developers who use Rune the components that it lacks. Each area can be chosen on its own. The application owns
all data and decides about every change; the product only proposes changes.

New is the breadth. Users edit documents and graphs, browse files, draw on a free canvas, read maps, follow systems and talk to an
assistant, whose service the application connects. Tables, forms, charts and plans gain what is usual elsewhere. Formulas,
textbook drawings and the notations of several subjects are shown as in a printed book. If a plan breaks a deadline, the product
shows it and does not move anything by itself.

New is also the reach. Each component has to work with a finger and in the width of a phone. That is checked for every part, not added
at the end.
