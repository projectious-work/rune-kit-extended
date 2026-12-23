# forms-and-validation: journeys (feature, v1)

## FJ1 A user signs up
1. Type a short name and leave the field: the error appears under it (`FRM-002`, `FRM-006`, `FRM-031`).
2. Correct it while typing: the error goes (`FRM-003`).
3. Submit with missing fields: the first of them has the focus, the input stays (`FRM-020`, `FRM-032`, `FRM-023`).

## FJ2 A conditional field
1. Choose "company": the company field appears and is required (`FRM-004`, `FRM-030`).
2. Choose "private": it goes and does not block the submit (`FRM-004`, `FRM-022`).

## FJ3 A check by the server
1. Leave the user name: the host gets one request (`FRM-010`, `FRM-033`).
2. Change the name before the answer: the request is cancelled, its late answer is stale (`FRM-011`, `FRM-012`).
3. The answer says the name is taken: the error is shown (`FRM-006`).
4. The server rejects the submitted form: the message is shown and nothing typed is lost (`FRM-023`).

## FJ4 Cross-field rules
1. An end date before the start date, or a repeated password that differs, shows an error (`FRM-005`).

## FJ5 Keyboard only
1. Tab through the fields, choose with Space, submit with Enter (`FRM-034`).
