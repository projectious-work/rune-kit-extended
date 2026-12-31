# resource-catalog: requirements (feature, v1)

Normative, *EARS* style. IDs `RCA-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Resources

- **RCA-001** The host SHALL give each resource an identity that is unique in the catalog, a name, a kind and a state, and MAY give a
  place, a note and figures of use. Two resources with one identity SHALL give `duplicate_id` and change nothing.
- **RCA-002** When the host gives other resources, search, filters and the chosen resource SHALL stay. A chosen resource that is no
  longer shown SHALL be chosen no more, and a kind that no resource has any more SHALL no longer filter.
- **RCA-003** A use SHALL be `Usual`, `High` or `Critical` by its own limits; equal to a limit SHALL count as reached. A share that is
  missing or not finite SHALL be shown as not known, never as zero. A share outside 0 to 1 SHALL be drawn as the nearer end; its value
  SHALL be shown as the host wrote it.

## Display

- **RCA-010** The shown resources SHALL stand in the order of `status`, and within one state in the order of the host.
- **RCA-011** Each card SHALL show name, kind, place, state, note and figures. State and level of a use SHALL be told by a word and not
  by colour alone. A long text SHALL be cut with a sign; each SHALL hold at most `card_letters`.
- **RCA-012** The catalog SHALL show how many resources are in each state that occurs, and pressing one SHALL add it to the
  states that are shown or take it away again; with none of them all states are shown. It SHALL offer the first `kinds` kinds, if there is
  more than one, and a search in name, kind, place and note whatever the case.
- **RCA-013** The catalog SHALL say how many resources are shown of how many. Without resources, and when the filter hides all, it SHALL
  say so; in the second case it SHALL offer to show all.

## Choosing

- **RCA-020** In the list, the arrow keys SHALL choose the card beside, above or below, `Home` and `End` the first and last one, and SHALL
  bring it into view. `Enter` SHALL report `Opened`, `Escape` SHALL choose none.
- **RCA-021** A press on a card SHALL choose it, a press on the chosen card SHALL report `Opened`, and the keys SHALL go on from the
  pressed card.
- **RCA-022** Each change of the choice by the user SHALL be reported once. Changes by the host SHALL report nothing.

## Status card

- **RCA-030** A `StatusCard` SHALL show a label, a figure, a state and, if given, a note. With a handler it SHALL be a button that works by
  pointer, `Space` and `Enter`; without one it SHALL NOT take the focus.

## Access and texts

- **RCA-040** Every text SHALL come from `OperationsMessages` or from the host. The cards SHALL be a list box, each card an option whose
  name holds all that it shows.
- **RCA-041** Only the cards in view SHALL be built, the search field SHALL keep the first 200 letters of what is pasted, and no text SHALL hold the window for longer than the measure under "Quality".
- **RCA-042** With `compact`, everything SHALL fit into 390 points, and each control SHALL be at least as high as the target size of the
  design layer.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Performance efficiency: capacity | 20,001 resources with one hostile text of 40,000 characters in every field are drawn in under 12 seconds in a build without optimization, with fewer than 200 cards built | `RCA-041` |
| Interaction capability: operability | 100 % of the actions work without a pointer | `RCA-020`, `RCA-030` |

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** names and notes are untrusted input; services may report what others
wrote.

| Threat | Control |
|---|---|
| *Spoofing*: a name pretends another state | State and order come from the host's field only (`RCA-010`, `RCA-011`) |
| *Tampering* | The catalog changes no resource; it only reports what the user wants |
| *Repudiation* | Not the task of a view |
| *Information disclosure* | The host SHALL pass on only what the user may see |
| *Denial of service*: huge texts or many resources | `RCA-011`, `RCA-041` |
| *Elevation of privilege* | `Opened` is a wish and no authorization; the host SHALL check the rights of the user before it shows or does something |

**Data and class:** names, states and figures, in memory only; class set by the host. **Retention and deletion:** a new list
replaces the old one. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
