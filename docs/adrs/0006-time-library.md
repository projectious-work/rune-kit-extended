# 0006. `jiff` with a built-in time zone database

- **Status:** Accepted
- **Date:** 2026-12-20
- **Deciders:** owner, in the working session of 2026-12-20

## Context

Planning and time charts need dates, instants, named time zones and correct arithmetic across
daylight-saving changes. The library must not read files (`RKE-050`).

State of the art, checked on crates.io on 2026-12-20:

| Option | Version | License | Assessment |
|---|---|---|---|
| **jiff** | 1.1.1, December 2026 | Unlicense or MIT | Separate types for date, instant and zoned time; arithmetic aware of daylight saving; the database can be bundled; minimum Rust 1.85 |
| chrono with chrono-tz | 0.4.46 and 0.10.4 | MIT or Apache-2.0 | Widely used; bundled database; calendar arithmetic across daylight saving needs more care |
| time | 0.3.55 | MIT or Apache-2.0 | Offsets only; no named time zones of its own |
| icu_calendar | 2.4.0 | Unicode-3.0 | Calendar systems, which is another problem |

With its default features, `jiff` reads the time zone files of the operating system.

## Decision

Use `jiff` in the model layer under the MIT license, with default features off and
`tzdb-bundle-always` on. The host passes the time zone and the current time in.

## Consequences

- The same input gives the same result on every platform, including the web.
- New time zone rules reach users only through a release. Release checks include updating the database.
- `jiff` types appear in the public API, so its major versions matter to hosts.

## Governance

Fitness function `no-ambient-access`; a check of the enabled `jiff` features in `cargo tree`; property
tests across daylight-saving changes.
