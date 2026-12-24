# property-inspector: requirements (feature, v1)

Normative, *EARS* style. IDs `PRP-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Model

- **PRP-001** If an identity occurs twice among groups and settings or among the objects, then creating or filling a
  sheet SHALL return `duplicate_id`. If a rule names an unknown setting, or a default does not fit its kind, it SHALL
  return `unknown_id`.
- **PRP-002** A setting SHALL have for each object the value that the object holds, else its default. If the
  selected objects differ, the setting SHALL read as mixed.
- **PRP-003** A setting SHALL count as changed if the value of at least one selected object differs from the
  default. A group SHALL report the number of changed settings below it.
- **PRP-004** A value that does not fit the kind of its setting, or fails one of its rules, SHALL be reported as
  invalid. Rules SHALL read the other settings of the same object. A rejection by the host SHALL be shown until the
  value of the setting changes for a selected object, by a change or by new values of the host, or the selection
  changes.
- **PRP-005** A proposed edit SHALL name, for each object whose value would differ, the old and the new value. If the
  value fails a rule for one selected object, then there SHALL be no proposal.
- **PRP-006** A reset of a setting or group SHALL propose the default for each changed, editable value below it, in
  one change. Read-only settings SHALL NOT be proposed.
- **PRP-007** Applying a change and then its inverse SHALL restore every value, also one that did not fit the kind of
  its setting. A change SHALL skip objects and settings that the sheet does not have.

## View

- **PRP-020** `PropertyInspector` SHALL draw the groups as headings that fold, each setting with its label and a
  control of its kind, indented by depth.
- **PRP-021** A changed setting SHALL carry a mark that does not rely on color, say so to assistive technology and
  offer a reset. A group with changed settings SHALL show their number and offer a reset.
- **PRP-022** A mixed setting SHALL show no value, say that values are mixed and, when edited, propose one value for
  all objects. A text field that is left empty as it was SHALL propose nothing.
  Once the user typed into a mixed text, an empty text is a value like any other and SHALL be proposed. The error of a
  refused choice SHALL end when the value of the sheet changes.
- **PRP-023** A read-only setting SHALL be marked by text and reachable by keyboard, and SHALL propose nothing.
- **PRP-024** Typed text SHALL be proposed when the user presses Enter or leaves the field, not while typing.
  Escape SHALL bring back the value. An invalid typed value SHALL stay in the field with its error.
- **PRP-025** Each completed change SHALL report one event, and the view SHALL NOT change the sheet. After a
  proposal the view SHALL draw the value of the host.
- **PRP-026** Text typed for one selection SHALL NOT be proposed for another.
- **PRP-027** A search SHALL show the settings whose label or help, or the label of a group above them, contains
  every word, without regard to case, with their groups unfolded. Folding SHALL return as before when the search
  is cleared.
- **PRP-028** Only the rows in view SHALL be built, and the work of a frame SHALL NOT grow with the number of
  settings beyond the list of their keys after folding or searching.
- **PRP-029** Every action SHALL be possible by keyboard: Tab to each control, Enter or Space on buttons, Left and
  Right on a group heading to fold and unfold, Escape to clear the search.
- **PRP-030** Every supplied text SHALL come from `Messages`. Without a handler every control SHALL be read-only.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the user types values; the host supplies values and labels.
*Tampering:* text typed for one selection is not written to another (`PRP-026`), and read-only settings are not
proposed (`PRP-006`, `PRP-023`). The rules and the read-only mark help the user; they do not protect the host, which
checks each proposed value again. *Information disclosure:* typed and held text stays out of debug output, as for the
forms (`FRM-040`); a secret setting is not drawn. That selected secrets differ is shown. *Denial of service:* the
sheet holds what the host gives it; its size is the host's limit. *Spoofing*, *repudiation* and *elevation of
privilege* do not apply: the inspector acts in the process of the host and grants nothing.

**Data and class:** setting values, in memory only; class set by the host. **Retention and deletion:** held until the
host replaces or drops the sheet and the state. **Secrets, authentication, cryptography:** a secret value is held as
ordinary memory and not encrypted.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
