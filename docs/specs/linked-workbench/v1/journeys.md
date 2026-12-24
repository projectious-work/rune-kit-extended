# linked-workbench: acceptance journeys (feature, v1)

## J1 Follow the selection

1. Select a record by pointer, then by keyboard: chart and note show it (`LWB-010`, `LWB-020`).
2. Sort and filter: the linked record stays; hidden by the search, the page says so (`LWB-011`, `LWB-012`).
3. Move, close and restore a panel; its content is still of the linked record (`LWB-001`).

## J2 Late answers

1. Hold answers back, select A, then B. Both panels load (`LWB-022`).
2. Deliver A's answers, last asked first and first asked first: both are discarded and B still loads (`LWB-021`).
3. Deliver B's answers: B is shown. Deliver A's afterwards: nothing changes.
4. Select A, B, A: the answers of the first selection of A are outdated too (`LWB-021`).
5. Turn holding off: all held answers arrive (`LWB-024`).

## J3 Failure

1. Fail the history of the linked record: the panel shows the reason; the note is not touched (`LWB-023`).
2. Retry: a new request; deliver it: the chart is shown.
3. Fail an outdated request: nothing changes (`LWB-021`).

## J4 Edit

1. Edit `orders` and `target` of the linked record: the chart changes at once, without a request (`LWB-030`).
2. Undo: the chart shows the old value.
