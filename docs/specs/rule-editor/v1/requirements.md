# rule-editor: requirements (feature, v1)

Normative, *EARS* style. IDs `RUL-NNN` are unique in this slug and never reused. Names, limits and keys are in
`interfaces.toml`, which prevails for them.

## Conditions

- **RUL-001** The host SHALL name the fields that conditions can test, with their kinds and options. No table is needed.
- **RUL-002** A group SHALL join its parts by and (`All`) or or (`Any`).
- **RUL-003** A group without a test SHALL have no say, neither yes nor no. Conditions without any test SHALL hold.
- **RUL-004** Where a test is in order for its field, `IsNot`, `ContainsNot` and `Present` SHALL be the exact opposites of `Is`, `Contains` and `Missing`,
  also for an empty field, which is `Missing` and passes `IsNot` and `ContainsNot`.
- **RUL-005** If the host does not know the field of a test, then the test SHALL not hold, whatever its comparison is.
- **RUL-006** If a test lacks a value that it needs, or has a comparison or a value that its field does not take, then it SHALL not hold.
- **RUL-007** If conditions exceed `tests`, `test_depth` or `text`, or a number occurs twice, then they SHALL be refused.
- **RUL-008** `problems` SHALL name each test that is not in order, with its number and the reason.
- **RUL-009** Stored conditions SHALL come back the same. If a stored part is not known to this release, then reading SHALL fail.

## Editor for conditions

- **RUL-010** `ConditionEditor` SHALL add, change and remove tests and groups, and SHALL report each change as all of the new conditions. It
  SHALL show what the host has.
- **RUL-011** Each step SHALL be possible by keyboard alone, and the focus SHALL stay in the editor.
- **RUL-012** When the user chooses another field, the comparison and the value SHALL stay where the field takes them. What was
  typed and is no value SHALL go.
- **RUL-013** `condition_words` SHALL give the conditions as a sentence, with brackets where and and or meet.
- **RUL-020** When the user types on in one field, the event SHALL have `joins`. If the host keeps another value, then the field SHALL show
  that one.
- **RUL-021** What is no value, such as a text for a number, SHALL stay in its field and say so, and the host SHALL get no value.
- **RUL-022** What the user is typing SHALL stand in the state of the editor and SHALL not be in its debug output.
- **RUL-023** At a width of 360 points no control SHALL be cut off, in English and in German.

## Rules

- **RUL-030** `Rule::new` SHALL refuse a rule over `steps`, `branch_depth`, `settings`, `text`, `rule` or the tests of a rule, and one in which
  the number of a step occurs twice or is 0.
- **RUL-031** `RuleCatalog` SHALL refuse an identity that occurs twice in a list, and more entries than `catalog`.
- **RUL-032** A step SHALL move to any place of the rule, but not into itself. It SHALL keep its number.
- **RUL-033** A copy of a step SHALL have numbers of its own, for the steps inside it too.
- **RUL-034** A text with values SHALL come back the same after it was shown for editing, also where its words look like a value.
- **RUL-035** `Rule::problems` SHALL name each place that is not in order for the catalog: trigger, field, test, step or branch.
- **RUL-036** A stored rule SHALL come back the same. If a stored part is not known to this release, then reading SHALL fail.

## Editor for rules

- **RUL-040** `RuleEditor` SHALL show when, if, then and otherwise below each other, and SHALL report each change as the whole new rule.
- **RUL-041** The user SHALL be able to put values of the trigger into a text at the cursor, and to type them. In a field of the
  trigger itself, braces SHALL be words.
- **RUL-042** In a field that takes no text, the user SHALL be able to use a value of the trigger of a fitting kind, and only those.
- **RUL-043** A menu SHALL move a step up and down through the whole rule, copy and remove it. It SHALL go past a
  branch in which the step would lie deeper than `branch_depth`. The focus SHALL follow.
- **RUL-044** The pointer SHALL carry a step to another place. While it does, the step SHALL float and the place SHALL be marked.
- **RUL-045** Each problem SHALL stand at its place, also those that the host adds. What is only not filled in yet SHALL not look like a mistake.
- **RUL-046** The event of a change SHALL have `joins` while the user types on in one field.
- **RUL-047** Without a handler every control SHALL be disabled.
- **RUL-050** When the user chooses an example or asks again, the editor SHALL report `TrialRequested`. It SHALL show at each test and step what the
  host computed, and a summary.
- **RUL-051** If the trial is one of another rule or example, then the editor SHALL show no result of it and SHALL say so.
- **RUL-052** The editor SHALL say that a trial run carries nothing out.
- **RUL-053** `RuleLine` SHALL show a rule on one line, only to read. The whole sentence SHALL be there for the pointer and for screen readers.
- **RUL-054** At a width of 360 points no control SHALL be cut off, in English and in German, light and dark, and
  each SHALL stay within its card, as deep as the limits allow.
- **RUL-055** Where the catalog has no trigger, the rule SHALL start with its conditions.

## Quality

- **Performance efficiency (time behaviour):** texts of others that are much work are shown in part; `tests/slow_names.rs` holds the bound.
- **Interaction capability (accessibility):** 0 steps need a pointer (`RUL-011`, `RUL-043`).

## Security and data

Rules, conditions and the names in a catalog may come from anyone. *Denial of service:* sizes and depths are limited before anything is
drawn or evaluated (`RUL-007`, `RUL-030`, `RUL-031`). *Tampering:* a stored rule with unknown parts is refused and never read in part (`RUL-009`,
`RUL-036`); a test of an unknown field never holds (`RUL-005`). *Elevation of privilege:* the library runs nothing; the host checks a rule with
`problems` and with its own rights before it runs it. *Information disclosure:* debug output of the state has no typed texts (`RUL-022`). *Spoofing*
and *repudiation* do not apply: the host acts on events in its own process. **Data and class:** rules of the host, in memory only; class set by the
host. **Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.
