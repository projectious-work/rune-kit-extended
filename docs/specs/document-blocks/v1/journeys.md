# document-blocks: journeys (feature, v1)

## J1 Read a report
A document with a chart block and a plan block shows both with caption and summary. The user reaches the chart by
keyboard, zooms it, scrolls far away and back: the viewport is as left. The table shows the values (`DBL-010`, `DBL-013`).

## J2 A broken block
A block with an unknown field shows the reason and its source; the text after it reads on (`DBL-004`, `DBL-011`).

## J3 A hostile block
A block over `embed_bytes`, nested too deeply, with too many items or a plan over thousands of years is refused with
`limit_exceeded` and nothing is drawn from it (`DBL-003`).

## J4 An application's own kind
An application registers `rune-note`; its block is drawn in the same frame, a refusal looks the same (`DBL-005`).

## J5 A new version of the source
Text is appended; unchanged blocks keep their state (`DBL-001`).
