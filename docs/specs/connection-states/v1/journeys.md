# connection-states: acceptance journeys (feature, v1)

## J1 Going offline

1. Online and connecting show their text and no button (`CNS-010`).
2. Offline shows retry. Press it by pointer, `Enter` and `Space`: one report each (`CNS-005`).

## J2 Saving

1. Saving, waiting and failed show their count and never the text of saved; failed is an alert with retry
   (`CNS-004`, `CNS-011`, `CNS-012`).
2. Saved shows its text and no button.

## J3 A conflict

1. Two conflicts show both values side by side; the status names the count (`CNS-020`, `CNS-022`).
2. Keep mine of one and take theirs of the other: one event each with identity and choice. Both stay until the
   host removes them; then nothing shows (`CNS-021`, `CNS-023`).

## J4 Refused and signed out

1. The permission notice names action and reason (`CNS-030`).
2. The expired session is an alert; sign-in reports once; without a handler it is disabled (`CNS-031`).

## J5 Texts

1. Replace every message: no English text of the library remains (`CNS-002`).
