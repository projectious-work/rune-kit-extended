# gallery-on-site: acceptance journeys (feature, v1)

Each journey is observable; the cited requirements make it testable.

## J1 A visitor tries the library

1. Open the start page of the site and choose "Try the gallery": the page says how much is loaded, from which version and commit
   the gallery was built, and that typed text stays in the browser (`GOS-004`, `GOS-005`, `GOS-007`).
2. Press "Open the gallery": the loading text with the size appears, then the gallery (`GOS-002`, `GOS-012`).
3. On the page Scope, choose "Price" in the row Charts: the gallery opens with the price chart (`GOS-006`).
4. Look at the network view of the browser: every request goes to the folder of the app (`GOS-013`).
5. Open the notices: they name Rune, the fonts Inter and IBM Plex Mono, the Unicode data and each crate, with license texts
   (`GOS-003`).
6. Turn JavaScript off and open the app: a text says what is needed and leads back (`GOS-012`).

## J2 A writer changes the documentation

1. Without Rust, run `scripts/docs.sh build`: the site builds, the page Gallery says that the gallery is missing, and links of
   the page Scope lead there (`GOS-008`).
2. Run `scripts/docs-gallery.sh`, then the preview: the gallery is there. `git status` shows no new file (`GOS-001`).
3. Link to a page that the gallery does not have: `cargo test` fails and names the file and the address (`GOS-006`).

## J3 A maintainer publishes

1. Run `scripts/docs-deploy.sh --dry-run`: it builds the gallery and the site and pushes nothing (`GOS-009`).
2. Take a file of notices away from the build and take it over with `--built`: the script names the file and exits with 1
   (`GOS-010`).
3. Publish twice with a change in between: the site holds the second gallery only (`GOS-011`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GOS-006` | test | `cargo test --all-features --test docs_gallery` |
| `GOS-002`, `GOS-012`, `GOS-013` | test | journey J1 in a headless browser |
| `GOS-001`, `GOS-003`, `GOS-008` to `GOS-010` | test | journeys J2 and J3, dry run |
| `GOS-004`, `GOS-005`, `GOS-007`, `GOS-011` | inspection | journeys J1 and J3 on the published site |
