# mobile-gallery: requirements (feature, v1)

Normative, *EARS* style. IDs `MOG-NNN` are unique in this slug and never reused. Names and values are in `interfaces.toml`, which
prevails for them.

## The frame

- **MOG-001** Where the window is narrower than the first breakpoint of the design layer, or is used by touch and lower than `low`, the gallery
  SHALL stand in a `MobileShell` with the places of `place`. Otherwise it SHALL stay as `gallery-application` says.
  The window on a desk cannot become that narrow (`example.window`); there the page "Phone layouts" and a narrow window of the browser show the layouts.
- **MOG-002** The button of the bar and the system's way back SHALL lead from an example to its page and from a page to the list. On the
  list, the settings and the start page the system's way back SHALL leave the app to the system.
- **MOG-003** The list SHALL hold every page of the gallery with its mark, and the search. The settings SHALL hold appearance, theme, size,
  less motion and, in the apps and in a browser, the recording.

## The pages

- **MOG-010** Every page SHALL open at 360 by 780 points, upright and with touch. No text and no control SHALL stand outside of the window unless a place that
  scrolls sideways holds it or it belongs to a drawing that the user moves. Whatever stands below the window SHALL be reached by scrolling.
- **MOG-011** Pages with a table, a dashboard or a side column SHALL use cards, a stack and a button that shows the side column in the place of the
  component. A component that fills its page SHALL have at least `usable` points with its controls, and the page SHALL scroll for it.
- **MOG-012** The controls of the gallery itself and of the components of this library SHALL be at least 44 by 44 points on touch. Links
  within a text, what stands in the drawing of a graph, which grows by zooming, and Rune's own components MAY be smaller.
- **MOG-013** On a page that is about one component, that component's own content SHALL begin at the latest at 45 of 100 parts of the height
  at 360 by 780 points. A page that does not SHALL stand in the test with its reason.

## The apps

- **MOG-020** `examples/mobile` SHALL be a workspace of its own with its own lock file, on the Rune revision of the root, and hold no page, but only the
  entries of the two systems, their manifest and the packaging data.
- **MOG-021** `cargo check` of it SHALL pass for the two mobile triples of the architecture's `target`.
- **MOG-022** The scripts SHALL take the packaging tools from the pinned Rune revision, install nothing, write only below `target/`, name each
  missing tool with the command that installs it, and hold no signing identity, password or account.
- **MOG-023** The Android app SHALL ask for no permission but `ACCESS_NETWORK_STATE`, which Rune's host reads. The gallery SHALL open no connection.

## Measurements

- **MOG-030** The apps SHALL record as `gallery-application` says, in memory, and only after the user starts it. The recording SHALL leave the app only
  through the share sheet that the user opens.
- **MOG-031** A mobile system SHALL become `verified` in the compatibility record only after a device has passed each line of `trial`, and the
  record SHALL name device, system version and the commit.

## Quality

- **Performance efficiency (time behaviour):** on the devices of `trial`, 95 of 100 frames of the standard pages within the budget of `rune-kit-extended`.
- **Flexibility (installability):** one command for each app after the tools are installed.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the share sheet (information disclosure: the user sees the text before they send it, and a
recording names no user, account or path, `GAL-041`); the installed app (tampering: signed by the owner on iOS, with a debug key on
Android, not for a store). Spoofing, repudiation, denial of service and elevation of privilege do not apply: there is no account, no server and
no permission.

**Data and class:** the recording, internal: device model, system version and times. **Retention and deletion:** in memory until the app closes.
**Secrets, authentication, cryptography:** none in the repository; identity and profile for iOS are parameters.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography of its own).
