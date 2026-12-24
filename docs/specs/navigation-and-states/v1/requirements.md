# navigation-and-states: requirements (feature, v1)

Normative, *EARS* style. IDs `NAV-NNN` are unique in this slug and never reused. Names, texts, roles and keys are
in `interfaces.toml`, which prevails for them.

## Shared types

- **NAV-001** `model.base` SHALL provide `Loadable` as in `loadable`, in every build.
- **NAV-002** `view.messages` SHALL provide `Messages` with the fields and English defaults of `messages.fields`.
  Every text the components of this feature supply SHALL come from the `Messages` of the `Kit`.
- **NAV-003** Placeholders SHALL be filled as `messages.placeholders` says. A label that contains braces SHALL appear
  unchanged.

## Pagination

- **NAV-010** `Pagination` SHALL show the page numbers of `pagination.shown` and mark the current one for
  assistive technology and by more than color.
- **NAV-011** When the user activates another page, previous or next, the component SHALL call the handler once
  with that page number. The current page SHALL emit nothing.
- **NAV-012** On the first page, previous SHALL be disabled; on the last page, next SHALL be disabled.
- **NAV-013** If `page` is 0 or greater than `pages`, then the nearest valid page SHALL be shown. If `pages` is 0,
  then no page button SHALL be shown and previous and next SHALL be disabled. The work SHALL NOT depend on `pages`.

## Breadcrumbs

- **NAV-020** `Breadcrumbs` SHALL show the crumbs in order; the last is the current place and no link.
- **NAV-021** While `breadcrumbs.collapsed` applies, the middle crumbs SHALL be replaced by one button, which emits
  `Expanded`. A crumb SHALL emit `Selected` with its identity.
- **NAV-022** Separators SHALL be hidden from assistive technology.

## Stepper

- **NAV-030** `Stepper` SHALL show each step with the sign of `stepper.signs`, its label and, in its accessible name,
  its position and state.
- **NAV-031** When the user activates a step, the component SHALL call the handler once with its identity. The
  current step SHALL emit nothing.
- **NAV-032** Without a handler, a step SHALL be shown disabled for activation, not hidden.

## State presets

- **NAV-040** `StatePanel` SHALL provide the presets of `state_panel.new` with their roles and default titles.
- **NAV-041** Where an action is set, the panel SHALL show one button with its label, which calls the handler once.
- **NAV-042** `loadable` SHALL draw the content of `Ready` and otherwise the preset of the state.
- **NAV-043** While reduced motion is requested, the loading preset SHALL NOT animate position or size.

## Common rules

- **NAV-050** Each story of `story.ids` SHALL be in the catalogue and meet `TCS-017` to `TCS-019` of
  `token-contract-and-stories`.
- **NAV-051** Every action SHALL work with Tab and Enter or Space as with the pointer.
- **NAV-052** Colors SHALL come from `PatternTokens` or the `Kit`.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the host passes labels and error texts, which may come from
users or remote systems. They are drawn as plain text: no markup, link or placeholder in them is
interpreted (*tampering*, `NAV-003`). A large page count costs nothing (*denial of service*, `NAV-013`). The host decides
which error text it passes; the library logs none (*information disclosure*, `RKA-060`). *Spoofing*,
*repudiation* and *elevation of privilege* do not apply: the host acts on events in its own process.

**Data and class:** labels, error texts and identities of the host, in memory only; class set by the host.
**Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
