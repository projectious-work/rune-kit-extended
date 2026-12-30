# notation-diagrams: requirements (feature, v1)

Normative, *EARS* style. IDs `NDG-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them. Both kinds are drawn with the pen of `drawings@v1`; its requirements for the view hold here too.

## Formulas

- **NDG-010** Names, labels, statements and rules SHALL have formulas between dollar signs only if the application asks for them.
  Without the feature `math`, they SHALL stay as they are written.
- **NDG-011** The line below the drawing SHALL show formulas as formulas. A voice SHALL read them in words, as `math-typesetting@v1`
  says.

## Commutative diagrams

- **NDG-020** If an identity occurs twice, an arrow names an unknown object or arrow, a place or a bend is no number, a place lies
  outside of the grid, or there is more than the limits allow, then the model SHALL refuse the diagram with a code.
- **NDG-021** Objects SHALL stand in columns and rows. The names of a row SHALL share one baseline. Two columns SHALL have room for
  the labels of the arrows between them.
- **NDG-022** Arrows between the same two objects SHALL run beside each other, and so SHALL arrows there and back.
- **NDG-023** An arrow without a bend SHALL go around an object in its way, if a bend of at most 55 degrees is enough. An arrow
  from an object to itself SHALL be a loop where there is room.
- **NDG-024** A label SHALL stand on the outer side of its arrow, or where the application says. It SHALL keep clear of names,
  labels and other arrows where one of its places does.
- **NDG-025** WHEN the application names arrows that follow each other, the drawing SHALL let this way stand out. If they do not
  follow each other, then nothing SHALL change.
- **NDG-026** Each object, each arrow and each arrow between arrows SHALL be a part of the drawing. A voice SHALL say its ends and
  what its look means.
- **NDG-027** Monomorphisms, inclusions, epimorphisms, isomorphisms, equalities, elements, arrows that follow from others, pullbacks and
  pushouts SHALL have their usual signs, which can be put together.

## Proof trees

- **NDG-030** If the steps are not one tree, an identity occurs twice, a premise is unknown, or there are more steps or levels
  than the limits, then the model SHALL refuse the proof with a code.
- **NDG-040** Premises SHALL stand side by side above their conclusion, which stands in the middle below them. Trees SHALL stand
  as near to each other as they can without covering anything. The statements of a level SHALL share one baseline.
- **NDG-041** Each statement SHALL be a part of the drawing. A voice SHALL say its rule and its premises, or that it is assumed.
  Parts SHALL be read from the premises to the last statement.
- **NDG-042** A line SHALL be solid, double, dashed or missing, as the application says. A rule without premises SHALL have a line.

## Quality

- **Performance efficiency (capacity):** the largest diagram and the largest proof are arranged and drawn (`NDG-020`, `NDG-030`).
- **Interaction capability (accessibility):** each part is reached with keys and read out (`NDG-026`, `NDG-041`).

## Security and data

Texts may come from others. They are drawn as plain text or as formulas, whose limits `math-typesetting@v1` sets. *Denial of
service:* objects, arrows, steps and levels have limits (`NDG-020`, `NDG-030`). No secrets, authentication or cryptography.
