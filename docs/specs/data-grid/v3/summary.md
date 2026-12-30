# Tables that stay quick with many prepared texts

## In short

A table with prepared texts in many cells can no longer freeze the window, and a stored arrangement from a stranger can no longer hold
thousands of filters. Before, only each cell was checked alone.

## What changes

| Topic | Before | After |
|---|---|---|
| Long text in a cell | Laid out whole, although only its beginning is visible | Only the visible part is laid out; it looks the same |
| Slow texts in many cells at once | Each cell checked alone; together they stopped the window | Counted together; the later ones show only their beginning |
| Stored arrangement | Any number of filters and values | At most 256 filters, 256 sorted columns and 100,000 filter values |
| Formula after a space, or with a full-width sign, in exported text | Exported as it is; some spreadsheets run it | Gets the apostrophe like other formulas |

## What it looks like

An application sees the refusal as the error it already knows:

```rust
let refused = state.set_config(arrangement_with_257_filters);
assert_eq!(refused, Err(ModelError::LimitExceeded { limit: "filters" }));
```

## What you decide

| Point | What it means |
|---|---|
| Applications cannot change the limits | They stand far above everyday tables. |
| Everyday text can be shortened in a very large window | Hundreds of cells in view with text in Tibetan, Shan, Khmer or Burmese exceed the measure; the later ones then show only their beginning. |
| The hint of a cell ends after 1,000 characters | Screen readers, copying and export still get the whole text. |

## Status

| Step | State | Deviation |
|---|---|---|
| Limits and their tests | done | They are built before this contract, because the test found the gap late |
| Entry in the changelog | done | None |
| Security test of the release | done | Passed on 2026-12-30 on the code that is on `main` |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that store arrangements above the limits | Reduce the filters; such an arrangement is refused. Going back means doing nothing. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Prepared texts cannot stop the window, not even in all cells at once, and the values stay complete. | `DGR-043`, `DGR-049`, `DGR-050` |
| An arrangement above a limit is refused, and the old one stays. | `DGR-011` |

## The contract in prose

The data grid shows, sorts, filters, edits and exports large tables. All of this stays as it was.

Some texts take far more work to draw than their length suggests. A cell shows only the first 1,000 characters of such a text and an
ellipsis. Now the cells in view are also counted together, so many smaller texts of this kind are shortened too. The same holds for the
line of totals and for the filters. Sorting, search, copying and export still use the whole value.

Of every text a cell draws only the letters that have a place in it. It looks as before. The hint that appears for a text that is cut
short shows its first 1,000 characters.

An application can store how a user arranged a table and load it again. The version and the widths are already checked. Now the number
of filters, of sorted columns and of filter values is checked too, and the texts to search for. If a limit is exceeded, loading gives an
error with its name, and the table keeps its arrangement.
