# relations-and-chains: overview (feature, v1)

Non-normative. Requirements (`RCH-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users read which things a system knows and what they have to do with each other, and the steps of a process (F-137).

## Scope and non-goals

1. **Entity diagrams** (`model.drawing`): two notations of the same data, after Chen and with crow's feet.
2. **Chains** (`model.drawing`): steps in a line, in rows or on a circle, with branches and usual process shapes.

Zoom, selection, keys, reading out and saving come from the view that all drawings share (F-129).

**Non-goals:** editing by dragging, reading SQL or Mermaid text, places given by the application, swimlanes, loops that lead
back in a chain other than the circle.

## Success criteria

- A user says from the picture whether an order can be without a customer.
- Nobody has to place a box by hand: no box, line or text covers another box.

## Assumptions and dependencies

- The pen, the parts and the view of the drawings (F-129), the arrangement in layers of `network-layouts@v1`.

## Decisions and alternatives

- **One set of data, two notations:** an application switches between them without new data.
- **The number stands at the entity it counts:** as in most tools for databases. In the notation of Chen it is a letter
  there, and a double line says that every thing takes part.
- **A relation with attributes or more than two ends becomes a table with crow's feet:** a line has no room for them, and
  a database needs that table too.
- **Lines with right angles between tables, straight ones after Chen:** both are what readers know.
- **Shapes and signs beside color:** a finished step has a check mark, the present one a strong outline, a later one a
  dashed one.

## Risks

| Risk | Level | Response |
|---|---|---|
| Many relations cross | medium | The order within the layers is improved; large models are shown in parts |
| A wide chain on a phone | medium | It can go down or in rows; the application chooses for its width |

## Open points

None.

## Release and rollback

Everything stands behind the Cargo feature `drawings`, which is off by default. An application that does not ask for it
sees no change. It is taken back by a release without it; no stored data depend on it.
