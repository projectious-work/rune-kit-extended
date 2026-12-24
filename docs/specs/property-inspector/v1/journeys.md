# property-inspector: journeys (feature, v1)

Each journey is an acceptance test in `tests/property_inspector.rs`.

1. **PJ1 Edit and undo.** The user types a name and presses Enter: one change with old and new value. The host
   applies it; the setting is marked changed. The host applies the inverse; the old value and no mark are shown.
2. **PJ2 Reset.** The user resets one setting, then a group: one change each; read-only settings stay.
3. **PJ3 Several objects.** Two objects differ: the setting reads mixed. Leaving the field proposes nothing;
   typing a value proposes it for both.
4. **PJ4 Invalid values.** A typed value that fails a rule proposes nothing and shows the error; Escape brings the
   value back. A wrong value of the host is shown as invalid.
5. **PJ5 Keyboard, folding, search.** With the keyboard only the user folds a group, searches, and changes a check
   box and a choice.
6. **PJ6 Long list.** With thousands of settings only the rows in view are built, and Tab reaches further ones.
7. **PJ7 Another selection.** Text typed for one object is dropped when the host selects another.
