# activity-history: requirements (feature, v1)

Normative, *EARS* style. IDs `ACH-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`. **Activity** means
something that a person, a team or a program did, as the host passes it. **History** means the element that
`ActivityHistory::build` gives.

## Activities

- **ACH-001** The host SHALL pass the activities in any order, each with an identity, who did it, the whole sentence that says what, and a
  time, and where it has them a detail and the name of what can be opened. The library SHALL store none of them and SHALL read no
  clock.
- **ACH-002** The history SHALL show the activities below the day on which they happened, the newest first. Days and times SHALL be written as
  in `NTF-006` of `notification-center`.
- **ACH-003** Each activity SHALL show the first letters of the first and the last name of who did it, the sentence, the detail and the time.

## What the user does

- **ACH-004** The user SHALL be able to choose one of those who did something, or everyone; then only their activities SHALL show. The
  choice SHALL be reported once. Somebody named like a word of the library SHALL be told apart from it.
- **ACH-005** The host SHALL be able to read and to set who is chosen; this SHALL be reported by no event. A chosen person SHALL stay in the
  choice even without an activity.
- **ACH-006** An activity whose target has a name SHALL have a button that says it, and pressing it SHALL be reported once.
- **ACH-007** Below the last activity the history SHALL offer earlier ones, say that they are loading, or say that loading failed and offer
  to try again, as the host sets `more`. Asking for them SHALL be reported once for each press.
- **ACH-008** Without any activity, and with none to load, the history SHALL say so.

## Access and appearance

- **ACH-009** Where the `Kit` has touch sizes, every control SHALL be at least 44 points high and wide. In a window of 360 points nothing
  SHALL stand outside it (`RKE-092`).
- **ACH-010** The activities of a day SHALL be a list with the name of the day, of named entries whose name says the sentence
  and the time. Texts SHALL come from `NoticeMessages`, distances and colors from the design layer.

## Quality

- **Interaction capability (accessibility):** every control works with the keyboard alone and with a finger alone (`ACH-009`).
- **Interaction capability (inclusivity):** the host gives whole sentences, so that no language is bent by a pattern (`ACH-001`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the texts may come from other users. *Tampering:* they are shown as text and never
read as markup. *Repudiation:* the history shows what the host passes and is no proof; a host that needs one keeps an audit log. *Elevation of
privilege:* a button only reports the identity of the activity; the host decides what opens. *Denial of service:* the host passes
activities bit by bit (`ACH-007`) and limits their number and length. *Information disclosure:* the host passes only what the user may see.
*Spoofing* does not apply.

**Data and class:** activities of named people, which are personal data; class set by the host. **Retention and deletion:** the library
stores nothing. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
