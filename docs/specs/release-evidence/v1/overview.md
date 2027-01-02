# release-evidence: overview (feature, v1)

Non-normative. Requirements (`RLE-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can check how a release was built, what it contains, on which systems it was tested and how a theme integrated it (F-34).

## Scope and non-goals

1. **Proofs:** a check that every requirement of the roadmap has one.
2. **Files:** bills of materials, a record of the build and sums, beside each release.
3. **Page:** how to check them.

**Non-goals:** signed tags and attestations; built programs, because a release is source code; a judgement whether a test is good; the
licenses, which `scripts/check-licenses.sh` checks.

## Success criteria

- `trace` names no requirement for the commit of v1.0.0.
- A second person makes the same files from the tag.

## Assumptions and dependencies

- cargo-cyclonedx writes the bills. Another version of it can write other bytes, so `release.json` names the version.
- The platform results come from `compatibility-record`, and the numbers of requirements stay the same over the versions.

## Decisions and alternatives

- **The script counts names, it judges no test.** A test that names a requirement may still test it badly; that is the work of the reviewer
  of each change. The alternative, a list kept by hand, would be out of date with the next change.
- **Every package has a bill of its own.** Applications can use one alone. One bill for all would name parts that an application never gets.
- **A script in Python, not a part of `cargo xtask`.** Like the other scripts for releases, it is used only by maintainers.

## Risks

| Risk | Level | Response |
|---|---|---|
| A reader takes the trace for a proof that each test is good | low | The page and the note say what it shows and what not |
| Files are changed after the release | low | They can be made again from the tag |

## Open points

None.

## Release and rollback

Additive. Without the script, a release is made as before.
