# gallery-on-site: requirements (feature, v1)

Normative, *EARS* style. IDs `GOS-NNN` are unique in this slug and never reused. Names, addresses and texts are in
`interfaces.toml`, which prevails for them. **The gallery** is the example `gallery` of the architecture's catalog, **the
site** the documentation site in `docs-site/`, **the page** the entry `page`, and **the app** the browser build of the gallery
at `address.app`.

## The site with the gallery

- **GOS-001** `build.script` SHALL build the gallery for the browser and put it, with the record of `build.record`, into
  `build.folder`, which Git ignores.
- **GOS-002** Where `build.folder` holds a gallery, the site SHALL serve it at `address.app`, unchanged except for the texts of
  `app`.
- **GOS-003** The app SHALL come with the files of `notices`. They SHALL name every crate that the build contains with its
  version and license, and hold the license texts, those of fonts, of parts that stand only in the head of a source file and
  of the Rust standard library included. If no license text of a crate is found, then the build SHALL fail and name the crate.
- **GOS-004** The page SHALL have the button, texts and sections of `page`, and the site SHALL link to it from its menu and its
  start page.
- **GOS-005** The page SHALL name the version, the commit and the Rune revision that the gallery was built from, and SHALL say
  that it can be ahead of the last release.
- **GOS-006** The table of capability areas on the page Scope SHALL link each area that the gallery shows to its pages in the app.
  A test SHALL fail if a link into the app names a page or example that the gallery does not have.
- **GOS-007** The page SHALL say that nothing that a visitor types or pastes leaves the browser, and which browsers are supported.
- **GOS-008** Where `build.folder` holds no gallery, the site SHALL build without an error, the page SHALL show the text of
  `page.missing`, and links into the app SHALL lead to the page.

## Publishing

- **GOS-009** `publish.script` SHALL build the gallery from the commit that it publishes.
- **GOS-010** If a file of `build.required_files` is missing or empty, or the page names another commit, then the script SHALL
  publish nothing and exit with 1.
- **GOS-011** The site SHALL hold one build of the gallery, that of the last publication.

## The app

- **GOS-012** While the app loads, it SHALL show the text of `app.loading`. If a file of it cannot be loaded,
  then it SHALL show `app.missing_file`, and if it cannot start, `app.failure`. Without JavaScript it SHALL show `app.no_script`.
- **GOS-013** The app SHALL request files only from its own folder.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Security: confidentiality | 0 requests to other hosts | `GOS-013` |
| Reliability: faultlessness | 0 links into the app that name a missing page | `GOS-006` |
| Interaction capability: self-descriptiveness | size, version and commit stand on the page before anything is loaded | `GOS-004`, `GOS-005` |

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the site is public and serves static files; the app runs in the sandbox of
the visitor's browser and has no server part. *Tampering:* only a maintainer with push access publishes, and only commits of
`main`; the page names the commit, so that anyone can build it again. *Information disclosure:* what a visitor types stays in the
memory of the page (`GOS-007`, `GOS-013`); the builder takes the home folder out of the paths in the program. *Denial of
service:* the host limits the traffic of the site; the start page and the page load nothing of the app. *Spoofing*,
*repudiation* and *elevation of privilege* do not apply: there are no accounts.

**Data and class:** made-up data and public source code, class public. **Retention and deletion:** nothing about visitors is
stored by this project; the host of the site keeps logs of its own. A recording stays in the memory of the browser until the
visitor saves it. **Secrets, authentication:** none. The site is served with TLS by its host.

**Rules that do not apply (`PRF-036`):** `SDC-018` (no cryptography).
