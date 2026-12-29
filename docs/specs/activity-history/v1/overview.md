# activity-history: overview (feature, v1)

Non-normative. Requirements (`ACH-NNN`) are in `requirements.md`; names and formats in `interfaces.toml`.

## Goal

Users who work on the same thing see who did what and when, and get from there to the thing itself (`RKE-096`, roadmap F-107).

## Scope and non-goals

One component in `view.notices` (feature `notices`) that shows activities by day, for everyone or for one of them.

**Non-goals:** recording activities, an audit log that proves something, undoing an activity (see `version-history`), and pictures of people.

## Design notes

- **The host writes whole sentences.** Order and endings of words differ between languages; a pattern such as "{person} changed {thing}" is
  wrong in many of them.
- **It is loaded bit by bit.** The host says whether there is more. The library asks for it with one event and shows how that goes.
- **Who is chosen is state of the component.** The host stores it and can set it, for example from the page of a person.

## Success criteria

- A user sees the last ten things that one person did with two actions.

## Assumptions and dependencies

- The name tells people apart. A host with two people of the same name adds something to it.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| The choice lists who is in the passed activities | a list of all people from the host | it needs no second list; a host can still choose anybody by `set_actor` |
| First letters | pictures | pictures need a source and its rights; they can be added later |

## Risks

| Risk | Level | Response |
|---|---|---|
| Users take the history for a proof | low | the requirements name the audit log as something else |

## Open points

None.

## Release and rollback

The feature only adds. It is taken back by a release without it.
