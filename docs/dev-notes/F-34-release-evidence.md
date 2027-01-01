# F-34 Release evidence: development note

## 2027-01-01 Files beside a release and the proof of every contract

**Roadmap item:** F-34, specification `release-evidence@v1`. **Status:** the commands and the page exist; the files of v1.0.0 follow
with the release. **Reader:** whoever prepares a release.

`scripts/release-evidence.py` replaces two things that were done by hand for v0.2.1: adapting the bill of materials, and looking up
whether each requirement has a proof.

### What the first run found

`trace` read the 136 contracts that `roadmap.yaml` named at `7031c9d`, with 3,105 requirements. For 2,253 a file of tests or code names
the number; for 829 only the table "Verification" or a journey of the contract assigns a proof. 23 had neither:

| Contract | Requirements | Result |
|---|---|---|
| `command-palette@v1` | 12 | The tests existed and did not name them; the numbers are added |
| `property-inspector@v1` | 5 | The same |
| `live-charts@v1` | `LIV-008`, `LIV-022` | The same; `LIV-008` is the check `no-ambient-access` |
| `live-charts@v1` | `LIV-044`, `LIV-053` | No test existed; both have one now, and the code was right |
| `document-blocks@v1`, `connection-states@v1` | `DBL-014`, `CNS-001` | The tests existed; the numbers are added |

Requirements of an earlier version count as proven by a later one, because they keep their number.

### Decisions

- **The script counts names and judges no test.** 829 requirements depend on what their contract says. This is weaker than a number in
  a test, and the page for users says so.
- **A bill for each package.** The packages in `crates/` can be used alone, and the one for simulations does not contain Rune.
- **The time in a bill is that of the commit**, so a second run gives the same bytes. Tried twice with cargo-cyclonedx 0.5.10.
- **No signature.** The owner has no signing key for tags; `GIT-039` asks for one only as far as possible.

### Theme

`compatibility.toml` now names the tag of the theme, v1.0.0, as `CRC-029` asks for it at a release. That commit is `4b16202f`, which
both lock files use. The theme depends on Rune only and does not know this library, by decision of the owner on 2026-12-25; the
integration is the feature `theme-projectious` here. Its proofs are the tests `pth003` to `pth018` in
`tests/projectious_theme.rs`: every token group is assigned or derived, and every story is drawn in each appearance.

### Limits

- `cargo xtask platform` covers the package `rune-kit-extended` only, but the level `headless` of the compatibility record means all
  packages. So `cargo test --workspace --all-features --locked` has to run beside it before a release, on Linux and on the owner's Mac; the
  command should cover them in a later version of `platform-build-trial`.
- No test starts a built program on Windows, an Intel Mac or Linux on aarch64.
