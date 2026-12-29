# media-views: acceptance journeys (feature, v1)

## MJ1 Go through the images

1. The user goes to the next image, presses a small one and sees a failed one with its reason (`MVW-001`, `MVW-002`,
   `MVW-010`, `MVW-011`).

## MJ2 Keyboard only

1. The user goes through the images with the arrow keys, Home and End (`MVW-011`).

## MJ3 Swipe

1. A swipe shows the next image (`MVW-011`).

## MJ4 Compare

1. The user moves the line by pointer and keys (`MVW-013`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MVW-001`, `MVW-002`, `MVW-010`, `MVW-011` | test | MJ1 to MJ3 |
| `MVW-012` | inspection | The component asks for no time |
| `MVW-013` | test | MJ4 |
| `MVW-014` | test | A comparison of a wide and a square image |
| `MVW-020` | test | Measured distances and sizes for touch; pictures light, dark and 360 points wide |
