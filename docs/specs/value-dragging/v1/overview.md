# value-dragging: overview (feature, v1)

Non-normative. Requirements (`DRV-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

People change a value where they see it: they drag the end of a bar, a point of a line, the value of a gauge or a place on a map, and the
data of the application follow.

## Scope and non-goals

Three views get a handler `on_move`: `ChartView`, `SpecialChart` and `MapView`. With it, values can be moved with the mouse, a finger
and the keyboard. The view proposes the new value; the application puts it into its data or refuses it.

**Non-goals:** parts of a whole (pies, donuts, treemaps, sunbursts, flows between parts), because one of them cannot change without the others;
places with two or three values that depend on each other (ternary, Smith); fields, distributions and what is computed from many values;
prices, slope charts and live charts; new or deleted values, which the table does.

## Success criteria

- What the user sees under the pointer is the value that the application gets.
- No chart changes because a page is scrolled or a chart is moved with a finger.
- Every value that a pointer can move can be moved by keyboard.
- Without `on_move`, every chart looks and acts as before.

## Assumptions and dependencies

- `core-charts`, `point-charts`, `stacked-charts`, `gauge-charts`, `polar-charts`, `range-charts`, `xy-charts` and `maps` are frozen and built;
  their keys, tables and events stay.
- `edit-beside` gives the table that the gallery writes into.

## Decisions and alternatives

- **The view proposes, the application decides.** So there is one source for the data, and undo is that of the application.
- **Steps of 1, 2 or 5.** A pointer hits no exact number. Steps that read well and are no finer than the data give values that a person would
  have typed.
- **A finger pulls a handle.** A finger that touches a chart mostly wants to scroll the page or move the chart. So a tap chooses a value first,
  and only its handle moves it.
- **Alt with an arrow key.** The arrow keys alone go from value to value, as before.
- **Values that stand close together are taken only once chosen.** Nobody could say which one a pointer means.
- **Special charts show a line or a ring in place of the changed chart.** Their layout can change with a value, and then the value would
  run away from the pointer.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Undo inside the chart? | No; the application has it. In the gallery, Ctrl+Z in the chart is that of the table |
| Both ends of an error bar or a band? | Not in v1; the table changes them |
| A value without a place, such as a gap? | Not in v1; the table fills it |

## Risks

| Risk | Level | Response |
|---|---|---|
| A value is changed by mistake | medium | Editing is off until the application asks for it; the cursor shows what can be taken; a press alone changes nothing |
| A drag gives a value that makes no sense | low | The application refuses it, and the chart shows its data again |

## Open points

None.

## Release and rollback

It comes with the next minor release of the library. It shows only where an application asks for it, and no stored data depend on it, so it is
taken back by a release without it.
