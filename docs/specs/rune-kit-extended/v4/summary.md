# The product offers one brand look and shows Rune's own components

## In short

This is the basic agreement about what the product is. Two points are new: users can choose the look of projectious.work, and the
gallery, the application for trying things out, also shows the standard components of Rune, on which the product is built.

## What changes

| Topic | Before | After |
|---|---|---|
| Brand looks | The product knows none | It may know one, projectious.work, as an optional choice |
| The theme's package | Could need this product | Needs only Rune |
| Gallery | Shows only the components of this product | Shows them and Rune's standard components, and marks what this product adds |

## What it looks like

![An application uses the product, which can use the theme; the theme needs only Rune](diagrams/context.toml)

## What you decide

| Point | What it means |
|---|---|
| Exception for one brand | The rule "no brand in this product" gets one named exception. |
| Default look | The neutral look stays the default. |

## Promises

| Promise | Kept by |
|---|---|
| Whoever does not choose the brand look does not get it. | `RKE-087` |
| The values of the brand are not copied. | `RKE-088` |
| Text stays readable with the look, except in named cases that the brand has to solve. | `RKE-089` |
| One gallery shows both kinds of components in every offered look and marks those of this product. | `RKE-090` |

## The contract in prose

The product gives developers who use Rune the components that it lacks: tables for large data, charts, plans, documents, forms and
workbenches, later also scenes and simulations. Each area can be chosen on its own. The application owns all data and decides
about every change; the product only proposes changes. It opens no connection and stores nothing.

Until now the product contained no brand at all. That rule stays, with one exception besides the well-known color themes: a
developer can choose the look of projectious.work. Its values stay in a separate package, which knows only Rune, so
applications without this product can use it as well. Without that choice, neither the name nor the values are in the program.

The gallery becomes the place where a reviewer sees everything together: first the components of this product, marked and with a sentence that says what they add,
then the standard components of Rune, all in each look that the product offers. The gallery of the theme's own repository shows only Rune's
standard components.
