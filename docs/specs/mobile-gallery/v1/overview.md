# mobile-gallery: overview (feature, v1)

Non-normative. Requirements (`MOG-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Reviewers can try every component on a phone or tablet, with measurements from real devices (roadmap F-69).

## Scope and non-goals

The gallery with a second frame for phones, an app for iOS and one for Android from the same pages, the scripts that build them, and
the trial that decides whether the mobile systems count as supported (`RKE-046`).

**Non-goals:** publishing in a store; crash reports; a tablet layout of its own, as tablets get the gallery of the desk or of the phone by
their width.

**Builds on:** `mobile-shell@v1` for the frame and `narrow-layouts@v1` for tables, dashboards and toolbars.

## Success criteria

- No page is missing on a phone, and none needs a mouse.
- One command builds and starts each app on a machine that has the tools of the system.

## Assumptions and dependencies

- Rune `6e57ad7` has hosts for iOS and Android and tools that pack an app. They are used, not copied.
- iOS needs a Mac with Xcode, and a device needs a signature of its owner. Android needs its SDK and NDK.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| The same pages with another frame | a smaller gallery for phones | reviewers want to see every component, and two galleries would drift apart |
| A workspace of its own in `examples/mobile` | an example of the crate | Android loads a library, which an example cannot be |
| The recording leaves through the share sheet | a file in a folder of the app | users reach such a folder only with a cable |
| Settings of a component behind a button | below the component | tables and plans scroll themselves and would trap the page |

## Risks

| Risk | Level | Response |
|---|---|---|
| Signing for iOS needs the owner's account | medium | the script takes identity and profile and stores neither |
| Building all pages takes long | low | release builds only, into a folder of their own |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Trial on one iPhone and one Android phone; until then the two systems stay `declared` in the compatibility record | Bernhard | joint review before v1.0 |
| The Android script has not run to its end yet, because the SDK was not at hand; the code is checked for the triple | Bernhard, on the Mac | joint review before v1.0 |

## Release and rollback

The apps are not part of a release. They are taken back by removing `examples/mobile` and the scripts.
