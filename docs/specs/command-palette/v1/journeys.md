# Journeys

- **J1 Find and run.** The host opens the palette, the user types part of a title without accents,
  chooses with the arrows and presses Enter. The host gets one `Run` event; the focus is back.
- **J2 Disabled.** The user reaches a disabled command, reads its reason and presses Enter and the
  command. Nothing is reported and the palette stays open.
- **J3 Nothing found.** A search without a match shows the preset; Enter does nothing.
- **J4 Thousands.** With 5000 commands only the visible ones are built; End reaches the last one.
- **J5 Leave.** Escape and a press outside close the palette, report `Closed` and return the focus.
- **J6 Translated.** The host replaces `Messages`; no English text remains.
