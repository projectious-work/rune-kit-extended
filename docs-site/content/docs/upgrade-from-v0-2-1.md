---
title: Upgrade from v0.2
description: "What to change in an application that used version 0.2.1 or 0.2.2, and how to go back."
weight: 17
icon: arrow-up
---

Most applications need a new version number and a few lines in `match` expressions. As a trial, the gallery of v0.2.1 was built
with this version: 16 lines in 12 files had to change, and the compiler named every place.

Versions 0.2.1 and 0.2.2 have the same interface, so this page is for both. The Rune revision, the Rust version and the names of the Cargo features stay the same.

## Steps

1. Keep a copy of the table arrangements that your application has stored, see [Going back](#going-back).
2. Set the new tag in `Cargo.toml`:

   ```toml
   rune-kit-extended = { git = "https://github.com/projectious-work/rune-kit-extended", tag = "v1.0.0", features = ["data-grid"] }
   ```

3. Run `cargo check` and correct what it reports with the sections below.
4. Read [What behaves differently](#what-behaves-differently). The compiler does not report these points.

## Add a last arm to `match`

`error[E0004]: non-exhaustive patterns`

Many enums can now get more values in a later 1.x version, so a `match` outside the library needs an arm for the rest:

```rust
match event {
    BoardEvent::Proposed(proposal) => self.decide(&proposal),
    BoardEvent::CurrentChanged(card) => self.current = card,
    _ => {} // new
}
```

For filters and changes, refuse what you do not know; [Stability](stability.md#two-rules-for-your-code) says why.

| Area | Enums |
|---|---|
| Tables | `Delimiter`, `PlanRow`, `Aggregate`, `BlockError`, `CellValue`, `Editor`, `FailureReason`, `Filter`, `PivotAggregate` |
| Plans | `BucketSize`, `CalendarMode`, `CapacityMode`, `Grip`, `Kind`, `LineKey`, `PlanChange`, `RoadmapLevel`, `Zoom` |
| Charts | `Average`, `AxisKind`, `Binning`, `ColorScale`, `Fault`, `Figures`, `HeatAxis`, `HeatData`, `HierarchyKind`, `Mark`, `Measure`, `StatData`, `StatItem`, `Grain` |
| Drawing of charts | `Axis`, `DragMode`, `HitValue`, `MarkerShape`, `PaintRole`, `PlotEvent`, `PlotInput`, `Primitive`, `Step`, `StrokePattern` |
| Forms and patterns | `AccessState`, `ActionFieldKind`, `ActionValue`, `BoardEvent`, `BreadcrumbEvent`, `CommandPaletteEvent`, `ConnectionState`, `Condition` of a form, `FieldError`, `FieldKind`, `FieldValue`, `FileDropEvent`, `FileRefusal`, `FormEvent`, `FormOutput`, `NumberError`, `NumberEvent`, `Problem`, `Property`, `PropertyInspectorEvent`, `ProposedValue`, `Rule`, `SaveState`, `StepState`, `TagEvent`, `TagRefusal`, `TransferEvent`, `TreeEvent`, `TreeOutput` |
| Documents | `LinkTarget` |
| Shared | `LinkChange`, `LinkFilter`, `ModelError` |

These enums have new values already:

| Enum | New values |
|---|---|
| `BoardEvent` | `LaneFolded` |
| `FieldError` | `IncompleteDate` |
| `FieldKind` | `List`, `Lines`, `Date` |
| `Filter` | `IsNot`, `NotContains` |
| `FormEvent` | `RowAdded`, `RowRemoved`, `RowMoved` |
| `Mark` of a chart | `Band`, `Bubbles` |
| `PaintRole` | `CriticalOpen`, `SummaryOpen`, `Critical`, `Above`, `Below`, `Whisker`, `Join` |
| `PlanChange` | `Pauses`, `Deadline`, `Constraint`, `Rename`, `Place`, `Add`, `Remove` |
| `PlotInput` | `Zoom` |
| `Primitive` | `Ribbon` |

`PlanChange` sends `Pauses`, `Deadline` and `Constraint` only after `GanttView::details(true)`, and the last four
only after `structure(true)`. Until you turn these on, a plan proposes what it did before.

## Add fields that are new

`error[E0063]: missing field`

| Struct | New fields | What to write |
|---|---|---|
| `Place` | `lane` | `..Place::new(column)` |
| `BoardCard` | `lane` | `..BoardCard::new(id, column, title)` |
| `Query`, `ViewConfig` | `condition` | `..Query::default()`, `..ViewConfig::default()` |
| `Messages` | `financial_close_bar`, `financial_summary_closes`, `gantt_zoom`, `gantt_delete_key`, `gantt_choose`, `plan_lane` | `..Messages::default()` |
| `ChartTokens` | `guide_width`, `axis_width`, `outline_width`, `strong_width`, `area_share` | `..ChartTokens::derive(&kit)` |
| `GraphTokens` | `edge_width`, `edge_strong` | `..GraphTokens::derive(&kit)` |
| `Series` | `computed` | build it with `Series::new` |
| `Look` of a plan | `critical`, `latest`, `pauses`, `planned` | `..Look::new(grid, &pending)` |

`PlanProposal` has the new field `breaks`, and applications cannot build it or `BoardProposal` themselves any more. Both come from the library.

## Build form fields with `FieldSpec::new`

`error[E0639]: cannot create non-exhaustive struct using struct expression`

`FieldSpec` can get more fields in a later 1.x version, so an application can no longer write it field by field. Every field has a
method:

```rust
FieldSpec::new("email", "Email", FieldKind::Text)
    .rule(Rule::Required) // rules
    .visible_if(Condition::Is(Id::new("contact"), FieldValue::Flag(true))) // condition
    .checked() // checked
    .help("We only use it for questions.") // help
```

You can still read and change each field of a value, such as `spec.rules = rules`. A pattern that takes a `FieldSpec` apart needs `..` at its end.

## Smaller changes of types

- `line_of` in `model::plan` returns only the points of the line, without the direction of its end.
- `CalendarEvent` and `RoadmapEvent` can be compared with `==`, but no longer implement `Eq`.
- `FormEdits` can no longer be sent to another thread, because forms now have date fields and Rune ties the state of a date
  field to the thread of the window. Keep it there; the values of the form, `FormState`, are not affected.

## What behaves differently

**Look at these first if your application fetches its rows from a server:**

- `Query` has a `condition` beside its `filters`, and both have to hold. Users can set one only where you show `FilterBuilder`, or
  where a stored arrangement has one. If your server cannot apply it, reject a request whose `condition` is not empty.
- The filters in a condition can also be `IsNot` or `NotContains`.

**What users notice:**

- In the calendar, the keys 2 to 6 choose work week, week, month, agenda and year.
- The columns of a data grid share its width until the user changes one.
- Headings are larger, and panels have more room inside. To keep the old sizes, see
  [the list of values](https://github.com/projectious-work/rune-kit-extended/blob/main/docs/specs/design-layer/v5/CHANGES.md).
- Lines and axes of charts are stronger, and values read as people write them: *Yes* and *No*, grouped numbers, names of months.
  Tests that compare drawn text or pictures need new expected values.
- In a color theme, fill your window with `c.page`. Cards and tables stand on `c.bg_base`.

The [changelog](https://github.com/projectious-work/rune-kit-extended/blob/main/CHANGELOG.md) lists everything that is new.

## Going back

Set the old tag again. Dashboards that the new version stored can still be read, and pivot tables too unless a filter in them is
`IsNot` or `NotContains`. Table arrangements cannot: they now have version 2, and v0.2 refuses them with `unsupported_version 2`. Use the copies from step 1, or let users arrange
their tables again. The rows themselves are not affected.
