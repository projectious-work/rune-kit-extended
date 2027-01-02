# Write LaTeX with its problems at the line

## In short

An editor for LaTeX shows what the last build found at the lines where it is. The user jumps between a page and its source, and sees the
formula that they are writing at once.

## What changes

| Topic | Before | After |
|---|---|---|
| Source of LaTeX | A plain field for text | An editor with numbers of lines, colors, suggestions and a help |
| Errors | The user reads the log | A list and signs at the lines; a press leads there |
| Page and source | No way between them | From a line to its place, and back |
| Formulas | Seen after a build | Seen while writing |

## What it looks like

![A line and its place on the page](design/page.png)

![A quick look at a formula](design/formula.png)

## What you decide

| Point | What it means |
|---|---|
| The application runs LaTeX | The library stays small and works in the browser. Each application decides where LaTeX runs and shuts it in. |
| The signs follow the text | After a change they stay right, but the pages are older than the text. The editor says so. |
| The quick look shows only what is at the caret | It is there at once. It is no replacement for the pages. |

## Terms and idea explained

- **Log:** the text that LaTeX writes while it works.
- **SyncTeX file:** a file that says which line of the source made which place on a page.

Example: Mira builds their offer and gets an error at line 90. They press it, correct the command and build again. On the page a number looks
wrong; two presses on it lead to its line.

## Status

| Step | State | Deviation |
|---|---|---|
| Log, pages and lines, check, suggestions | done | None |
| Editor and page view | done | None |
| Drawings of TikZ in the quick look | done | The application can give its own; otherwise the reader of the library draws them |
| Security test | not started | None |
| Trial on real phones | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| A problem leads to its line. | `LTX-030` |
| Signs stay right while writing. | `LTX-031` |
| Page and source lead to each other. | `LTX-032` |
| The application runs LaTeX, and only one build at a time. | `LTX-034` |

## The contract in prose

The application gives the editor a file and its text. When the user asks for a build, the application runs LaTeX and gives the log back.
The editor shows the problems and keeps them at their lines. For the way between page and source the application reads the SyncTeX file
with `PageSync` and passes places to the page view.
