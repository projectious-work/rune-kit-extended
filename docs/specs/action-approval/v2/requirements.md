# action-approval: requirements (feature, v2)

Normative, *EARS* style. IDs `ACA-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them. **The agent** is any program whose proposals the host passes on. **The list** is the checked list that
waits in an `ApprovalState`.

## Declaration

- **ACA-001** The host SHALL declare each kind of action with an identity, a title and its fields, and MAY add a warning, a
  largest number in one proposal and a rule of its own over the checked action.
- **ACA-002** A field SHALL have an identity, a label and one of the kinds in `field_kind`, and SHALL be required unless the
  host declares it optional. There SHALL be no kind for secrets, and no text kind without a limit.
- **ACA-003** Two kinds, two fields of a kind or two options of a field with the same identity, or with the same title or label,
  SHALL give `duplicate_id` with the identity of the second. A number range whose smallest value is above its largest SHALL give
  `invalid_interval` with the place of the field in its kind, from 0.

## Check

- **ACA-010** The check SHALL turn a proposal into a list of checked actions in the order of the proposal, or refuse the whole
  proposal with the first fault, the place of its action from 0 and, where the fault is in a declared field, that field. The faults SHALL be looked for in the
  order of `check_order`.
- **ACA-011** A proposal without actions, an unknown kind, a repeated identity of an action, an unknown field, a field given
  twice, a missing required field, a value of another kind, a number out of range, an unknown option and a text that is too
  long SHALL be refused, each with its fault of `fault`. No value SHALL be converted, shortened or completed.
- **ACA-012** The number of actions and the size of all names and texts together SHALL be checked against `limits` before
  anything else is read. A kind of action that occurs more often than the host allows SHALL be refused.
- **ACA-013** The rule of the host SHALL run after all other checks of its action. Its text SHALL be the reason of the refusal.
- **ACA-014** A refusal SHALL hold no text of the agent; the reason of the host's rule is passed on as the host wrote it. The
  debug output of proposals, checked actions and decisions SHALL leave out values, identities of actions, kinds and argument
  names as the agent wrote them.
- **ACA-015** Only the check SHALL be able to make a checked action, and a checked action SHALL offer no way to change it. Its
  title, labels, option labels and warning SHALL come from the declaration.

## Display

- **ACA-020** The view SHALL show, while a list waits, the number of actions and for each action its title, its warning and
  every declared field in the declared order with label and value. While none waits, it SHALL show nothing.
- **ACA-021** Values SHALL be shown whole and wrapped, never cut off. A field without a value and an empty text SHALL each say
  so in words, with a sign and a name (`action_no_value`) that no value can have.
- **ACA-022** Each character of `unseen` in a text value SHALL be shown as `‹U+` with its code in at least four hexadecimal
  digits in capitals and `›`, so that no value can pretend such a sign or hide its start or end. The checked value itself SHALL stay unchanged.
- **ACA-026** If the values of a list hold more marks on letters than `marks` of `document-viewer@v3` allows, then the view
  SHALL show each further one as the code of `ACA-022`, so that the values stay whole and quick to draw.
  A value that costs far more to lay out than its length SHALL be laid out in pieces of at most 1,000 characters, which together show all of it.
- **ACA-023** The view SHALL show no text that the agent wrote other than the values of declared fields.

## Selection and decision

- **ACA-024** Each action SHALL have a check box. An action with a warning SHALL start not selected, every other one selected.
  An action that is not selected SHALL say in words that it will not run.
- **ACA-025** The approving button SHALL name the number of selected actions and of all actions. While none is selected, it
  SHALL be disabled. The other button SHALL reject all.
- **ACA-030** A decision SHALL be reported once for each list, with the number of the list, the approved checked actions with
  the values that were shown, and the identities of all others. The list SHALL then be gone. The check marks are transient state in the sense of `RKA-065`: selecting SHALL report nothing.
- **ACA-031** The view SHALL set the focus on no control by itself, and no key SHALL decide unless a button has the focus. The
  keys of the elements SHALL hold the number of the list, so that neither the focus nor a press that began on one list passes to
  the next, also when the host opens it while it handles the decision.
- **ACA-032** While a list waits, `open` SHALL refuse another list and change nothing. `withdraw` SHALL remove the list without
  a decision.
- **ACA-033** A press on a control that was drawn for another list than the waiting one SHALL do nothing.
- **ACA-034** Without a handler of the host, every control SHALL be disabled.

## Access

- **ACA-040** The number of actions SHALL be a `status`, each action a group whose name holds its place, the number of actions
  and its title, and its check box SHALL have the same name. Each field SHALL be read as label and value, with a line break said as `action_line_break`. A decision SHALL be
  announced with the number of approved and rejected actions.
- **ACA-041** Every control SHALL work by pointer, `Space` and, for buttons, `Enter`.
- **ACA-042** Every text SHALL come from `Messages`, from the declaration of the host or from a checked value.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Security: integrity | in 20,000 made-up proposals, 0 pass with an undeclared field, a value outside its declaration or a missing required value | `ACA-011` |
| Security: integrity | 100 % of the approved values are equal to those of the list that was shown | `ACA-030` |
| Interaction capability: operability | 100 % of the actions work without a pointer | `ACA-041` |
| Performance efficiency: capacity | with the supplied limits, at most 20 actions with 65,536 bytes are drawn; the signs of `ACA-022` and `ACA-026` make them at most 12 times as long | `ACA-012` |

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** a proposal is untrusted input, also because the agent may repeat text
that others wrote to it (prompt injection).

| Threat | Control |
|---|---|
| *Spoofing*: an action presents itself as a harmless one | Titles, labels and warnings are the host's (`ACA-015`, `ACA-023`); identities of the agent cannot form keys of other elements |
| *Tampering*: what runs differs from what was read | Values cannot change after the check (`ACA-015`), the list cannot be exchanged (`ACA-032`, `ACA-033`), hidden signs are shown (`ACA-022`), nothing is cut off (`ACA-021`) |
| *Repudiation* | The host logs decisions if it needs to; the view keeps no history |
| *Information disclosure* | Refusals and debug output hold no values (`ACA-014`, `RKA-060`). There is no secret field (`ACA-002`): the host adds secrets itself when it runs an action |
| *Denial of service*: a huge proposal | Limits before all else (`ACA-012`) |
| *Elevation of privilege* | A decision is the answer of the user and no authorization. The host SHALL check the rights of the user again before it runs an action, and SHALL run the values of the decision, not those of the proposal |

**Remaining risks:** letters of different alphabets that look alike, and text that is written from right to left by its
letters alone, are shown as they are. The host narrows such values by its own rule (`ACA-013`). A second full click at the same
place can meet the next list if the host opens it at once; actions with a warning are still not selected then. A waiting list
does not expire; the host withdraws what is out of date.

**Data and class:** the values of proposals, in memory only; class set by the host. **Retention and deletion:** nothing is
stored; a decided or withdrawn list is dropped or handed to the host. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
