# syntax-diagrams: acceptance journeys (feature, v1)

## SJ1 Understand a format

1. The user sees the rules of a number, finds what can be left out above the track and what repeats below it
   (`SYD-020`, `SYD-021`).
2. The user presses the box `digit` and the application shows its rule (`SYD-031`).

## SJ2 Write rules

1. The user types a rule and sees the diagram change.
2. The user forgets a bracket and reads the line and column where it begins (`SYD-012`).

## SJ3 On a phone

1. A long rule continues in further rows and can be read without moving sideways (`SYD-023`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `SYD-010` to `SYD-016` | test | `src/model/drawing/syntax/tests.rs`: the forms, errors, limits, 2,000 made grammars written and read, 50,000 made texts, `many_brackets_and_long_rules_make_little_work`, `the_largest_grammars_are_drawn_whole` |
| `SYD-020` to `SYD-025` | test | The same file: 1,500 made grammars, each in four widths; `syd_023_long_rules_fit_into_a_narrow_pane` in `tests/syntax_diagrams.rs` |
| `SYD-030`, `SYD-031` | test | `each_box_and_each_name_is_a_part_that_tells_its_rule`, `a_box_leads_to_its_rule`; the words in `tests/drawing_kinds.rs` |
| Page of the gallery | test, picture | `tests/syntax_diagrams.rs`, `tests/drawing_pages.rs`, `design/` |
