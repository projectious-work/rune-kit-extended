# Command palette (F-22)

Users can find and run any command by keyboard. `CommandPalette` of `view.patterns` (feature
`patterns`) is a modal overlay with a search field and a list of the host's commands.

It builds on Rune Kit: `Dialog` (modal layer, focus return), `TextInput`, `Keybind`, `search` (folding
of case and accents) and Rune's virtual rows. Rune Kit's `Combobox` does not fit: it is a form field
that chooses a value behind a trigger, without reasons for disabled entries or shortcuts.

Not in scope: the key that opens the palette (the host binds it and calls `open`), running a command,
nested commands, recently used commands, and marking the matched letters. The search field is a text
field with an active descendant, not the role `combobox`: Rune Kit keeps that setting to itself.

## Open questions

1. Should recently used commands come first? Recommendation: not in v1; the host can pass them first,
   and the order of the host breaks ties.
2. Should matched letters be marked? Recommendation: later, `rune_kit::search` already gives ranges.
3. Fuzzy matching of letters in order (`ofl` for "Open file")? Recommendation: no; it makes the order
   hard to predict.
4. Should the arrows wrap around at the ends? Recommendation: no; Home and End reach the ends.
