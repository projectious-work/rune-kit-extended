# mailbox: requirements (feature, v1)

Words in capitals follow RFC 2119. Names of types and keys are in `interfaces.toml`.

## Messages

- **MBX-001** The host SHALL give the messages. A list in which two have one identity SHALL be refused, and nothing SHALL change then. The
  host SHALL be able to add, replace and remove messages by their identity.
- **MBX-010** Messages SHALL stand below their day, the newest first. Days follow the time zone of the state.
- **MBX-011** Messages of one thread SHALL stand as one row at the time of the newest one, which says how many they are. Opened, the row SHALL
  show them below it. An open thread SHALL stay open when messages come.

## The list

- **MBX-020** Each row SHALL show the sender, the subject, the beginning of the text, the time, and, where they apply, a mark for unread, a
  flag, a sign for attachments, and labels. Its name for screen readers SHALL hold all of it, also what has no room.
- **MBX-021** With the layout `Below` each message SHALL take one line.
- **MBX-030** A press on the row of a thread SHALL open or close it. Where the message shows beside or below the list, opening a thread SHALL
  open its newest message too.
- **MBX-034** Where the name of someone holds another address than their own, the list and the fields SHALL show the address. An
  address that is too long for its place SHALL lose its middle, never its end.
- **MBX-036** The view SHALL show who else reads or answers a message, at its row and above its text.

## Selection and actions

- **MBX-040** The list SHALL be one stop of the `Tab` key. The keys of `keys` SHALL lead through it, and the row with the keys SHALL come
  into view.
- **MBX-043** The user SHALL be able to select several messages with the box of a row, with `Shift` and with the modifier of the platform,
  and all at once. The row of a thread SHALL select all its messages.
- **MBX-046** The host SHALL name the actions. A press or a key SHALL report the action with the selected messages, or with the one that has
  the keys. An action for a single message SHALL NOT be offered for several. Nothing SHALL change until the host changes it. After messages
  are removed, the keys SHALL go on from the next row. An open message that is removed SHALL close. Where it took
  the place of the list, the list SHALL have the keys then.
- **MBX-048** On touch, a row SHALL offer the actions that the host names for a swipe to each side. Each of these SHALL also be there without a
  swipe.

## Reading

- **MBX-060** An opened message SHALL show beside or below the list, or in its place. There, a button SHALL lead back to the same row.
- **MBX-062** Until the host gives the message, the view SHALL say that it loads; after a failure it SHALL show the reason and a button to try
  again. An answer for another message than the open one SHALL change nothing. A press on the message that is open SHALL be reported
  again, and SHALL change nothing of what shows.
- **MBX-064** A plain text SHALL be shown as it is written: none of its signs is markup, lines that begin with `>` are quotes, and web addresses
  are links. Brackets and dollar signs SHALL start no formula, neither here nor in Markdown.
- **MBX-070** The head SHALL show the subject, the sender with the address, the time, and the recipients of all three kinds. More than three of
  one kind SHALL wait behind a button that says how many they are.
- **MBX-071** Where the name of the sender holds another address, a warning SHALL name the address that the message comes from, with
  every letter of it up to `address_bytes`.
- **MBX-072** The view SHALL NOT ask the host for a picture from outside before the user or the host allowed it. It SHALL say how many are
  blocked and why. A picture that came with the message (`cid:`) or stands in its text (`data:`) SHALL show at once. A picture in a link
  SHALL show above the link. The view SHALL say how many pictures stand in tables and headings, where none can show.
- **MBX-073** `MBX-072` SHALL hold wherever the picture stands in the text, and however it is written.
- **MBX-074** A press on a link or a file SHALL only be reported.
- **MBX-075** A text above the limits SHALL show its beginning, and the view SHALL say so.

## Writing

- **MBX-050** Recipients SHALL be read as people write them: with and without a name, in angle brackets, with commas, semicolons and line
  breaks between them, and with separators inside quotation marks.
- **MBX-051** What cannot be a mail address SHALL stay as a marked recipient, and the view SHALL say why.
- **MBX-100** Each recipient SHALL be a chip with a button to remove it. The view SHALL report what the user types, and SHALL offer what the host
  answers. An answer to older letters SHALL be passed over. What the user typed and left SHALL become a recipient.
- **MBX-102** More recipients than `recipients` SHALL be refused, and the view SHALL say so.
- **MBX-104** The view SHALL report `Send` only if there is a recipient, each address can be right, and each file is ready; otherwise it SHALL say
  what is missing. Without a subject it SHALL ask once. While the message is sent, nothing in it SHALL change.
- **MBX-106** The text SHALL have a form, as in `block-editor`. Each change SHALL be reported, and the view SHALL show how the draft stands as the
  host says it. Each change SHALL give the draft a new number, which no other draft has. An answer of the host to an older number SHALL change nothing.
- **MBX-108** The quoted text SHALL be folded at first. The user SHALL be able to read it and to leave it out. Its pictures SHALL never load.

## Access and texts

- **MBX-110** Every text SHALL come from `MailMessages`, from the host or from the messages, in English and German.
- **MBX-111** Everything SHALL fit into 360 points, in light and dark colors, and each control SHALL be at least as high as the target size of the
  design layer. Where a draft has no room, the whole form SHALL scroll, and its text SHALL keep a least height.
- **MBX-112** Every action SHALL work by pointer and by keys.

## Quality

- **MBX-080** With 100,000 messages in threads, all selected, read and flagged, each frame SHALL be built in under 120 ms, in a build without optimization.

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Performance efficiency: capacity | With 100,000 messages in threads, all selected, read and flagged, each frame is built in under 120 ms, in a build without optimization | `MBX-080` |
| Performance efficiency: capacity | 40 messages, 80 recipients, 40 files and a draft with 40 recipients, all with hostile texts in every place at once, are drawn in under 15 seconds each, in a build without optimization | `MBX-075` |

## Security and data

- **MBX-090** The debug output of messages, drafts and events SHALL hold no text, no address of a link, no name and no address of a person.

**External surfaces and trust boundaries (*STRIDE*):** everything in a message is untrusted input of strangers.

| Threat | Control |
|---|---|
| *Spoofing*: a sender imitates another one | `MBX-034`, `MBX-071`. Whether the address itself is real is for the host to check |
| *Tampering*: markup or hidden signs deceive the user | The host turns HTML into Markdown; the rules of `document-viewer` hold for the rest. Names, subjects and labels show hidden signs by their code |
| *Repudiation* | The host logs what was sent if it needs to |
| *Information disclosure*: a picture or link tells the sender that the message was read | `MBX-072` to `MBX-074`, `MBX-108` |
| *Denial of service*: endless or hostile texts | `MBX-075`, `MBX-080`, `MBX-102` |
| *Elevation of privilege* | The host checks every event; an action that is hidden is no protection |

**Remaining risks:** letters that look alike are not marked. The host decides what it converts from HTML, and what it loads once the user
allowed it.

**Data and class:** messages, addresses and names of files, in memory only; class set by the host. **Retention and deletion:** `set` and `remove`
drop messages, `close` drops the open one. **Secrets, authentication, cryptography:** none; the host keeps the access to its server.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
