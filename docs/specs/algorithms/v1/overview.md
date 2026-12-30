# algorithms: overview (feature, v1)

Non-normative. Requirements (`ALG-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users can read algorithms as pseudocode with numbered lines, keywords and formulas, as papers and textbooks set them (roadmap
F-141).

## Scope and non-goals

The lines and the reader of the notation are in `model.algorithm` and use no item of Rune. The view is in `view.algorithm`. Both
come with the feature `algorithms`, which switches on the formulas of `math`.

**Non-goals:** running an algorithm; checking whether it is right; the notation of `algorithm2e`; commands that an author defines;
colours for real programming languages; numbers for several algorithms and references to them, which are roadmap F-142.

## Success criteria

- An algorithm of a paper that uses `algpseudocode` without own commands is shown without a change to its text.
- An application shows an algorithm in fewer than 10 lines of code; the example of `AlgorithmView` is the measure.

## Assumptions and dependencies

- The feature `math` reads and draws the formulas and says them to a screen reader.
- `forms-and-validation` and `action-approval` provide `revealed` in `model.form`, which shows hidden signs by their code.
- The feature `export` is optional; with it an algorithm goes into a table or a picture.

## Decisions and alternatives

- **The notation of `algpseudocode`**: of the papers of 2023 to 2025 on arXiv, 21 % use the package `algorithm` around such a text,
  7 % use `algorithm2e`. The older `algorithmic` differs only in its capital letters, so both are read.
- **Steps as well as text**: an application that makes its algorithms itself needs no text to be parsed.
- **Always well formed**: a wrong text gives a mistake with its line and no half algorithm. So no view has to guess a depth.
- **The keywords belong to the view, not to the algorithm**: the same algorithm reads in English or German.
- **A formula that cannot be read stays as it is written**: one mistake in a formula hides no line.
- **A remark goes below its line where the room ends**, instead of into a column that would squeeze every line.

## Risks

| Risk | Level | Response |
|---|---|---|
| A text of a stranger is made to stop the window | medium | Limits for bytes, lines, depth and formulas; tests with hostile texts |
| An author expects a command that is not known | medium | The mistake names the command and the line; the known ones are in the catalog |

## Open points

None.

## Release and rollback

The feature `algorithms` is new. Taking it back removes its modules; nothing is stored.
