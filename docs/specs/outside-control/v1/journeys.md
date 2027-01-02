# outside-control: acceptance journeys (feature, v1)

## OJ1 A script fills a form

1. A developer starts the gallery with `--control` (`OUC-010`).
2. Their script opens the page Forms, finds the field Name by its label and writes into it (`OUC-001`, `OUC-002`).
3. It reads the value back.

## OJ2 An agent looks at a page

1. A developer adds Rune's MCP adapter to their agent, as the guide shows (`OUC-020`).
2. The agent opens a page, presses a button and takes a picture.

## OJ3 A wrong start

1. Someone starts a release build with `--control`. It ends with the reason (`OUC-011`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `OUC-001`, `OUC-002` | test | `tests/outside_control.rs` |
| `OUC-010`, `OUC-011` | test | `tests/outside_control.rs` for the options |
| `OUC-010`, `OUC-011` | demonstration | The gallery under Linux, as debug and as release build |
| `OUC-020`, `OUC-021` | inspection | `docs-site/content/docs/automation.md` |
