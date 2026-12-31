# project-exchange: requirements (feature, v1)

Normative, *EARS* style. IDs `MPX-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Both ways

- **MPX-001** A plan that is written and read again SHALL have the same tasks in the same order and groups, the same dates,
  progress, milestones, deadlines, constraints, pauses, links with their kinds and delays, resources, shares, baseline and
  working days, as far as no loss is named.
- **MPX-006** The host SHALL read and write the file. The library SHALL take and give text.
- **MPX-007** The file SHALL tell every date and time without a zone, as `CHE-002` of `chart-export` does; reading SHALL
  take them back in the same zone.

## Reading

- **MPX-002** A task from the first working minute of a day to the last one of the same or another day SHALL be read as one
  of whole days, any other as one with times.
- **MPX-003** Whatever `LossKind` names for reading SHALL be reported with its kind, its number and the first 20 items it
  concerns.
- **MPX-004** The calendar of the project SHALL be read with its working days, hours and exceptions; calendars of resources
  SHALL be read with the calendar that they build on.
- **MPX-009** The deadline and the constraint of a task SHALL be read as the day that the file names. What a plan does not
  hold of them, such as another time than the start or the end of the work of that day or "as late as possible", SHALL be
  named as a loss.
- **MPX-010** A time in which no assignment of a task has work, although the project and each of its resources work,
  SHALL be read as a pause. If a pause of a task of days is none of whole days, then the task SHALL become one with times.

## Writing

- **MPX-005** Whatever `LossKind` names for writing SHALL be reported in the same way. Writing SHALL always give a file.
- **MPX-008** Tasks SHALL be written as manually scheduled. Identities that are numbers from 1 to 2,147,483,647 SHALL be
  kept, otherwise all SHALL be numbered from 1.
- **MPX-011** Pauses SHALL be written as the work of the assignments over time. A task with pauses that no resource has SHALL
  get an assignment without a resource. The duration SHALL not count pauses. Pauses of a
  summary task, which plans ignore (`GNT-074`), SHALL be left out.

## Refusing

- **MPX-020** If the text is no XML, has a document type, or is no project, then reading SHALL give the error for it. If it
  exceeds a limit, reading SHALL give `limit_exceeded`. No error SHALL hold text of the file.
- **MPX-021** The time for reading SHALL grow no faster than the text and its limits allow: nesting, attributes and
  namespaces SHALL be bounded before the XML is read, and while it is read the exceptions of calendars, with those that
  other calendars and resources take over, and the days that are looked at for pauses.
- **MPX-022** A task deeper than `limits.task_levels` SHALL stand on the deepest level, read and written, and be named as a
  loss.

## Quality

- **Compatibility (interoperability):** 0 values of the test plan differ after a way through another program, but for the
  rounding of milestones to the next working day (`MPX-001`).
- **Reliability (fault tolerance):** 0 hostile texts of the test take more than a second in a release build (`MPX-021`).

## Security and data

Files come from outside and are untrusted. *Denial of service:* limits of bytes, items, depth, attributes and namespaces
(`MPX-020`, `MPX-021`). *Information disclosure:* no external parts are loaded, because document types are refused; errors
and debug texts of errors hold no content. *Injection:* texts are escaped when written. Names of people are personal data of
the host; they stay in memory and go into the text for the host only. No secrets, authentication or cryptography.
