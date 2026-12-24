# grid-data-providers: requirements (feature, v1)

Normative, *EARS* style. IDs `GDP-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Blocks and requests

- **GDP-001** `RemoteRows` SHALL ask for blocks of a fixed size that start at multiples of that size, and SHALL NOT
  ask for a block that is complete, open or failed.
- **GDP-002** A need SHALL also ask for the block after the last needed one, unless the table ends before it.
- **GDP-003** Answers SHALL be accepted in any order. An answer to a request that is not open SHALL be `Stale` and
  change nothing.
- **GDP-004** If the query (sort, filters, search) changes, or the host resets the data, then all blocks, failures
  and the total SHALL be dropped and every open request SHALL be named as cancelled. Held edits survive. An
  arrangement with the same query SHALL change nothing.
- **GDP-005** At most as many requests as the limit of blocks SHALL be open; the farthest from the rows in view
  SHALL be cancelled. This holds for a retry too.

## Answers

- **GDP-010** If a block has more rows than asked, another number of rows than its total allows, or a row with
  another number of values than there are columns, then the block SHALL be refused with a typed error and count as
  failed.
- **GDP-011** The total MAY be unknown. A short block without a total SHALL mark the end of the table. While the
  total is unknown, one block of rows that are not loaded SHALL follow the last known row.
- **GDP-012** When the total shrinks, rows and requests beyond it SHALL be dropped.
- **GDP-013** Each identity SHALL be at one position. A newer block that holds an identity of an older one SHALL
  replace that one; of a block with unanswered edits only that row is dropped. If a block that was replaced so comes back with an identity of another, then it SHALL be
  refused with `duplicate_id`. So two broken answers cannot ask for each other without end.

## Memory

- **GDP-020** The host SHALL give the limits of `interfaces.toml`; values outside their ranges SHALL become the
  nearest ones inside. No answer SHALL make the cache hold more than these allow.
- **GDP-021** Above the limit of blocks, the block farthest from the rows in view SHALL be dropped.
- **GDP-022** A block with a row whose edit is not answered SHALL NOT be dropped for the limit, and does not count
  toward it. The number of such rows SHALL be limited; an edit above the limit SHALL be refused with
  `limit_exceeded`, and nothing SHALL be held.

## Edits

- **GDP-023** A row with an open editor SHALL count as held, so that its block is not dropped for the limit.
- **GDP-030** An accepted edit SHALL be written into the cached row, and requests that are open then SHALL be
  cancelled, because their answers may hold the old value. A rejected edit SHALL change no value.

## Failure

- **GDP-040** A failed block SHALL be listed with its rows and reason until it is retried, loaded or the query
  changes. At most 16 SHALL be listed; a reason of the host SHALL be cut after 200 characters.
- **GDP-041** A retry SHALL ask for that block only.
- **GDP-042** The grid SHALL name rows of a failed block as not loaded, not as loading. `LoadFailures` SHALL offer
  a retry, by pointer and keyboard, for the three listed blocks nearest to the rows in view, and SHALL give the focus to
  the grid after it. The others follow as these are retried.

## View

- **GDP-050** For a provider the grid and its controls SHALL offer sorting, filtering and search only where the
  provider declares it, and SHALL offer no grouping. `set_config` SHALL drop what is not declared.
- **GDP-051** Selection SHALL survive reloading, dropping and sorting anew of the blocks.
- **GDP-052** A provider without rows SHALL show the empty preset, and the no-result preset while a filter or a
  search is set.

- **GDP-053** For a provider, taking over an answer SHALL read the rows that are loaded and no other, so that its
  work depends on the blocks held and the rows in view, not on the size of the table. A source of the host has this
  only if it overrides `loaded_positions`: the default walks all rows.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** the host's answers carry data of a server. *Tampering:*
sizes, widths and identities are checked before a block is stored (`GDP-010`, `GDP-013`); no answer panics. The kind
of a value is not checked against its column; the host does that.
*Denial of service:* rows, blocks, open requests, failures and held edits are limited (`GDP-005`, `GDP-020` to
`GDP-022`, `GDP-040`). The size of one text value is not limited here; the host limits what it reads.
*Information disclosure:* errors name positions and identities, not values. *Spoofing*, *repudiation* and *elevation of
privilege* do not apply: transport and authorization are the host's.

**Data and class:** rows of the host in memory only, class set by the host. **Retention:** until dropped or reset.
**Secrets, authentication, cryptography:** none. **Rules that do not apply (`PRF-036`):** `SDC-017` (the library
opens no connection) and `SDC-018`.
