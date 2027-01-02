# latex-engine: acceptance journeys (feature, v1)

The folder `fixtures/` has a document, a font with its metrics, and the list of fonts, which are enough to run the engine without LaTeX.

## LJ1 Show a document

1. The application gives `page.tex` and answers with the files of `fixtures/`. It gets one page of 200 by 100 points with the letters A, B
   and C, the last one red (`LXE-001`, `LXE-002`, `LXE-005`, `LXE-020`, `LXE-021`, `LXE-023`).
2. It gets the page ready and shows it at twice its size. The view is 400 by 200 points and has the role of a document (`LXE-030`).
3. The user selects the line and copies `ABC` (`LXE-031`).
4. It asks again with the same answers and gets the same outcome (`LXE-010`).

## LJ2 A document with mistakes

1. `mistake.tex` gives the log in `mistake.log` and one entry, `3: Undefined control sequence` (`LXE-003`, `LXE-004`).
2. The application answers that `cmr10.pfb` is not there. The items of the letters are there without
   outlines, and `missing` names the file. A document that reads a missing file with `\input` ends there
   (`LXE-006`).
3. A document with endless mistakes ends with the 100th, and `errors` has 100 entries (`LXE-003`).

## LJ3 Start quickly

1. The application runs definitions that end with `\dump` and keeps `format` (`LXE-007`).
2. It runs a document with that state, which uses a definition from it (`LXE-007`).
3. It changes one byte of the state, wherever it is: the run ends with `Stop::Format` (`LXE-008`).
4. It runs a document with the letter `ä` once as UTF-8 and once with `bytes`: one sign, then two (`LXE-009`).

## LJ4 Links and pictures

1. A document has a link to an address, a link to a page, and a PNG file. The drawing has both links with their frames and the file unchanged
   (`LXE-024`, `LXE-025`).
2. The view shows both links with the role `link`; a press reports the address (`LXE-032`).
3. Without `pictures` the place of the picture stays empty; with it, its pixels are there (`LXE-033`).
4. A page with an area at half strength that multiplies with the one below shows the color that PDF asks for (`LXE-034`).
5. The page view of documents shows such a page beside others (`LXE-035`).

## LJ5 A document that means harm

1. It tries to start a program and to read a file by its path. Nothing happens but the questions of `LXE-005` to the host (`LXE-040`).
2. It repeats itself for ever: the run ends with `Stop::Limit("steps")`, and the pages finished before are there (`LXE-042`).
3. It fills the memory, writes for ever, or nests without end: each time the run ends with the name of the limit (`LXE-041`, `LXE-042`).
4. The application answers false to `goes_on`: the run ends with `Stop::Host` (`LXE-043`).

## LJ6 Build without it

1. A build without the feature has neither the engine nor its modules (`LXE-045`).
2. The engine compiles for the browser and for phones (`LXE-047`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `LXE-001` to `LXE-010` | test | journeys LJ1 to LJ3; in the package the cases that hold the log of pdfTeX |
| `LXE-020`, `LXE-021`, `LXE-023` to `LXE-025` | test | journeys LJ1 and LJ4 |
| `LXE-022` | demonstration | A document with `\usepackage[T1]{fontenc}` and the files of Latin Modern |
| `LXE-030` to `LXE-035` | test | journeys LJ1 and LJ4 |
| `LXE-040` to `LXE-043` | test | journey LJ5 |
| `LXE-040` | inspection | The sources use no clock, file, connection or program, which `no-ambient-access` checks, and the documentation of `Host` |
| `LXE-041` | demonstration | Tens of thousands of damaged documents, fonts, pictures and stored states |
| `LXE-044` | analysis | Each cut counts its work, and the count is bounded; measured with hostile pages |
| `LXE-045`, `LXE-047` | test | journey LJ6 |
| `LXE-046` | inspection | The sources, which name what they follow |
| `LXE-002`, `LXE-034` | demonstration | The documents and pictures under `compared`, next to pdfTeX |
