# image-editing: acceptance journeys (feature, v1)

## IJ1 Cut

1. The user cuts the image in the shape 1:1, undoes that and cuts it freely (`IME-002`, `IME-020`).

## IJ2 Mark and save

1. The user draws an arrow, covers a part and saves; the new image shows both (`IME-004`, `IME-005`, `IME-023`).

## IJ3 Keyboard only

1. The user adds a mark, moves it and removes it (`IME-022`, `IME-031`).

## IJ4 Turn

1. The user moves a mark and turns the image; the mark stays on what it marks (`IME-003`, `IME-022`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `IME-001`, `IME-023` | inspection | Review of the interface; IJ2 |
| `IME-002` to `IME-005` | test | Unit tests on the pixels, IJ1, IJ2, IJ4 |
| `IME-010` | test | Unit tests with images and marks that do not fit |
| `IME-020` to `IME-022` | test | Tests with a drag that is called off and with undo, IJ3, IJ4 |
| `IME-030`, `IME-032` | test | Measured distances and sizes for touch; pictures light, dark and 360 points wide |
| `IME-031` | test | IJ3 |
