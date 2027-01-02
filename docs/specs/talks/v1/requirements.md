# talks: requirements (feature, v1)

Words in capitals follow RFC 2119. Names of types and keys are in `interfaces.toml`.

## Messages

- **TLK-001** The host SHALL give the messages. A message whose identity is there already, and a page of older ones with such a message,
  SHALL be refused, and nothing SHALL change then.
- **TLK-002** The host SHALL be able to replace a message, also by one with another identity, and to remove it. A draft that answers or
  changes the message SHALL follow the new identity and SHALL end when the message is removed.
- **TLK-003** When there are more than `messages` messages, the oldest ones SHALL go, and the view SHALL offer to load them again. While
  the user reads above, as many again SHALL have room. Beyond that, the view SHALL offer no older ones and SHALL NOT wait for any.

- **TLK-010** Messages of one person within five minutes and one day SHALL be joined below one name. A message with a quote and a deleted
  one SHALL stand alone. A line with the day SHALL stand before the first message of each day, and a line before the first message that the
  host names as unread. Days follow the time zone of the state.
- **TLK-011** Each message SHALL be an article whose name for screen readers holds the author and the time, also when it is joined.
- **TLK-012** Addresses with `http` and `https` SHALL stand out in a message. A press on an address, a mention or a file SHALL only be
  reported.

## Reading

- **TLK-013** While the view is at its end, a new message SHALL come into view. While the user reads above, nothing that comes SHALL move
  what they read; a button SHALL say how many messages came and SHALL lead to them.
- **TLK-014** When the user reaches the oldest message and the host has more, the view SHALL report `Older` once until the host answers.
  What the user reads SHALL stay in its place when the page comes. After a failure the view SHALL show the reason and ask again only when the
  user presses the button.
- **TLK-015** When the end of a message that someone else wrote comes into view for the first time, the view SHALL report `Seen` once. Those
  before it count as read.
- **TLK-016** The messages SHALL scroll by the keys for lines, pages, start and end while they have the focus.
- **TLK-017** Messages that the host gives in the place of all others SHALL begin at their end. Where the host shows one of them at once, they
  SHALL begin there, and the view SHALL NOT report those below as seen.

## Answers and reactions

- **TLK-020** The user SHALL be able to answer a message. The field SHALL name whom they answer, and the answer SHALL carry the identity. A
  press on a quote SHALL bring its message into view, however far away it is, or SHALL report `Show` where it is not loaded.
- **TLK-021** A message with answers SHALL show their number, how many are unread, and the time of the last one, and SHALL report `Thread`
  when that is pressed. Where the host offers threads, each message SHALL offer one. A thread SHALL be shown by the same view.
- **TLK-022** Each reaction SHALL show its sign and how many gave it, and SHALL say who, as far as the host knows. One of the user SHALL
  stand out by more than its color. A press SHALL report `React`, to give it or to take it back.
- **TLK-023** The user SHALL be able to choose a sign for a message from those of the host, or from six of the library.

## Mentions

- **TLK-030** A mention SHALL stand out, and one of the user SHALL stand out more. One that lies outside the text, overlaps another one or
  cuts a letter SHALL be plain text. Of one text, the first 200 mentions count.
- **TLK-031** When the user types a sign of `suggests` at the start of a word, the view SHALL report `Suggest` with what follows, and SHALL
  offer what the host answers, to choose by pointer or keys. An answer to older letters SHALL be passed over.
- **TLK-032** A mention in the draft SHALL hold only as long as its label stands unchanged.

## States

- **TLK-040** The view SHALL show for the last message of the user whether it is being sent, sent or read. One that failed SHALL show the
  reason with a button to send it again and one to discard it, wherever it stands.
- **TLK-041** A changed message SHALL say so. A deleted one SHALL show a line in place of its words, files and reactions.
- **TLK-042** Where the host allows it, the user SHALL be able to change a message in the field, also by the up arrow in the empty field for
  their last one. Escape SHALL end that, and the draft from before SHALL come back with its files and what it answered. A
  message of which the view shows only the beginning SHALL NOT be changed in the field.
- **TLK-043** The view SHALL ask before it reports `Delete`, with the focus on the answer that keeps the message.
- **TLK-044** The view SHALL name up to three people who are typing, and SHALL show at a message who has read up to there.

## The field

- **TLK-050** Enter SHALL send, and Shift with Enter SHALL begin a new line. The field SHALL be empty after that and keep the focus.
- **TLK-051** The user SHALL attach files only if the host says so; the library SHALL open no file. While a file is not ready, the message
  SHALL wait, and the view SHALL say so.
- **TLK-052** An empty message and one above `letters` SHALL NOT be sent. The second SHALL stay in the field, and the view SHALL say by how
  many characters it is too long.
- **TLK-053** A text that is pasted, dropped, typed or chosen from the suggestions and would hold the window for longer than the measure under "Quality" SHALL be taken
  back, and the view SHALL say so.

## Texts of strangers

- **TLK-060** What is above `text_bytes` in a message SHALL NOT be shown, and the view SHALL say so.
- **TLK-061** Names, quotes, reasons, files and words SHALL show the characters of `unseen` in `action-approval@v2` by their code.
- **TLK-062** Dense marks SHALL count over the whole conversation. Above the limit the view SHALL show fewer of them.
- **TLK-063** The name of a file SHALL be shortened before its ending, never in it.

## The list

- **TLK-070** The list SHALL show sections of talks with their kind, last words, time and unread messages. Messages for the user and muted
  talks SHALL differ by more than color. A folded section SHALL show the sum of what is unread in it. Identities SHALL be unique in the list;
  otherwise it SHALL be refused. For screen readers the list SHALL be a tree of sections and talks.
- **TLK-071** The user SHALL be able to move through the list by the arrow keys, to fold sections, and to filter by name. The filter SHALL
  also find what is folded.

## Questions

- **TLK-072** Answers SHALL stand by votes, newest first or oldest first, as the user chooses. The best one SHALL stand first in each order.
- **TLK-073** The user SHALL be able to vote for and against a question and an answer, and to take the vote back. The number SHALL change
  only when the host changes it.
- **TLK-074** Where the host allows it, the user SHALL be able to mark the best answer and to take the mark away.
- **TLK-075** The user SHALL be able to answer below with the field of a talk.

## Access and texts

- **TLK-080** Every text SHALL come from `TalkMessages`, from the host or from the people, in English and German.
- **TLK-081** Everything SHALL fit into 360 points, in light and dark colors, and each control SHALL be at least as high as the target size
  of the design layer.
- **TLK-082** Every action SHALL work by pointer and by keys.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Performance efficiency: capacity | 40 messages with two files and eight reactions each, a list of 40 talks and a question with 40 answers, all with hostile texts of up to 20,000 characters in every place at once, are drawn in under 15 seconds each, in a build without optimization | `TLK-062` |
| Performance efficiency: time behaviour | a hostile text of more than 262,144 bytes is taken back before it is drawn | `TLK-053` |
| Interaction capability: operability | what the user reads moves by less than 2 points when 50 older messages come | `TLK-014` |

## Security and data

- **TLK-083** The debug output of an event SHALL hold no words, no address and no name of a file.

**External surfaces and trust boundaries (*STRIDE*):** everything in a message, a name, a talk and a question is untrusted input of other
people.

| Threat | Control |
|---|---|
| *Spoofing*: a name or a file imitates another | `TLK-061`; the picture and the identity come from the host |
| *Tampering*: a mention names someone whom the letters do not name | The host checks the mentions that its service delivers; the view keeps label and identity together in the draft (`TLK-032`) |
| *Repudiation* | The host logs what was sent if it needs to |
| *Information disclosure*: an address or picture tells a stranger that it was seen | Nothing loads or opens by itself (`TLK-012`) |
| *Denial of service*: endless or hostile texts | `TLK-003`, `TLK-053`, `TLK-060`, `TLK-062` |
| *Elevation of privilege* | The host checks every event; buttons that are hidden are no protection |

**Remaining risks:** letters that look alike are not marked. A flood of messages is not slowed; the host limits it.

**Data and class:** messages, names and names of files, in memory only; class set by the host. **Retention and deletion:** `remove` and
`set_messages` drop messages. **Secrets, authentication, cryptography:** none; the host keeps the access to its service.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
