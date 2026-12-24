# navigation-and-states: acceptance journeys (feature, v1)

## J1 Pages

1. Page 5 of 10 shows 1, …, 4, 5, 6, …, 10; page 3 of 5 shows all five (`NAV-010`).
2. Click 6, then Enter on next: the handler gets 6 twice, because the host kept page 5. Click 5: nothing (`NAV-011`,
   `NAV-051`).
3. Page 1: previous is disabled. Page 10: next is disabled (`NAV-012`).
4. Page 0 of 3 shows page 1; page 9 of 3 shows page 3; 0 pages shows no number; `usize::MAX` pages is drawn at
   once (`NAV-013`).

## J2 Path

1. Six crumbs: the first, the button *Show the whole path*, and the last two. Activate it: `Expanded`. With
   `expanded(true)`, all six appear (`NAV-020`, `NAV-021`).
2. Click the first: `Selected` with its identity. The last has no link role and is the current page.
3. The accessibility tree holds no separator (`NAV-022`).

## J3 Steps

1. Four steps in the four states: names such as `Step 2 of 4: Billing, has an error` (`NAV-030`).
2. Activate the first: its identity. Activate the current one: nothing (`NAV-031`).
3. Without a handler all steps are visible and disabled (`NAV-032`).

## J4 States

1. `loadable` with each variant: preset *Loading* with state busy, the content, *Nothing here yet*, and an alert
   with the host's text (`NAV-001`, `NAV-040`, `NAV-042`).
2. Set *Try again* on the failed preset and press Space on it: one call (`NAV-041`).
3. With reduced motion, two frames of the loading preset half a second apart are equal (`NAV-043`).

## J5 Texts and stories

1. Put a German `Messages` into the `Kit`: no English text remains (`NAV-002`).
2. A step labelled `{step}` is named `Step 1 of 1: {step}, done` (`NAV-003`).
3. The seven stories are drawn with three kits (`NAV-050`); overriding `step_error` changes the error sign (`NAV-052`).
