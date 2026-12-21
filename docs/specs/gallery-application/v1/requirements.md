# gallery-application: requirements (feature, v1)

Normative, *EARS* style. IDs `GAL-NNN` are unique in this slug and never reused. Names, paths, pages,
commands, packages and output formats are in `interfaces.toml`, which prevails for those values.
**Catalog** means `docs/specs/rune-kit-extended-architecture/v1/interfaces.toml`. **The gallery** is the
example `gallery` of the catalog (`RKA-002`, `RKA-053`). **Appearance** is one of the entries of
`appearance`. **Page** is one of the entries of `page`. **Linux** means the development container
(aarch64 Linux, no GPU); **the Mac** means the owner's Mac, the reference desktop.

## The application

- **GAL-001** The gallery SHALL be the Cargo example of `example`, built with every feature of the
  catalog, and SHALL start through `rune::run` with the window of `window`.
- **GAL-002** The gallery SHALL show a navigation list of the pages of `page`, in that order, and the
  content of the selected page beside it. The first page SHALL be selected at start.
- **GAL-003** The page `overview` SHALL show the crate version, the pinned Rune revision (12
  characters), the enabled Cargo features, the operating system and architecture, and the build profile.
- **GAL-004** Each page of a capability area SHALL list the stories of the catalogue of `view.stories`
  whose feature belongs to that area by `area_features`, in catalogue order, each with its identity and
  its component built by the story with the current `Kit`.
- **GAL-005** When a page of a capability area has no story, then it SHALL show the empty state of
  `empty_state` with the roadmap items of that area from `page`, and no placeholder component.
- **GAL-006** The gallery SHALL offer the appearances of `appearance` and apply the selected one to the
  navigation, the page and every story at once. The start appearance SHALL be `neutral-light`.
- **GAL-007** Each scene of `scene` SHALL be registered with `AppSpec::scenes` under its name, so that
  a scene selects a page and an appearance without input.
- **GAL-008** Every page, the appearance control and each navigation entry SHALL be reachable and
  usable by keyboard alone, and SHALL have the accessibility role and name of `accessibility`.
- **GAL-009** The gallery SHALL take colors, sizes and fonts only from the selected `Kit` and the
  library's token groups; fitness function `no-literal-color` SHALL hold for it as for the crate.
- **GAL-010** The gallery SHALL read no file, start no process, open no network connection and keep
  no state between runs.

## Tests on Linux

- **GAL-011** Headless tests of the gallery SHALL run in `cargo test` without a window or GPU, and
  SHALL check for every page in every appearance: the page renders, the roles and names of
  `accessibility` are in the accessibility tree, and GAL-004 or GAL-005 holds.
- **GAL-012** A headless test SHALL select every page by keyboard alone, starting from the first.
- **GAL-013** `cargo xtask gallery snapshots` SHALL write one PNG per scene of `scene` to the folder
  of `snapshots`, at scale 2, without a display server, and print one line per file in the format of
  `output`.
- **GAL-014** `cargo xtask gallery window` SHALL start the virtual display of `window_test` on a free
  display number, run the gallery in it, and pass when the gallery is still running after
  `settle_s` seconds and a screenshot of the window is not a single color. It SHALL then stop the
  gallery and the display and write the screenshot to the folder of `snapshots`.
- **GAL-015** If a program of `window_test.programs` is missing, then `cargo xtask gallery window`
  SHALL exit with 2 and name the missing program and the packages of `container_packages`.
- **GAL-016** `cargo xtask check` SHALL run the headless tests of GAL-011 and GAL-012 as part of its
  `test` step. It SHALL NOT run GAL-013 or GAL-014.
- **GAL-017** The packages of `container_packages` SHALL be installed by
  `.devcontainer/Dockerfile.local`, so that a rebuilt container can run GAL-014.

## The macOS build

- **GAL-018** `cargo xtask gallery macos` SHALL build the gallery for `macos.target` with the profile
  of `macos.profile` on Linux, linking with the toolchain's `ld64.lld` through `scripts/cc-ld64.sh`, and
  SHALL write the application bundle of `macos.bundle` with the files and `Info.plist` keys listed there.
- **GAL-019** The executable in the bundle SHALL be a Mach-O file for `arm64` with a code signature
  load command (ad-hoc signature), so that the Mac starts it without signing on the Mac.
- **GAL-020** The command SHALL find the macOS SDK in the environment variable or default folder of
  `macos.sdk`. If no SDK is found there, then it SHALL exit with 2 and print the copy instruction of
  `macos.sdk.instruction`.
- **GAL-021** The command SHALL print the bundle path and size, the Rune revision and the build time in
  the format of `output`, and SHALL NOT start the application.
- **GAL-022** Building for macOS SHALL leave the Linux build, its features and its build settings
  unchanged, and the build budget of `workspace-and-checks@v1` (`WSC-021`) SHALL still hold.

## Documentation

- **GAL-023** The document of `document` SHALL explain how to run each command, how the owner copies the
  SDK once, where the bundle appears on the Mac, and that the macOS build is a review build: it does not
  change the support level of macOS in the compatibility record.

## Security and data

- **GAL-024** The SDK folder and every output folder SHALL be ignored by Git, and no file of the SDK
  SHALL be committed or copied into the bundle.
- **GAL-025** `cargo xtask gallery` SHALL start only `cargo`, the gallery itself, and the programs of
  `window_test.programs`, SHALL write only under `target/`, and SHALL start the virtual display without
  network listeners.
- **GAL-026** The stories and fixtures the gallery shows SHALL contain synthetic data only.

**Rules that do not apply (`PRF-036`):** the gallery handles no personal data, credentials, network
traffic or cryptography; the SDK is a build input that stays on the owner's machines.
