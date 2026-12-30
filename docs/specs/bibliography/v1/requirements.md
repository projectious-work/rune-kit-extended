# bibliography: requirements (feature, v1)

Normative, *EARS* style. IDs `BIB-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Reading works

- **BIB-001** The reader SHALL accept the entries of a *BibTeX* file with values in braces, in quotes, as numbers and as
  words, joined by `#`, with the words of `@string` and the months. It SHALL take the names of types and fields of *BibLaTeX*
  too. A work SHALL take the fields that it lacks from the work that its `crossref` names.
- **BIB-002** The reader SHALL split names into given name, particle, family name and suffix as *BibTeX* does. A name in
  braces SHALL be that of an organization.
- **BIB-003** Accents, letters, dashes and quotes of *LaTeX* SHALL become the signs they mean; of a command that the reader
  does not know, only its argument SHALL stay.
- **BIB-004** IF an entry has a mistake, THEN the reader SHALL say its kind and its line, and SHALL read the entries after it.
- **BIB-005** A date SHALL be read as far as it goes: a year, a month, a day, a span or an open end.

## Citations

- **BIB-010** The citations SHALL become labels in the chosen style. WHERE the style counts, the numbers SHALL follow the
  order of the text or of the names, and three or more in a row SHALL be joined.
- **BIB-011** WHERE the style names authors and years, a citation in a sentence SHALL put only the year in brackets, and more
  authors than the style allows SHALL be shortened.
- **BIB-012** WHEN two works would have the same label, each SHALL get a letter, and names that differ only in the given name
  SHALL show its initial.
- **BIB-013** Only the notations of `notation` SHALL count as citations. Code, addresses of mail, words of links and signs
  behind a backslash SHALL stay as they are.
- **BIB-014** IF a work is not in the bibliography, THEN its name SHALL stand in the text with a question mark and in the list
  of missing works. An unknown name outside of brackets SHALL stay, because it can mean a person, and brackets
  with only unknown names such as `fig:way` SHALL stay, because they mean a place in the same document.
- **BIB-015** `\nocite` SHALL put works into the list without a label; `\nocite{*}` SHALL put all.

## List of works

- **BIB-020** The list SHALL hold each cited work once, with what its entry knows, in the order of the style. A part that is
  missing SHALL leave no sign behind.
- **BIB-021** The number of a work and its address SHALL be a link only if its scheme is one of those that the architecture
  allows for documents.
- **BIB-022** The words of labels and list SHALL come from `CitationWords`.
- **BIB-023** What an entry holds SHALL show as text. It SHALL NOT become a heading, an image, a formula or a link that leads
  elsewhere than its words say.

## Writing

- **BIB-030** What the library writes as *BibTeX* SHALL read as the same works again.

## Limits

- **BIB-040** IF a file exceeds one of the limits, THEN the reader SHALL refuse it with the name of the limit or leave the entry
  out with a fault. Time and memory SHALL grow with the length of the file and not with its nesting.
- **BIB-041** IF a text exceeds one of the limits for citations, THEN it SHALL be refused with the name of the limit, and what
  showed before SHALL stay.

## Look and use

- **BIB-050** WHEN the user activates a citation, the view SHALL scroll to its work, mark it and say so. The work SHALL offer the
  way back to this citation first of all and to its other citations, and the way back SHALL mark the citation in the text.
- **BIB-051** Everything SHALL work with the keyboard. After a jump the focus SHALL be at the place that it led to.
- **BIB-052** WHEN the user activates another link, the host SHALL be told; the library opens nothing.
- **BIB-053** Missing works SHALL stand above the list and mistakes of the file in `FaultList`, in words and not by color alone.
- **BIB-054** The user SHALL be able to copy the list as text and the cited works as *BibTeX*. That SHALL be announced.
- **BIB-055** WHEN the text changes, the marked work SHALL stay marked as long as it is cited.
- **BIB-056** The view SHALL build at most the works of `works_at_once` until the user asks for more or a citation leads further.
- **BIB-057** Distances, colors and type SHALL come from the design layer, texts from `BibliographyMessages`. Separate controls
  SHALL stand apart by `space.related`. Everything SHALL fit into 360 points. WHERE the `Kit` has touch sizes, every button
  SHALL be at least 44 points high and wide; a citation is a word of its sentence.

## Quality

- **Performance efficiency (capacity):** a file of 8 MiB with 20,000 works is read without a call for each level (`BIB-040`).
- **Interaction capability (accessibility):** 0 actions need a pointer (`BIB-051`).

## Security and data

File and text are untrusted input. *Denial of service:* `BIB-040`, `BIB-041` and `BIB-056` bound the work. *Tampering:* no
entry can change how the rest of the document looks (`BIB-023`). *Information disclosure:* a fault names the key and the line
of an entry and nothing else of it. Nothing in them is run, opened or fetched (`BIB-021`, `BIB-052`).

**Data and class:** what the works and the text hold; class set by the host. They are held in memory only. **Secrets,
authentication, cryptography:** none.
