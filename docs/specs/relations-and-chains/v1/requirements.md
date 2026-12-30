# relations-and-chains: requirements (feature, v1)

Normative, *EARS* style. IDs `RCH-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Data

- **RCH-010** If an identity occurs twice among entities and relations, an end names an unknown entity, or a relation has
  fewer than two ends, then the model SHALL refuse the data with a code.
- **RCH-011** If there are more entities, relations, attributes or ends than the limits, then the model SHALL refuse the
  data with a code.
- **RCH-050** If two steps have one identity, a branch starts or ends at a step that is not in the chain itself, comes back
  before it leaves, or has no steps, a row has no steps, or a limit is exceeded, then the model SHALL refuse the chain with
  a code. A branch SHALL be allowed only where the steps stand in a line.

## Entities after Chen

- **RCH-020** Entities, relations and attributes SHALL NOT cover each other, and no line to an attribute SHALL go through
  another attribute of the same owner.
- **RCH-021** The line of a relation SHALL go through no entity and no relation that it does not belong to.
- **RCH-022** Each end SHALL say whether one or more things belong to it. WHERE a relation has two ends, the line of an
  entity whose things all take part SHALL be double.
- **RCH-023** Weak entities, identifying relations and attributes with several values SHALL have a double outline,
  calculated attributes a dashed one, and the names of keys SHALL be underlined.

## Entities as tables

- **RCH-030** Tables SHALL NOT cover each other. Lines SHALL have right angles only and SHALL go through no table.
- **RCH-031** Each end of a line SHALL show the least and the greatest number at the edge of its table, and two ends
  SHALL keep apart.
- **RCH-032** WHERE a relation has attributes or more than two ends, the drawing SHALL show it as a table of its own that
  is joined to each of its entities.
- **RCH-033** The names of relations and roles SHALL stand beside their lines, not on them, wherever there is room.

## Chains

- **RCH-051** Steps in a line SHALL stand on one middle and SHALL NOT cover each other, whatever their shapes are.
- **RCH-052** Bands SHALL fit into each other without arrows. Wide arrows SHALL take the place of the arrow between
  their neighbours. An arrow SHALL lead to every other step.
- **RCH-053** Branches SHALL stand beside the chain, shorter ones nearer to it, and a step to which one comes back SHALL
  wait for its last step.
- **RCH-054** In rows, every other row SHALL run back, so that each row begins below or above the end of the one before.
- **RCH-055** On a circle the steps SHALL follow each other clockwise from the top, and the last one SHALL lead to the
  first one.
- **RCH-058** The state of a step SHALL be shown by a sign or a shape of the outline, not by color alone.

## Quality

- **Performance efficiency (capacity):** a diagram at the limits is arranged without being cut off (`RCH-041`, `RCH-057`).
- **Interaction capability (accessibility):** everything that the picture says can be read out (`RCH-040`, `RCH-056`).

- **RCH-040** Every entity and every relation SHALL be a part that can be selected, with its attributes, or its ends and
  their numbers, in words.
- **RCH-056** Every step SHALL be a part that can be selected, with its detail, its state and the steps after it in words.
- **RCH-041** Texts of any length SHALL be drawn, shortened after 40 letters; the whole text SHALL be read out.
- **RCH-057** Names of steps SHALL break into up to three lines at their spaces.

## Security and data

Names may come from others. They are drawn as plain text and never run. *Denial of service:* every number has a limit
(`RCH-011`, `RCH-050`), and drawn texts are shortened (`RCH-041`). No secrets, authentication or cryptography.
