# notification-center: requirements (feature, v1)

Normative, *EARS* style. IDs `NTF-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`. **Message** means a
`Notice` of the host. **Center** means the element that `NoticeCenter::build` gives.

## Messages

- **NTF-001** The host SHALL pass the messages in any order, each with an identity, a level, a title and a time, and where it has them
  a detail, a source and the label of one action. The library SHALL store none of them and SHALL read no clock.
- **NTF-002** The center SHALL show the messages below the day on which they happened, the newest first.
- **NTF-003** Each message SHALL show a sign for its level, its title, detail, source, time and action. Whether it is read SHALL show by
  more than a color.
- **NTF-004** With the filter `Unread` only unread messages SHALL show. Its label SHALL say how many there are.
- **NTF-005** The center SHALL show at most `limit` messages, the newest of the filter. If there are more, then it SHALL say how many.
- **NTF-006** Days and times SHALL be those of the time zone that the host passes. The day of the clock and the one before SHALL be called
  so; every other day SHALL show its date. The host SHALL be able to change words and order of dates and times.

## What the user does

- **NTF-007** Every action, every change of read and unread, every removal and every choice of the filter SHALL be reported once, as
  `events` says. The center SHALL change nothing itself. It SHALL NOT ask before a removal; the host SHOULD offer to undo it, since only the
  host still has the message.
- **NTF-008** After a message was removed by keyboard, or read while only unread ones show, the focus SHALL be on the same button of the next
  message, else of the one before, else on the center.
- **NTF-009** Without messages, and where all are read under the filter `Unread`, the center SHALL say so.

## Bell and popover

- **NTF-010** The bell SHALL say in its name how many messages are unread, and show the number beside it, above 99 as `99+`, with a contrast of
  at least 4.5 to 1.
- **NTF-011** The popover SHALL show a center below the bell and stay inside the window. *Escape*, its close button and a press outside
  SHALL ask the host to close it, and the focus SHALL then be on the bell.
- **NTF-012** Where the host announces a new message, assistive technology SHALL read its title and detail: an error at once,
  everything else when it is done with what it reads.

## Access and appearance

- **NTF-013** Where the `Kit` has touch sizes, every control SHALL be at least 44 points high and wide. In a window of 360 points nothing
  SHALL stand outside it (`RKE-092`).
- **NTF-014** The messages of a day SHALL be a list with the name of the day, of named entries whose name says
  title, level and time, and whether they are unread. Texts SHALL come from `NoticeMessages`, distances and colors from the design layer.

## Quality

- **Interaction capability (accessibility):** every control works with the keyboard alone and with a finger alone (`NTF-008`, `NTF-013`).
- **Performance efficiency (capacity):** a center for 10,000 messages draws no more than 200 of them (`NTF-005`).
- **Reliability (faultlessness):** the center shows what the host holds; an ignored event leaves it as it is (`NTF-007`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the texts of messages may come from other users or systems. *Tampering:* they are shown
as text and never read as markup. *Denial of service:* the number of drawn messages is limited (`NTF-005`); the host limits the length of a
text. *Elevation of privilege:* an action only reports the identity of its message; the host decides what it does. *Spoofing:* the
source is a text of the host, which has to check it. *Repudiation* and *information disclosure* do not apply.

**Data and class:** messages; class set by the host. **Retention and deletion:** the library stores nothing; the host removes messages.
**Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
