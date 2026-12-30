# ai-conversation: requirements (feature, v1)

Normative, *EARS* style. IDs `AIC-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them. **The running answer** is the newest one without an end. **The end** is the lower edge of the newest message.

## Conversation

- **AIC-001** The host SHALL add questions, answers and their parts. The library SHALL talk to no service. An identity that is already
  in the conversation SHALL give `duplicate_id` and change nothing.
- **AIC-002** Parts SHALL be added to the running answer in the order in which they come. Beginning another answer SHALL stop the running
  one. Without a running answer, a part, a step and a source SHALL change nothing.
- **AIC-003** A part that takes an answer above `answer_bytes` or a limit of the document SHALL be refused with `limit_exceeded`, and so
  SHALL every later part of that answer. The answer SHALL keep its text, and the view SHALL say that the rest is not shown.
- **AIC-004** A step or a source with a known identity SHALL replace the one before; a new one above `parts` SHALL be refused. When an
  answer ends, steps that still run SHALL become skipped, or failed if the answer broke off.

## Reading

- **AIC-010** Each message SHALL be an article with the name of its author. The state of the newest answer SHALL be a `status`; while an older one is written again, it SHALL be the state of that one. The words
  of an answer SHALL NOT be announced as they arrive.
- **AIC-011** While the end is in view, the view SHALL stay at the end when an answer grows. When the user scrolls back, it SHALL stay
  there and offer a button that leads to the end. Sending a question SHALL lead to the end.
- **AIC-012** The messages SHALL scroll by keys when they have the focus.
- **AIC-013** No text within the limits SHALL hold the window for longer than the measure under "Quality".
- **AIC-014** An answer that arrives in small parts SHALL be shown without a wait that the measure under "Quality" excludes.

## Parts of an answer

- **AIC-020** The steps of an answer SHALL be closed at first and say how many they are and how many of them failed. Opened, each SHALL show
  its title, its detail and its state by sign and word.
- **AIC-021** The sources SHALL be numbered from 1 in the order in which they came. A link of the answer to `citation` or a press on a
  source SHALL show its place and passage below the answer. From there, `Source` SHALL be reported on request.
- **AIC-022** An answer that was stopped or broke off SHALL keep its text, say so, with the reason of the host, and offer to ask again,
  which SHALL report `Retry`. Every ended answer with a text SHALL offer to copy it.

## Formulas

- **AIC-080** Where the feature `math` is on, formulas of an answer SHALL be set as `document-viewer` says, each as soon as it has arrived
  whole; until then its source SHALL show. Questions SHALL stay as they are written.

## Asking

- **AIC-030** `Enter` or the button SHALL report `Send` once, with the text without white space around it and the attached files, and
  empty the field. `Shift+Enter` SHALL make a new line. The focus SHALL be in the field afterwards. Without a handler of the host nothing
  SHALL be sent, and the text SHALL stay.
- **AIC-031** Attached files SHALL be listed with name and detail, and each SHALL have a button that takes it away. The view SHALL offer to
  attach files only if the host says so, and SHALL report `Attach`; the library SHALL open no file.
- **AIC-032** An empty question and one above `question_letters` SHALL NOT be sent. The second SHALL stay in the field, and the view SHALL
  say by how many characters it is too long.
- **AIC-033** While an answer runs, the view SHALL offer `Stop` instead of `Send`, and the user SHALL be able to write the next question.

- **AIC-034** A text that is pasted, dropped or typed and would hold the window for longer than the measure under "Quality", or that has more
  than `answer_bytes`, SHALL be taken back; the field SHALL keep its text from before, and the view SHALL say so. The same SHALL hold for
  a draft of the host.

## Foreign text

- **AIC-040** An activated link of an answer SHALL be reported with the answer and its target, and nothing SHALL open. Links with other
  schemes than those of the document viewer SHALL be plain text.
- **AIC-041** HTML in an answer SHALL be shown as text. A picture SHALL be shown by its description and SHALL NOT be loaded.
- **AIC-042** Names, titles, places, reasons and passages SHALL show the characters of `unseen` in `action-approval@v2` by their code, as
  `ACA-022` says, and SHALL be plain text.

## Actions

- **AIC-050** The approval of actions SHALL stand below the newest message, outside every message, under no author. While the view is
  at the end, it SHALL come into view when it appears.

## Access and texts

- **AIC-060** Every text SHALL come from `AssistantMessages`, from the host or from the conversation.
- **AIC-061** Everything SHALL fit into 390 points, and each control SHALL be at least as high as the target size of the design layer.
- **AIC-062** Every action SHALL work by pointer and by keys.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Performance efficiency: time behaviour | each of 2,000 parts of an answer of up to 58,000 bytes is taken in under 150 ms, in a build without optimization | `AIC-014` |
| Performance efficiency: capacity | seven kinds of hostile text of up to 180,000 characters, in every place at once, are drawn, and each part is opened, in under 10 seconds, in a build without optimization | `AIC-013` |
| Performance efficiency: time behaviour | five hostile texts of up to 420,000 characters, pasted into the field, are taken back in under 3 seconds each, in a build without optimization | `AIC-034` |
| Security: integrity | no link of an answer opens and no picture loads | `AIC-040`, `AIC-041` |

## Security and data

- **AIC-070** The debug output of an event SHALL hold no text of the user and no address.

**External surfaces and trust boundaries (*STRIDE*):** answers, steps, sources and reasons are untrusted input. An agent may repeat
what others wrote to it (prompt injection).

| Threat | Control |
|---|---|
| *Spoofing*: an answer pretends to be the application or an approval | Every answer stands under its author; approvals stand outside (`AIC-050`) and take their words from the host |
| *Tampering*: markup or hidden signs deceive the user | `AIC-040` to `AIC-042` |
| *Repudiation* | The host logs what was asked and answered if it needs to |
| *Information disclosure*: a picture or link sends data to a stranger | Nothing loads or opens by itself (`AIC-040`, `AIC-041`). The host SHALL show the whole address before it opens a link of an answer |
| *Denial of service*: endless or hostile answers | `AIC-003`, `AIC-004`, `AIC-013`, `AIC-014` |
| *Elevation of privilege* | A step only reports what was done. What still has to be allowed goes through `action-approval@v2` |

**Remaining risks:** hidden signs in the Markdown text of an answer are drawn as the document viewer draws them, without their code.
Letters that look alike are not marked. An answer can be wrong; the host SHALL say near the view that an AI answers.

**Data and class:** questions, answers and names of files, in memory only; class set by the host. **Retention and deletion:** `remove`
and `clear` drop messages. **Secrets, authentication, cryptography:** none; the host keeps the access to its service.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
