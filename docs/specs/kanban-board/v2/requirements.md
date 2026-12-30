# kanban-board: requirements (feature, v2)

Normative, *EARS* style. IDs `KAN-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Data

- **KAN-001** A board SHALL be columns (identity, title, optional work-in-progress limit) and cards (identity, column,
  title, optional assignee, labels and due text), all given by the host. The order of the cards of a column SHALL be
  their order in the host's list.
- **KAN-002** A repeated identity of a column or a card SHALL give `duplicate_id`, and a card of an unknown column
  `unknown_id`.
- **KAN-003** A move SHALL name the card, the place it had and the place it goes to (`RKA-016`); a place is a column
  and the card it stands before, or the end. Its inverse SHALL exchange the places. Applying a move SHALL give a new
  board or `unknown_id`; the old board stays.
- **KAN-050** A board MAY have lanes (identity, title) that go through all columns, in the order of the host. Each card of
  such a board SHALL name its lane; a repeated lane SHALL give `duplicate_id` and a card of no or an unknown lane
  `unknown_id`. A place on it SHALL name the lane too. A board without lanes SHALL ignore the lanes that cards name.

## Display

- **KAN-010** The view SHALL draw the columns side by side with their title, the number of their cards and, for a
  column with a limit, count and limit as text. A column at or over its limit SHALL say so in words (and not only by
  color).
- **KAN-011** A column without cards SHALL say so, and a board without columns SHALL say so. Long titles SHALL be cut
  off on screen and stay whole for assistive technology.
- **KAN-012** Columns that do not fit the width SHALL be reachable by scrolling sideways, each column's cards by
  scrolling up and down. The selected card and the target of a move SHALL be scrolled into view when keys or buttons
  change them.
- **KAN-013** The number of built cards SHALL depend on the visible height, not on the number of cards (`RKA-049`).
- **KAN-051** Each lane SHALL have a heading with its title and the number of its cards. The number and limit of a column
  (`KAN-010`) SHALL count the cards of all lanes, folded ones too. A cell without cards SHALL stay as high as one card.
- **KAN-054** A board with lanes SHALL scroll up and down as one and SHALL build only the lines in view, whatever the
  number of lanes and cards (`KAN-013`).
- **KAN-055** The heading of a lane SHALL fold and open it and report `LaneFolded`; the host SHALL be able to do the same.
  A folded lane SHALL keep its heading and hide its cards, and a card in it SHALL not be picked up. The choice SHALL stay for new boards that have the lane.
- **KAN-056** The heading of a lane SHALL stay in view at the left while the board scrolls sideways.

## Selection and moving

- **KAN-020** The selected card SHALL be kept by identity. A click or the keys SHALL select it and report
  `CurrentChanged` once; a new board without it SHALL clear it.
- **KAN-021** Moving SHALL be off unless the host turns it on. The host SHALL be able to lock cards. A locked card and a
  card with an open proposal SHALL NOT be moved, and the view SHALL say why.
- **KAN-022** The user SHALL be able to move a card by dragging it, by keys, and by buttons that need no drag
  (`RKE-016`). While a card is held, a mark SHALL show where it would be inserted.
- **KAN-023** While a card is held, the view SHALL say column and position, and the column it would exceed SHALL show
  that. Picking up, each step by keys or buttons, proposing and cancelling SHALL be announced.
- **KAN-024** A finished move to another place SHALL report exactly one `Proposed` with a `BoardProposal`; a move to the
  same place, a cancelled gesture and Escape SHALL report nothing. The view SHALL change no card.
- **KAN-025** A limit SHALL NOT prevent a move.
- **KAN-052** Up and Down SHALL go on from the end of a cell to the next lane that is open and has cards in the column;
  Page Up and Page Down SHALL go to such a lane directly. Left and Right SHALL stay in the lane.
- **KAN-053** A held card SHALL be able to go to each cell of every open lane, also an empty one, by dragging, by the keys
  of `KAN-052` and by two buttons, and the view SHALL say the lane with the column. A change of the lane alone SHALL
  be a move (`KAN-024`).

- **KAN-060** While a pointer or a finger drags a card, the card SHALL float above the board at the point where it was taken,
  with a shadow, and its old place SHALL stay visible but pale. It SHALL be said once only.
- **KAN-061** While a card is held, its target column SHALL have another ground and an edge, on a board with lanes the cell and
  the heading of the column another ground. On a board without lanes the cards below the target SHALL make room for a dragged
  card, and that room SHALL not make the target jump.
- **KAN-062** The host SHALL be able to close columns. A closed column SHALL have a lock and say in its name that it takes no
  cards; while a card of another column is held it SHALL say so on screen too, and its cards SHALL step back. A drop on it SHALL
  report nothing and say why; keys and buttons SHALL pass it by, and say so where no open column follows. Cards SHALL be able
  to leave a closed column and to change their order in it.
- **KAN-063** Where all columns fit beside each other with at least 216 points each, they SHALL share the width of the board up to
  360 points each, so that none is cut. Otherwise they SHALL be 272 points wide and scroll sideways.

## Answers and late updates

- **KAN-030** A pending card SHALL stay where the host has it and show the column it is proposed to go to. The host
  SHALL answer with `accept` or `reject` by the proposal's number; a repeated or unknown number SHALL be `Stale`.
- **KAN-031** A refusal SHALL be shown with the host's reason until it is dismissed or the next move starts.
- **KAN-032** A new board in which the held card is gone or in another column, the target column is gone, or the
  neighbor of the target left it, the card is in another lane or the target lane is gone
  SHALL cancel the move with a message and report nothing. A new board without the card
  of an open proposal SHALL drop that proposal.

## Access

- **KAN-040** The board SHALL be one focusable element with role, name and summary; columns SHALL be lists with a name
  that says their count and limit, or on a board with lanes the lane,
  cards items with title and facts, the selected card marked (`RKA-045`).
- **KAN-041** The keys SHALL be those of `keys`. Where moving is off, the moving keys SHALL do nothing.

## Quality

- **Performance efficiency (resource use):** 5,000 cards in 6 columns build no more card elements than 60 cards in the
  same window (`KAN-013`); 5,000 cards in 20 lanes build only the lines in view (`KAN-054`).
- **Interaction capability (accessibility):** 100 % of the actions work without a drag and without a pointer (`KAN-022`,
  `KAN-041`).
- **Reliability (fault tolerance):** each of the four late updates of `KAN-032` ends a move with a message and 0 events.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** columns, lanes, cards and reasons of the host may come from anyone.
*Tampering:* the view only proposes (`KAN-024`). *Elevation of privilege:* `editable` and locks are a matter of the
interface and no authorization; the host SHALL authorize each proposal. *Denial of service:* a frame costs what is
visible and the number of columns; an index is built once per board. Texts are drawn as plain text, never interpreted;
identities cannot form keys of other elements. *Information disclosure:* errors name identities only (`RKA-060`).
*Spoofing* and *repudiation* do not apply: events stay in the process and the view keeps no history.

**Data and class:** titles, names and dates as given by the host, in memory only; class set by the host.
**Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
