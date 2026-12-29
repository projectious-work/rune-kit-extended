# access-overview: overview (feature, v1)

Non-normative. Requirements (`ACC-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users see what the application can reach right now, such as folders, services and agents, and end each access
(roadmap F-63).

## Scope and non-goals

Two controlled components in `view.patterns` (feature `patterns`): a list of accesses and a one-line summary for a status
bar.

**Non-goals:** granting an access, asking for a missing one, forgetting a remembered one, a history of accesses, grouping,
sorting or searching the list, and asking for confirmation before an access ends.

## Success criteria

- A host shows its accesses and answers the wish to end one with fewer than 100 lines of its own code; the example
  `access` of the gallery is the measure.
- The owner says for each entry of that example, without help, whether the application can use it now.

## Assumptions and dependencies

- The host knows its accesses and can end them. It names at most some dozens.
- `connection-states` (F-56) says whether the connection works; this feature does not repeat it.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| A specification of its own | a new version of `connection-states` | nothing there changes, and an access is something else than a connection |
| A state `Ending` beside the three of the idea | an entry that stays `Active` until it is gone | without it the user sees no reaction to the press, and presses again |
| `Ending` counts as active | it counts as ended | the application can still use the access, and the overview must not claim otherwise |
| The kind is a text of the host | a fixed list of kinds | hosts have kinds that the library cannot know |
| The sign shows the state | the sign shows the kind | the state has to be told without color |

## Risks

| Risk | Level | Response |
|---|---|---|
| The host forgets an access, and users trust an incomplete list | medium | The security section asks the host to derive the list from the accesses it holds |
| A user ends an access by mistake | low | The host can ask first, or grant it again |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Whether a later version lets users forget a remembered access | Owner | After the first release with this feature |

## Release and rollback

`Messages` gets more fields. A host that writes out all of them ends the list with `..Messages::default()`; other hosts
have to do nothing. The feature is taken back by a release without it; no stored data depend on it.
