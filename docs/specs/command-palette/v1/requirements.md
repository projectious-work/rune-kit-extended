# Requirements

Basis: `RKE-025`.

## Behaviour

- **CMD-001** The palette SHALL be a modal overlay with a name; while closed it SHALL draw nothing.
- **CMD-002** The host SHALL own the commands. Each command SHALL have a unique identity and a title,
  and MAY have a group, keywords, shortcut keys and a reason why it is disabled. Of two commands with
  one identity only the first SHALL be listed.
- **CMD-003** Opening SHALL empty the search, choose the first command and focus the search field.
- **CMD-004** Closing by any way SHALL return the focus to where it was before the palette opened.
- **CMD-005** Running a command SHALL close the palette and report one event with its identity. The
  palette SHALL NOT run anything itself.
- **CMD-006** Escape or a press outside SHALL close the palette and report one event.

## Search

- **CMD-010** A command SHALL match when each word of the search is in its title, group or keywords.
  Case SHALL be ignored. A word without accents SHALL match with and without them; a word with
  accents SHALL match only with them (`rune_kit::search`).
- **CMD-011** Matches SHALL be ordered by these classes, and within a class by the order of the host:
  1. the title starts with the search; 2. a word of the title starts with it; 3. the title contains
  it; 4. the title contains every word; 5. every other match. An empty search SHALL list all
  commands in the order of the host.
- **CMD-012** A search without a match SHALL show the `StatePanel` preset for no results; a palette
  without commands SHALL show the preset for empty data.

## Keyboard and assistive technology

- **CMD-020** Up, Down, Home and End SHALL choose the command before, after, first and last, without
  wrapping, and SHALL bring it into view. The focus SHALL stay in the search field. With a modifier
  these keys SHALL act on the text.
- **CMD-021** Enter or a press on a command SHALL run it, unless it is disabled.
- **CMD-022** A disabled command SHALL be listed and reachable, SHALL show its reason, and SHALL be
  announced as disabled.
- **CMD-023** Shortcut keys SHALL be shown beside their command. The palette SHALL NOT handle them.
- **CMD-024** The search field SHALL name the chosen command as its active descendant; the list
  SHALL be a list box of options with their place and the number of matches.
- **CMD-025** A change of the search SHALL announce the number of matches.

## Quality

- **CMD-030** Only the commands near the visible part SHALL be built, also with thousands of commands.
- **CMD-031** Every text of the palette SHALL come from `Messages`, every color from the `Kit`.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the search text comes from the user, the commands from the
host. *Tampering* and *elevation of privilege:* the palette runs nothing itself; it reports the identity of a command,
and a disabled one is never reported (`CMD-005`, `CMD-022`). The host decides what a user may do. *Denial of service:*
only commands near the visible part are built (`CMD-030`). *Spoofing*, *repudiation* and *information disclosure* do
not apply: all of it stays in the process of the host.

**Data and class:** search text and command titles, in memory only; class set by the host. **Retention and deletion:**
nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
