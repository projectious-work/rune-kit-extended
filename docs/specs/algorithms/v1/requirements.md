# algorithms: requirements (feature, v1)

Normative, *EARS* style. IDs `ALG-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which prevails
for them. **A step** is what the author gives; **a line** is a step with its depth in an algorithm. **A block** is what stands
between a step that opens it and the one that closes it.

## Lines

- **ALG-001** An algorithm SHALL be made from a title and steps, or from a text in the notation of `notation`. Both ways SHALL give
  the same lines for the same content.
- **ALG-002** Every block SHALL be closed by its own end, and `Else` and `ElseIf` SHALL stand in an `If` that has no `Else` yet. If not,
  there SHALL be no algorithm but an error. The depth of a line SHALL be the number of the open blocks around it; what opens, goes on
  with or closes a block SHALL be as deep as the block itself stands.
- **ALG-003** Numbers SHALL rise by one from 1 in the order of the lines. The kinds of `without_number` SHALL have none, and lines
  that are not shown SHALL NOT be counted.

## Notation

- **ALG-010** The reader SHALL take the commands of `notation`, also in the capital letters of the package `algorithmic`. Line breaks
  SHALL mean no more than spaces.
- **ALG-011** Within a line, formulas, names, strong words, code and `\Return` SHALL be pieces of their own. Characters of `unseen` in
  `action-approval@v2` SHALL be shown by their code as `ACA-022` says.
- **ALG-012** A text that cannot be read SHALL give one of the faults of `algorithm.fault` with the line on which the wrong
  command, or the one that it is an argument of, begins; for a block that is wrong, the line of its step. The fault SHALL name an unknown
  command, and the text of the error SHALL hold nothing of the algorithm.
- **ALG-013** What exceeds a limit of `limits` SHALL be refused, except for formulas: those after `formulas_in_a_line` SHALL stay as they are
  written. No text within the limits SHALL hold the window for longer than the measure under "Quality".

## Display

- **ALG-020** The view SHALL show the title between two lines, then the lines with their numbers, indented by their depth, with a fine
  line for each block around them. Keywords and formulas SHALL differ from other text by weight and type, not by colour alone. A line
  that is wider than its room SHALL go on below its own start, and its remark SHALL then go below it.
- **ALG-021** A formula that cannot be read SHALL stay as it is written, with its signs.
- **ALG-022** With the feature `export`, an algorithm SHALL give a table with all lines, their numbers, levels and remarks, and
  a picture of the view.
- **ALG-023** The host SHALL be able to leave out the numbers and the lines of `ends`, and to mark one line. The mark SHALL be a frame
  and a ground.

## Access and texts

- **ALG-040** The algorithm SHALL be a list with its title as name, and each line an item. Its name SHALL hold number, level, whether
  it is marked, its words with formulas as `math` says them, and its remark.
- **ALG-041** Every keyword and every message SHALL come from `AlgorithmMessages`, in English and German. What the author wrote SHALL
  stay as it is.

## Quality

| Characteristic (*ISO/IEC 25010*) | Value | Requirement |
|---|---|---|
| Performance efficiency: time behaviour | five hostile texts at the limit are laid out in under 4 seconds each, in a build without optimization | `ALG-013` |
| Interaction capability: inclusivity | 100 % of the lines have a name that a voice can read | `ALG-040` |

## Security and data

- **ALG-030** The debug output of a step, a line, a piece and an algorithm SHALL hold no text of them.

**External surfaces and trust boundaries (*STRIDE*):** the text of an algorithm and the texts of its steps are untrusted input.

| Threat | Control |
|---|---|
| *Spoofing*: a text pretends to be a message of the application | Every text stands in the algorithm only; messages come from the kit (`ALG-041`) |
| *Tampering*: hidden signs turn the order of the letters | `ALG-011` |
| *Repudiation* | Not the task of a view |
| *Information disclosure* | `ALG-030`; the library writes no log |
| *Denial of service*: huge or deeply nested input | `ALG-013` |
| *Elevation of privilege* | The reader runs nothing, loads no file and knows no command that defines another |

**Data and class:** algorithms, in memory only; class set by the host. **Retention and deletion:** with the state of the host.
**Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
