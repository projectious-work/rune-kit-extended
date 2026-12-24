# forms-and-validation: requirements (feature, v1)

Normative, *EARS* style. IDs `FRM-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Model

- **FRM-001** If a field identity occurs twice, then creating a form SHALL return `duplicate_id`; if a condition or
  rule names an unknown field, `unknown_id`; if a condition names its own or a later field, `out_of_order`.
- **FRM-002** The form SHALL report for each field whether it is touched (the user left it or made a choice) and
  changed (its value differs from the initial one).
- **FRM-003** The error of a field SHALL be that of the first of its rules that fails, computed from the current
  values. An empty text or choice SHALL fail only `required`.
- **FRM-004** While a field is not visible, it SHALL have no error, SHALL NOT be checked and SHALL NOT be submitted;
  its value SHALL be kept. A condition on a field that is not visible SHALL NOT hold.
- **FRM-005** A cross-field rule whose other field is not visible SHALL pass.
- **FRM-006** An error of a rule SHALL be shown once the field is touched or a submit was tried. An answer of a check
  and a rejection by the host SHALL be shown at once.
- **FRM-007** A change of kind or identity that does not fit the form SHALL change nothing.

## Asynchronous checks

- **FRM-010** A visible field with a check SHALL request it when the user leaves it, chooses or submits, if its value
  is not empty, its rules pass, no rejection by the host stands, and the value has no open request and no answer
  other than `Failed`. Request identities SHALL increase.
- **FRM-011** When the value of a field with an open request changes, or the field stops being visible, the form
  SHALL report the request as cancelled.
- **FRM-012** An answer whose request identity is not open SHALL return `Stale` and change nothing.
- **FRM-013** After an answer `Failed`, the next leave or submit SHALL request the check again.

## Submit

- **FRM-020** A submit with an invalid visible field SHALL report the first one in order and submit nothing.
- **FRM-021** A submit that needs a check or has one open SHALL report `Waiting` and submit nothing.
- **FRM-022** Otherwise a submit SHALL report the values of the visible fields in order.
- **FRM-023** A submit, accepted or not, and a rejection by the host SHALL keep every value. A rejection SHALL be
  shown until the value changes.

## View

- **FRM-030** `Form` SHALL draw the visible fields in order with their labels, and mark required ones by text.
- **FRM-031** The shown error of a field SHALL be part of the accessible description of its control, and a text
  field SHALL carry the invalid state.
- **FRM-032** On submit, the focus SHALL move to the first invalid field, and the field SHALL be scrolled
  into view.
- **FRM-033** Each completed user action SHALL report one `FormEvent`, and the view SHALL NOT change the `FormState`.
- **FRM-034** Every action SHALL be possible by keyboard; Enter in a text field submits.
- **FRM-035** Every supplied text SHALL come from `Messages`.

## Security

- **FRM-040** The debug output of the form's types SHALL NOT contain typed text, because it may be a secret that a
  host would write to its log.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the user types the values; the host answers checks.
*Tampering:* an answer to an old request changes nothing (`FRM-012`), and hidden fields are not submitted (`FRM-004`).
The rules help the user; they do not protect the host, which checks the submitted values again. *Information
disclosure:* typed text stays out of debug output (`FRM-040`). *Spoofing*, *repudiation*, *denial of service* and
*elevation of privilege* do not apply: the form acts in the process of the host and grants nothing.

**Data and class:** typed values, in memory only; they may be personal data or secrets, class set by the host.
**Retention and deletion:** a submit keeps the values in the form until the host resets or drops it (`FRM-023`).
**Secrets, authentication, cryptography:** a typed password is held as ordinary memory and not encrypted.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
