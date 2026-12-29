# purposeful-motion: acceptance journeys (feature, v1)

## J1 Follow a change

1. Add a notice with `appear`: halfway it stands lower and is paler than at the end; its button works at once (`MOT-001`, `MOT-004`).
2. Unfold a line: the height grows. Close it halfway: it shrinks from there and never jumps (`MOT-001`, `MOT-005`).
   Its button can no longer be focused or pressed, and the accessibility tree does not name it (`MOT-008`).
3. Change the order of a list with `travel`: an entry passes between its two places (`MOT-001`).
4. Change the content with `swap`: it stays in its place (`MOT-001`).

## J2 Reduced motion and themes

1. Ask for reduced motion and repeat J1: no height and no place lies between start and end (`MOT-003`).
2. A theme sets all durations to 0.05 s: after that time everything rests. A theme that asks for longer than its `page`
   gets `page`; with another density the notice of J1 starts at another distance (`MOT-002`).
3. Open a window that already holds an unfolded line: nothing moves, neither that line nor a notice made with `appear`; and nothing moves without a change (`MOT-006`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `MOT-001`, `MOT-004`, `MOT-005`, `MOT-008` | test | J1 |
| `MOT-002`, `MOT-003`, `MOT-006` | test | J2 |
| `MOT-008` (documentation) | review | the comment of `unfold` |
| `MOT-007` | test | the elements of J1 keep key, role and name |
