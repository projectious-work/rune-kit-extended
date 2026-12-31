# host-adapters: overview (feature, v1)

Non-normative. Requirements (`HAD-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers add separate packages that connect data providers to common sources, an HTTP service or an SQLite file (F-57).

## Scope and non-goals

1. `crates/adapter-sqlite`, package `rune-kit-extended-adapter-sqlite`.
2. `crates/adapter-http`, package `rune-kit-extended-adapter-http`, with the JSON format of the service.

Both carry out `BlockRequest` and `CellChange` of `grid-data-providers@v1`.

**Non-goals:** other databases, GraphQL and OData, a server for the JSON format, caching, threads of their own, grouping on
the server, new and removed rows, publishing.

## Success criteria

- A remote table over an SQLite file needs fewer than 30 lines in the host.
- For every kind of column and filter SQLite gives the rows that the grid gives in memory.

## Assumptions and dependencies

- `rusqlite` with the bundled SQLite: `MIT`; SQLite is in the public domain. Building it needs a C compiler.
- `ureq` without TLS: `MIT OR Apache-2.0`. With its own TLS it would bring `webpki-roots` under `CDLA-Permissive-2.0`, which
  `deny.toml` does not allow.

## Decisions and alternatives

- **The host brings the connection or the client.** So the packages need no settings for passwords, certificates, proxies or
  journals.
- **The rules of the grid are functions inside SQLite**, for the order of text, of decimal numbers and of times, and for
  "contains". Without them capital letters and umlauts would sort in another way than in memory. The price: an index of the
  table does not help sorting text.
- **Calls that wait** instead of `async`. The host has its own way to run work; a thread and a channel are enough.
- **An own JSON format.** No common one has all filters of the grid with exact decimal numbers.

## Risks

| Risk | Level | Response |
|---|---|---|
| Large tables sort slowly | medium | The host can stop a request and offer sorting for some columns only, by `Capabilities` |
| Services differ | low | The format has a version; a host can write an adapter of its own |

## Open points

None.

## Release and rollback

The packages are not published. The library does not depend on them; taking them back means removing two folders.
