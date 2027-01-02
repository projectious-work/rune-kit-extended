# F-34 Release evidence: development note

## 2027-01-01 Files beside a release and the proof of every contract

**Roadmap item:** F-34, specification `release-evidence@v1`. **Status:** the commands and the page exist; the files of v1.0.0 follow
with the release. **Reader:** whoever prepares a release.

`scripts/release-evidence.py` replaces two things that were done by hand for v0.2.1: adapting the bill of materials, and looking up
whether each requirement has a proof.

### What the first run found

`trace` read the 136 contracts that `roadmap.yaml` named at `7031c9d`, with 3,105 requirements. For 2,253 a file of tests or code names
the number; for 829 only the table "Verification" or a journey of the contract assigns a proof. 23 had neither. A comment at the code
counted as a name in that run. Since the review only a file with a test counts, which added `CNS-003`:

| Contract | Requirements | Result |
|---|---|---|
| `command-palette@v1` | 12 | The tests existed and did not name them; the numbers are added |
| `property-inspector@v1` | 5 | The same |
| `live-charts@v1` | `LIV-008`, `LIV-022` | The same; `LIV-008` is the check `no-ambient-access` |
| `live-charts@v1` | `LIV-044`, `LIV-053` | No test existed; both are tested now, and the code was right |
| `document-blocks@v1`, `connection-states@v1` | `DBL-014`, `CNS-001` | The tests existed; the numbers are added |
| `connection-states@v1` | `CNS-003` | No test existed; one compares the shapes of the signs now, and the code was right |

The review also found `PLV-009`, `PLV-021` and `PLV-059` of `planning-views`, for which the contract promises a test that did not name them.
The first had one; the bar of a cell and the dashed outline of a waiting task are tested now. Five tests proved only a part of what
their new number says and prove all of it now: `CMD-023`, `CMD-024`, `CMD-031`, `DBL-014` and `PRP-028`.
For `PRP-028` the test compares what is laid out and drawn for 500 and 5,000 settings; it does not measure the walk over their keys before.

Requirements of an earlier version count as proven by a later one, because they keep their number.

### Decisions

- **The script counts names and judges no test.** 887 requirements now depend on what their contract says. This is weaker than a number in
  a test, and the page for users says so.
- **A bill for each package.** The packages in `crates/` can be used alone, and the one for simulations does not contain Rune.
  cargo-cyclonedx turns on what any package of the repository asks for, tests included. So the script keeps only what `cargo tree`
  lists for the package: 115 parts instead of 128 for the library, 93 instead of 137 for the HTTP adapter.
- **Only the commit of the tag.** The version stays 1.0.0 on main until the next release, so the version alone would let a later commit pass.
- **The time in a bill is that of the commit**, so a second run gives the same bytes. Tried twice with cargo-cyclonedx 0.5.10.
- **No signature.** The owner has no signing key for tags; `GIT-039` asks for one only as far as possible.

### Theme

`compatibility.toml` now names the tag of the theme, v1.0.0, as `CRC-029` asks for it at a release. That commit is `4b16202f`, which
both lock files use. The theme depends on Rune only and does not know this library, by decision of the owner on 2026-12-25; the
integration is the feature `theme-projectious` here. Its proofs are the tests `pth003` to `pth018` in
`tests/projectious_theme.rs`: every token group is assigned or derived, and every story is drawn in each appearance.

### Limits

- `cargo xtask platform` covers the package `rune-kit-extended` only, but the level `headless` of the compatibility record means all
  packages. So the tests of the other packages have to run beside it before a release, on Linux and on the owner's Mac; the
  command should cover them in a later version of `platform-build-trial`.
- No test starts a built program on Windows, an Intel Mac or Linux on aarch64.
