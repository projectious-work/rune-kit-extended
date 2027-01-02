# latex-workbench: acceptance journeys (feature, v1)

## RJ1 Find a mistake

1. The user builds, and the list shows two errors and a warning (`LTX-001`, `LTX-030`, `LTX-034`).
2. They press the one of line 90. The line comes into view with the caret in it (`LTX-030`).
3. They write a line above it, and the sign moves along (`LTX-031`).
4. They press the error of another file, and the application opens it (`LTX-035`).

## RJ2 Between page and source

1. With Ctrl, Shift and Enter the place of the line is marked on the page (`LTX-010`, `LTX-032`).
2. Two presses on another paragraph put the caret at its line (`LTX-032`).

## RJ3 Write a formula

1. The user writes `\begin{it`; the list at the caret has the environment, and Tab puts all of it in (`LTX-022`).
2. They open a bracket; the line below says that nothing closes it (`LTX-020`).
3. In a formula its set form shows below the source (`LTX-021`, `LTX-033`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `LTX-001`, `LTX-002`, `LTX-010`, `LTX-011`, `LTX-020` to `LTX-022` | test | `src/model/latex/tests.rs` |
| `LTX-030`, `LTX-031`, `LTX-034` to `LTX-036` | test | `tests/latex_editor.rs`, `src/view/latex/state.rs` |
| `LTX-032`, `LTX-033` | test | `tests/latex_editor.rs`, `src/model/latex/tests.rs` |
| `LTX-020` to `LTX-022` | test | `tests/latex_editor.rs`, with dense texts |
| `LTX-022` | test | `tests/notation_source.rs`, in German and at every place |
| `LTX-030` to `LTX-033` | demonstration | The page LaTeX of the gallery in Chromium |

The tests named here come from the session that wrote the code. Beside them, every requirement has contract tests in `tests/contract_*/`,
written from this specification alone.
