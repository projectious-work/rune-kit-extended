# release-evidence: requirements (feature, v1)

Normative, *EARS* style. IDs `RLE-NNN` are unique in this slug and never reused. Names, files and reasons are in
`interfaces.toml`, which prevails for them. **Contract** means a version in `specs` of a feature in `roadmap.yaml`.

## Proof of the contracts

- **RLE-001** The command `trace` SHALL read every contract and SHALL print for each how many requirements it has, how many are
  named in code and how many only the contract assigns, as `proof` says.
- **RLE-002** IF a requirement has neither, or IF a contract names a test file that does not exist, THEN `trace` SHALL name it and
  fail.

## Files of a release

- **RLE-010** The command `bundle` SHALL write a bill of materials for each package of the repository except the checks.
- **RLE-011** It SHALL write `release.json` with the source commit and its tree, the toolchain, the tools, the revision of Rune, the
  release of the theme, the packages, the contracts and the platform results of `compatibility.toml`.
- **RLE-012** It SHALL write `SHA256SUMS`. No file SHALL name a folder of the computer that made it.
- **RLE-013** IF a state of `refusal` holds, THEN it SHALL name every reason and write nothing. With `--trial` it SHALL write the files,
  mark them as a trial and name the reasons in `release.json`.
- **RLE-014** Two runs on the same commit with the same tools SHALL give the same bytes.
- **RLE-015** A bill SHALL name exactly the packages that an application can get with its package, as `interfaces.toml` says.

## Documentation and release

- **RLE-020** The documentation SHALL have the page of `page`. It SHALL say how a user checks the files and what is not proven.
- **RLE-021** Each GitHub release from v1.0.0 on SHALL have these files attached, made from the commit of its tag. *(Checked by
  review.)*
- **RLE-022** Before a stable release, a theme in a repository of its own SHALL have been used with every token group and story of
  this library, and the development note of the release SHALL name its release and the tests. *(Checked by review.)*

## Quality

- **Reliability (faultlessness):** 0 requirements of the roadmap without a proof (`RLE-002`).
- **Maintainability (testability):** 0 bytes differ between two runs (`RLE-014`).

## Security and data

The files are public and hold names and versions of packages, commits and kinds of computers. They hold no secret and nothing about a
person; `RLE-012` keeps the folders of a maintainer out. The command starts only git, cargo and rustc, without a shell, and deletes only
the files that it made. The sums show a damaged download; whoever can change the files of a release can change the sums too, and the tag is
not signed. So a user who needs more makes the files again from the commit (`RLE-014`). No authentication or cryptography is added.
