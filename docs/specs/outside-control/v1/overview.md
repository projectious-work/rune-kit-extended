# outside-control: overview (feature, v1)

Non-normative. Requirements (`OUC-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Scripts, tests and agents can open every page of the gallery and use its controls by command (F-163). Rune already brings the access: a
local socket with a command line tool and an MCP adapter for a program, and a mirror of all controls for Playwright in a browser. What was
missing are names that say which control is meant, a way to start the gallery with that access, and a guide.

## Scope and non-goals

1. **Names:** every control of the library can be told apart from all others by its key and the keys around it.
2. **Gallery:** the option `--control` opens Rune's access.
3. **Guide:** how to use it with an application, in a browser, with an agent, and what not to do with it.

**Non-goals:** an access for users of a finished application, which is `host-commands`; the examples of Rune itself in the gallery, which
stay as Rune shows them; names that stay the same over all later versions.

## Success criteria

- A script fills a field and presses a button of the gallery without knowing where they stand.
- A new page with a control that nobody can name fails a test.

## Assumptions and dependencies

- The access, its protocol and its protection come from the pinned Rune revision. Rune refuses it in a release build.

## Decisions and alternatives

- **The name of a control is the path of its keys.** Every text field of Rune Kit has the key `input`, and the key alone finds the first one
  on the page. With the keys around it, such as `order/field/name/input/value/input`, it is one of its own. A key for each inner field would
  need a change in Rune and would tell the same.
- **The gallery opens the access only for a start with the option**, not by a setting or a variable of the system, which would work
  unseen.
- **A release build stays closed.** Who has this access can do everything that a person at the screen can do, approvals included.

## Risks

| Risk | Level | Response |
|---|---|---|
| A developer ships an application with this access | medium | The guide says why not and names `host-commands`; Rune refuses it in a release build |
| A key changes and a script no longer finds its control | low | The guide advises to look it up by role and label |

## Open points

None.

## Release and rollback

Additive. It is taken back by a release without it.
