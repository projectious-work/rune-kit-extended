# live-charts: journeys (feature, v1)

## J1 A user follows data as it arrives

1. The chart is empty and live. The host appends samples in batches: they appear, the window ends at the newest one
   (`LIV-001`, `LIV-010`), and nothing is announced (`LIV-050`).
2. A value leaves the y window: it widens once and stays for the following ones (`LIV-021`).

## J2 A user keeps a view while data arrive

1. The user zooms into an old part: the chart pauses (`LIV-012`) and says so once (`LIV-052`).
2. Data arrive: the viewport stays exactly; the toggle reads "Paused, N new" (`LIV-011`, `LIV-013`).
3. The history limit drops the samples in view: the window keeps its width and begins where the data begin
   (`LIV-004`, `LIV-016`).
4. The user presses `F`: the window returns to the end with the width of the zoom (`LIV-010`, `LIV-015`). Panning back to
   the end does the same (`LIV-017`).

## J3 A user reads one value while data arrive

1. The user makes an item current, or points at a sample. Data arrive: item and readout stay on it (`LIV-030`,
   `LIV-031`).

## J4 The host corrects

1. A sample with a known x replaces; an older one is inserted; a bad one refuses the whole call (`LIV-002`,
   `LIV-003`).

## J5 Prices arrive

1. The last period is updated and new ones appended: the chart follows while the last period is in view, and reads
   "Paused, N new" when the user is elsewhere (`LIV-040` to `LIV-042`).
