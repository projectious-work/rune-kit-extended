# drawings: requirements (feature, v1)

Normative, *EARS* style. IDs `DRW-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## The pen

- **DRW-010** A kind of drawing SHALL be plain data that puts marks and parts on a `Sketch`. It SHALL name colors, widths and
  sizes of letters only by their meaning.
- **DRW-011** If a mark has a place that is no number or lies too far out, or there are more marks or parts than the limit,
  then the pen SHALL leave it out, and the drawing SHALL tell that something is missing.
- **DRW-012** Every text of the library in a drawing SHALL come from `DrawingMessages`, with its English form as its name.

## The view

- **DRW-020** The view SHALL take all colors, widths and letters from the tokens, SHALL draw connections thinner than data, and
  SHALL give letters on a color at least the contrast 4.5 to 1.
- **DRW-021** The view SHALL open a drawing as a whole if that needs no scale below 70 percent, and SHALL enlarge a small one to
  at most 140 percent. A larger one SHALL begin at its upper left corner at a scale that `NED-029` allows.
- **DRW-022** WHEN the user presses a part or moves to it with the arrow keys, the view SHALL select it, say it in words and report
  it. A double press or Enter SHALL report that it is opened. Escape SHALL select nothing.
- **DRW-023** The drawing SHALL be a list for assistive technology with one entry for each part in view, and SHALL be summed up in
  one sentence.
- **DRW-024** WHEN the application gives a new picture, the zoom SHALL stay, and the selection SHALL stay if its part is still
  there.
- **DRW-025** The view SHALL show loading, empty and failed data as `NWL-027` says, and SHALL export a drawing and the list of
  its parts.

## Automata

- **DRW-030** If an identity occurs twice, a transition names an unknown state, a place is no number, or there are more
  states or transitions than the limit, then the model SHALL refuse the automaton with a code.
- **DRW-031** An arrow SHALL go around the states that it does not belong to, if a bend of at most 70 degrees is enough. Two
  arrows to and fro SHALL bend away from each other.
- **DRW-032** All states SHALL have the same size. An accepting state SHALL have a second ring, and a start an arrow from nowhere.
- **DRW-033** Symbols between the same two states SHALL share one arrow. The name of an arrow SHALL keep clear of states, names and
  other arrows where one of its places does.
- **DRW-034** WHEN the application lets the automaton read a symbol, the run SHALL take every transition for it from all active
  states, and the drawing SHALL show the active states and the ways taken.

## Petri nets

- **DRW-040** If an identity occurs twice, an arc does not lead between a place and a transition, an arc takes no token, or
  a place holds more tokens than it has room for, then the model SHALL refuse the net with a code. The limits SHALL be refused
  as `DRW-030` says.
- **DRW-041** A transition SHALL fire only if its places hold enough tokens, those of its blocking arcs hold none, and its
  results have room. It SHALL change nothing otherwise.
- **DRW-042** Up to nine tokens SHALL show as dots, more as a number. A transition that can fire SHALL be filled.

## Quality

- **Performance efficiency (capacity):** the largest automaton is arranged and drawn (`DRW-030`).
- **Interaction capability (accessibility):** each part is reached with keys and read out (`DRW-022`, `DRW-023`).

## Security and data

Names may be personal data. They are held in memory only and drawn as plain text; a long one is cut off. *Denial of
service:* states, transitions, marks and parts have limits (`DRW-011`, `DRW-030`, `DRW-040`). No secrets, authentication or
cryptography.
