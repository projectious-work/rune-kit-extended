# Security test plan

What has to be tested before a release and after a change of a surface in the [security model](security-model.md). All
of it runs on a local build of the exact candidate. No test needs a network, an account or real data.

## Classes

| Class | Method and tool | Gate |
|---|---|---|
| Parsers of text from others: Markdown, data blocks, pasted text, stored arrangements | `cargo test --all-features --test hostile_input`: property tests with a fixed seed; the limit tests of each component | change and release |
| Work without end: text layout, links, graphs, charts, plans | `doc008_a_document_cannot_stop_the_application`, `sec006_no_repeated_pattern_takes_long`; before a release also pairs of patterns in a release build, by hand | change and release |
| Injection into spreadsheets | `sec006_no_text_leaves_its_cell_and_none_starts_a_formula` | change and release |
| Links, images and HTML in documents | `cargo test --all-features --test document_viewer` | change and release |
| Content in errors and logs | `dbl004_*`, `dgr034_*`, `sec006_a_damaged_data_block_*` | change and release |
| Injection into commands and paths of the scripts | Review of `scripts/` and `xtask/`; `shellcheck` | a change there, and release |
| Forbidden interfaces and `unsafe` code | `cargo xtask check` | change and release |
| Secrets | Secret scan of the files that Git tracks | release |
| Dependencies and licenses | `scripts/check-licenses.sh` (cargo-deny) with a fresh advisory database | a changed `Cargo.lock`, and release |
| Documentation site | Headers, content security policy and foreign hosts of the built pages | a change of the theme, and release |

Not applicable (`PRF-036`): server-side request forgery, CSRF, CORS, cookies, TLS, authorization, tokens, request limits,
health endpoints and containers, because there is no server; cryptography, because there is none; misuse of AI models
and agent tools, because the product contains neither.

## Attack goals of the penetration test

The attacker writes the content that a user of the application opens, pastes or loads. A person or an agent that did
not write the tested code tries each goal, by hand and with programs, and reports it as reached, not reached or not
tested.

1. Stop the window for more than a second with a document, a data block, a diagram, a cell or a stored arrangement.
2. Make the application crash.
3. Make a document connect to a server or read a file.
4. Make a click on a link open something that the application did not get to see.
5. Run a formula or command through a copied or exported table.
6. Change cells that the user did not select, or more than undo takes back.
7. Get content of a cell or document into an error or a log.
8. Overwrite or read a file through the gallery, its web server or the scripts.
9. Run foreign code in a page of the documentation site, or publish a state that is not on `main`.

## Results

The result of each run goes into a development note of the release: tested commit, surfaces, goals, what was left out and
the findings by severity. Details of a weakness in Rune that is not fixed there stay out of this repository.
