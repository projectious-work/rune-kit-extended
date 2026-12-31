# Wide tables that stay quick with prepared texts

## In short

Prepared texts in wide columns can no longer hold up the window for long. Until now this was safe in narrow columns only.

## What changes

| Topic | Before | After |
|---|---|---|
| Wide cell with a slow text, when the measure of the view is used up | Shows one accent or vowel sign for every three letters that fit | Shows one for every four, and costly ones count two to four times |
| Narrow cell in the same case | Shows four such signs, whatever they cost | Shows four, or one or two costly ones |

## What it looks like

How many signs a cell shows before the ellipsis, once the measure of the view is used up:

```text
Column of          80 points   395 points
Hindi sign          4           16
sign of two parts   2            8
Burmese, Khmer,
Tibetan, Telugu     2            8
costliest sign      1            4
```

## What you decide

| Point | What it means |
|---|---|
| Everyday text can end earlier | It concerns scripts with many vowel signs, such as Tibetan, Shan, Khmer or Burmese, when many cells are in view; 80 wide cells with Burmese are enough. In a column of 395 points a later cell then shows 8 signs instead of 21, in Hindi 16. Cells within the measure stay whole. |
| A very large window can still pause briefly | The densest prepared text can do this while scrolling on a full HD screen. The pause is much shorter than before. |
| Applications cannot change the limit | As before. |

## Status

| Step | State | Deviation |
|---|---|---|
| Limit and its tests | done | Built before this contract, because the test found the gap late |
| Entry in the changelog | done | None |
| Repeated security test | done | Passed on 2026-12-30 on the code of the pull request |

## Promises

| Promise | Kept by |
|---|---|
| Prepared texts cannot stop the window for long, in columns of any width, and the values stay complete. | `DGR-043`, `DGR-049`, `DGR-050` |

## The contract in prose

The data grid shows, sorts, filters, edits and exports large tables. All of this stays as it was.

Some texts take far more work to draw than their length suggests, above all those with many accents or vowel signs. The cells in view
share a measure for them. When it is used up, each further cell shows only the beginning of such a text and an ellipsis.

This beginning was too long in wide columns. Now it depends on what the signs cost: many light ones fit, only a few heavy ones. Sorting,
search, copying and export still use the whole value, and so do screen readers, except for the slowest texts.
