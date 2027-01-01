# diagram-texts: overview (feature, v1)

Non-normative. Requirements (`DGT-NNN`) are in `requirements.md`; names and the notations in `interfaces.toml`.

## Goal

Petri nets, mind maps, entities with relations, process chains, proofs and commutative diagrams can be written as text, with help
while writing (F-151).

## Scope and non-goals

1. **Notations** (`model.drawing`): `parse`, `write`, `suggest` and `hints` for six kinds of drawings.
2. **Gallery:** the pages for state machines, mind maps, entities and processes, and diagrams and proofs draw from the text beside them.

**Non-goals:** dragging parts of these drawings, which is a package of its own; reading whole files of Mermaid, TikZ or PNML; an editor
that keeps the indentation when a line ends.

## Success criteria

- A text from an entity diagram in Mermaid can be pasted and is drawn.
- An outline from a note can be pasted and becomes a mind map.
- Every example of the gallery can be changed and brought back.

## Assumptions and dependencies

- The editor, its list, its help and its marks come from `edit-beside`.
- The drawings come from `drawings`, `mind-map`, `relations-and-chains` and `notation-diagrams`; how they look does not change.

## Decisions and alternatives

- **Known notations first.** Entities are written as in Mermaid, a mind map as an indented list. For nets, chains, proofs and
  commutative diagrams no notation is common that people write by hand: PNML is XML, and the LaTeX packages give a grid or a stack in
  place of names. These have one line for each part, as an automaton has.
- **Additions to Mermaid have words of their own.** Weak entities, derived attributes, roles and relations of more than two
  entities are not in Mermaid. They are added in such a way that a text without them stays valid there.
- **The identity of a concept is its name.** Nobody wants to think of a name twice. Where two are the same, a number follows; a name of
  its own can be given. A concept that gets another name while it is selected loses the selection.
- **Formulas stand between dollar signs, as they are.** Between them a backslash is part of the formula, so that it can be copied
  from LaTeX.
- **Not all of Mermaid.** What the drawing has no place for is refused, so that nothing vanishes unseen. Only `UK` and remarks of
  attributes are passed over, because they stand in many texts. The list is in `interfaces.toml`, `[mermaid]`.
- **What an entity diagram names, it draws.** A relation is enough to have both entities, as in Mermaid.

## Risks

| Risk | Level | Response |
|---|---|---|
| Someone expects all of Mermaid | low | What cannot be read is refused with its place; the help shows what can be written |
| A text from elsewhere is very large | low | Limits for length and for each kind of part |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without the new functions.
