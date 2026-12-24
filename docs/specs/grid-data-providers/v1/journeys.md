# grid-data-providers: acceptance journeys (feature, v1)

## J1 Read a remote table

1. Open: one block and the next are asked for; rows show as loading (`GDP-001`, `GDP-002`).
2. Answer in reverse order: both are shown. Answer again: `Stale` (`GDP-003`).
3. Scroll to the end of a table of unknown length: a short block ends it (`GDP-011`, `GDP-012`).
4. Scroll far: old blocks are dropped, the cache stays within its limits (`GDP-005`, `GDP-020`, `GDP-021`).

## J2 Sort and select

1. Select a row, sort: open requests are cancelled, their late answers are `Stale`, the row stays selected
   (`GDP-004`, `GDP-051`).
2. A provider without sorting and search offers no sort button, no sortable header and no search field (`GDP-050`).
3. A search that finds nothing shows the no-result preset (`GDP-052`).

## J3 Failure

1. A block fails: its rows say not loaded; *Try again* asks for that block alone and gives the grid the focus
   (`GDP-040` to `GDP-042`).
2. A block of the wrong size or with a repeated identity is refused and listed (`GDP-010`, `GDP-013`).

## J4 Edit while loading

1. Edit a cell, scroll far: the row stays cached and pending. Accept: the value is written and open requests are
   cancelled. Reject: the old value stays (`GDP-022`, `GDP-030`).
