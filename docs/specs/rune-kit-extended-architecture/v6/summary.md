# The gallery may show the pictures of Rune's own examples

## In short

This is the building plan of the library. New is a small permission for the example gallery only: it may use the parts of Rune
that show SVG drawings and convert color profiles. The library itself does not change.

## What changes

| Topic | Before | After |
|---|---|---|
| Pictures in the gallery | Only PNG, without color profiles | Also SVG drawings, and colors of photographs converted correctly |
| Components of Rune in the gallery | The plan did not say which parts they need | The plan lists them |
| Folder of the copied examples | Inside the gallery | Beside the gallery, because the rules for its distances do not fit copied code |

## What it looks like

![The parts of the library and what they use, unchanged](diagrams/component.toml)

## What you decide

| Point | What it means |
|---|---|
| More of Rune in the gallery | Building the gallery and the tests takes a little longer. A program that uses the library is not affected. |
| No style checks for copies | Errors of style in the copied examples are not reported. The tests still open every one of them. |

## Promises

| Promise | Kept by |
|---|---|
| The library gets none of these parts. | `RKA-076` |

## The contract in prose

The gallery shows Rune's own standard components with the examples of Rune. Two of its pages, "SVG" and "Images", stay partly empty
if Rune is built without support for SVG drawings and color profiles. This version allows both for the gallery and for the tests.

It also lists which components of Rune's component package the gallery and the tests turn on for these examples: colored logs,
charts, the code editor, further widgets, the number pad and the coloring of code.

The copied examples stand in a folder beside the gallery. There the checks for style do not hold, so that the copies stay close to
their source and the next version of Rune is easy to compare.

Everything else is as in version 5.
