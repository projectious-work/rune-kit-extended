# drag-parts: overview (feature, v1)

Non-normative. Requirements (`DRP-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

What has a place in a drawing can be dragged there, and the text beside the drawing says the new place (F-151). Until now only the
states of automata could.

## Scope and non-goals

1. **Places:** the parts of Petri nets, commutative diagrams, circuits, logic diagrams, Feynman diagrams and figures of geometry.
2. **Belonging:** an entry of a diagram of sets goes into another region, and a concept of a mind map onto another concept.
3. **Logic diagrams** get a place for each part, which a text can leave out.
4. **The pane** follows what is held at its edge.
5. **The editor** keeps the indentation when a line ends.
6. **Gallery:** the pages of these drawings.

**Non-goals:** new parts from a palette; dragging a wire, a line or an arrow itself. Some drawings have no place to give:
entities, process chains, proofs, syntax diagrams, quantum circuits and timing diagrams follow from the order of their lines and from
what belongs together. They are changed by their text.

## Success criteria

- Each of the drawings above can be arranged without a word of its text.
- After a drag only the line of that part has changed, or those that have to change with it.
- All of it works with keys and with a finger.

## Assumptions and dependencies

- The drag, the keys and the rule for a finger come from `edit-beside`, the texts from `diagram-texts` and `figure-texts`.

## Decisions and alternatives

- **The text stays the one source.** The view tells the application how far a part went; the kind of drawing knows which bytes of the
  text that changes. So there is one undo for both.
- **Wires follow.** A part of a circuit that leaves its wires behind would be taken apart by each drag. A wire that ends at the part
  takes a new way with right angles. Where more things meet, a new wire leads there, because nobody can say which one was meant.
- **A logic diagram stays arranged by itself.** Only what was dragged gets a place. The alternative, a place for each part as
  automata have, would end the arrangement with the first drag. The price: when signals are added later, the other parts can move
  and this one does not.
- **Constructed points do not move.** They follow from others, so that the construction stays right.
- **Dropping is an event of its own.** What counts is the part on which something lands, not how far it went.
- **What is arranged by the library gets its places with the first drag** in Feynman and commutative diagrams, where the arrangement
  has columns and rows as well. That of a Petri net without any place has none, so nothing can be dragged there, as in an automaton.

## Risks

| Risk | Level | Response |
|---|---|---|
| A drag connects parts of a circuit that were apart | low | A new way keeps clear of the ends of others; a part that is dropped on another one is connected, as on paper |
| A drag happens by accident | low | One step of undo; a finger moves only the selected part |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without the new functions; texts of logic diagrams with a place are refused then.
