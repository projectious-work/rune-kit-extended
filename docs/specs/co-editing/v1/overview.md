# co-editing: overview (feature, v1)

Non-normative. Requirements (`COE-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Several people work in the same text, table, plan, board or form at the same time and see who does what where (F-150).

## Scope and non-goals

1. **People and places** (`model.base`): who is there, under the name of an account or a pseudonym, and where each one is.
2. **Merging** (`model.base` and the model of each component): changes that were made at the same time become the same for
   everyone, with an undo for the own steps.
3. **What shows** (`view.patterns` and each component): edges, signs, carets and names, a list of the people and a switch that
   hides the others.

**Non-goals:** a network, a server, sign-in, rights, chat; the free canvas, which has its own requirements and uses the same
people; views that only show something: calendar of a plan, workload, portfolio, roadmap, capacity and network. A host can
mark any element with `attended`, such as the chart builder, a picture that is edited or a chess board.

## Success criteria

- In the gallery two people write in one document and move cards on one board, also after one of them was offline.
- Random runs with three windows, delayed messages and undo always end with the same document.

## Assumptions and dependencies

- The host gives every message to every window in one order. A database, a queue or a room of a server does that.
- The host knows who is signed in, and checks rights before it passes a message on.
- Everyone uses the same limits and the same version of the library.

## Decisions and alternatives

- **One common order instead of data types that merge in any order.** The messages stay small and an undo is simple. The
  alternative, which needs no common order, keeps every deleted letter and needs identities for each letter; it can be added
  behind the same names.
- **Changes instead of whole documents.** What two people change in different places both counts.
- **The host keeps its records.** A component that shows records of the host merges changes of these records; the host
  decides whether to use that or its own way, and can still show the people.
- **Names beside colors.** Up to eight colors, given out by the host with `tinted`; more people share colors, never signs.
- **A margin for signs in the block editor** as soon as others may come, so that no line moves when they do.

## Risks

| Risk | Level | Response |
|---|---|---|
| A host passes messages on in different orders | medium | `Gap` says that a message is missing; the gallery shows how a host does it |
| Two people replace the same words at the same time | low | Both versions stay, one behind the other |
| Someone removes a block while another writes in it | low | The block goes with the new words; undo of the first one brings the block back as it was then |
| Two windows with the same name | low | The documentation asks for a name for each window |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without it; stored documents are not affected.
