# outside-control: requirements (feature, v1)

Normative, *EARS* style. IDs `OUC-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which prevails for
them.

## Names

- **OUC-001** Every control that can have the focus on a page of the gallery, except in the examples of Rune itself, SHALL have a key, and
  this key together with the keys around it SHALL name no other element of the page.
- **OUC-002** Every such control SHALL have a label for a screen reader.

## The gallery

- **OUC-010** WHEN the native gallery is started with `--control <socket>`, it SHALL hand the socket to Rune's access for tools. Without
  the option there SHALL be no such access.
- **OUC-011** IF the option has no value or stands twice, THEN the gallery SHALL end as with any wrong option. IF the gallery is a release
  build, THEN it SHALL end and say why, without opening a window.

## The guide

- **OUC-020** The documentation SHALL show how to start the gallery and an own application with the access, how to find a control, press
  it, write into a field and read the state, how an agent uses it through MCP, and how Playwright does it in a browser.
- **OUC-021** The guide SHALL say that whoever has this access can do everything that a person can, approvals included, and that an
  application for users must not offer it.

## Quality

- **Maintainability (testability):** 0 controls without a name on 100 % of the pages of `OUC-001`.
- **Performance efficiency (time behaviour):** names change neither the number of elements nor the drawing.

## Security and data

The access is Rune's: a socket that only the same user can open, and in a debug build only. Programs of that user can already read its
files and memory, so the socket adds no right in a debug build. In a finished application it would: an agent could press "Approve" for its
own action. Therefore `OUC-011` and `OUC-021`. A screenshot and the tree of elements hold what the window shows; Rune leaves the content
of password fields out. Nothing is stored. No secrets, authentication or cryptography.
