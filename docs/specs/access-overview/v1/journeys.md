# access-overview: acceptance journeys (feature, v1)

## J1 See what the application can reach

1. Four accesses, one in each of the states active, ending, remembered and missing: the list shows them in the order of
   the host with name, rights, kind, state and detail, and announces two active accesses (`ACC-003`, `ACC-010`,
   `ACC-011`).

## J2 End an access

1. Only active accesses have a button; its name contains name and kind (`ACC-015`, `ACC-016`).
2. Press it by pointer, `Enter` and `Space`: one report each, and the entry does not change (`ACC-004`, `ACC-012`).
3. The host passes `Ending`: the button is disabled, a press reports nothing, the count stays (`ACC-013`).
4. The host passes `Active` with a reason: the reason shows, and the button works again (`ACC-014`).
5. The host passes `Remembered`: the button is gone and the count is one less (`ACC-012`, `ACC-015`).

## J3 The status bar

1. The summary names the active accesses only; its button reports once for each press (`ACC-020`, `ACC-022`).
2. With a very long name the button stays inside the window, and the accessible name is complete (`ACC-021`).
3. Without an active access the count is 0 and no name shows (`ACC-020`).

## J4 Nothing to show

1. No access: the list says so, and there is no element with the role list (`ACC-011`).
2. No handlers: the buttons that end an access are disabled, and the summary has none (`ACC-005`).

## J5 Texts and names

1. Replace every message: no English text of the library remains (`ACC-002`).
2. An access named `{kind} {end}` keeps that name, and identities with `/` give no key twice (`ACC-006`, `ACC-007`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `ACC-001` | inspection | Review of the source; the fitness functions `no-ambient-access` and `module-dependencies` |
| `ACC-002`, `ACC-006`, `ACC-007` | test | J5 |
| `ACC-003`, `ACC-010`, `ACC-011` | test | J1 and J4; the signs in the pictures of the stories |
| `ACC-004`, `ACC-012` to `ACC-016` | test | J2 |
| `ACC-005` | test | J4 |
| `ACC-020` to `ACC-022` | test | J3 |
| `ACC-010`, `ACC-012`, `ACC-020` | demonstration | The example `access` of the gallery page `states` |
