# Chemical formulas and structures

## In short

Applications can show formulas, reactions and molecules as textbooks print them. The author writes one line of text;
the library draws it in the font and colors of the application.

## What changes

| Topic | Before | After |
|---|---|---|
| Formulas and reactions | Plain letters | Raised and lowered numbers, charges, arrows with conditions |
| Molecules | Only as a picture from another program | Drawn from SMILES, the notation of most databases, or from chemfig |
| Reaction schemes | Not available | Structures with names, plus signs and arrows, which wrap on a phone |

## What it looks like

![Six molecules](design/molecules.png)

![The making of aspirin](design/scheme.png)

## What you decide

| Point | What it means |
|---|---|
| Notations of LaTeX | Texts for the packages mhchem and chemfig can be used; other commands of LaTeX are refused. |
| Font of the application | Formulas have the same letters as the text around them, not those of a printed book. |
| Colors of the elements | On in the large view, off in running text; a host can change both. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A molecule is never shown as its mirror image. | `CHN-012`, `CHN-013` |
| What the drawing cannot show is said in words. | `CHN-014`, `CHN-053` |
| A text that cannot be read is refused with the place of the fault. | `CHN-003` |
| It can be read in light and dark, by screen readers and on a phone. | `CHN-050`, `CHN-052`, `CHN-056` |

## The contract in prose

The application gives a text in one of three notations and gets a drawing or the reason why there is none. Formulas come
in the notation of mhchem, molecules in SMILES or in that of chemfig. Several of them can be put into a scheme with
arrows and names.

There are two components. One is only the drawing, for a cell or a sentence. The other has a title, a button that copies
the formula, one that writes all carbon atoms, and the usual export as a table, picture or document.

Where the window is narrow, formulas go on in the next line and structures get a little smaller. An application
switches all this on with the feature `chemistry`.
