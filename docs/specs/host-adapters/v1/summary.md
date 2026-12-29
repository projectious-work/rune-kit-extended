# Connect tables to SQLite and HTTP

## In short

Two small packages connect a remote table to an SQLite file or to an HTTP service. A developer names the table and its
columns; sorting, filters, search and edits then work without further code. The library itself still opens no file and no
connection.

## What changes

| Topic | Before | After |
|---|---|---|
| Rows from SQLite | Each application writes its own statements | A list of columns is enough |
| Rows from a service | Each application invents its own format | A described JSON format and a finished client |
| The library | Opens no file and no connection | The same |

## What it looks like

![How rows reach the table](diagrams/rows.toml)

## What you decide

| Point | What it means |
|---|---|
| Separate packages | Who does not need them does not build them. They are not published. |
| The service has to speak our JSON format | It is described in the package and is small. Other formats need an own adapter. |
| The application brings encryption and passwords | The HTTP package never sees a password. HTTPS needs a switch in the application. |
| SQLite is built in | The package brings the C code of SQLite, which is in the public domain. |

## Terms and idea explained

- **Remote table:** a table that loads its rows in blocks while the user scrolls.
- **Adapter:** a package that carries out the requests of such a table.

Example: Ada opens 200,000 orders in an SQLite file. Her application names six columns. She sorts by amount and searches for
"Bonn"; each block comes from the file in the right order.

## Status

| Step | State | Deviation |
|---|---|---|
| Packages and their tests | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want an adapter | Name the columns, run the package on a thread of their own and pass on its answers. |
| Services for the HTTP package | Answer the described JSON requests. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Text of a user never becomes a statement. | `HAD-004` |
| SQLite gives the same rows in the same order as a table in memory. | `HAD-002` |
| Passwords stand in no message. | `HAD-010`, `HAD-023` |
| Edits are written together or not at all. | `HAD-007` |

## The contract in prose

Both packages have the same two calls. Reading takes a request of a remote table and gives its rows and their total number.
Writing takes the changes of a user. Both wait for their source, so the application calls them on a thread of its own.

For SQLite the application opens the file, names the table, its key and the columns with their kinds. Values travel apart
from the statements. A cell that changed since the user saw it is reported as a conflict, and nothing is written.

For HTTP the application brings the client with its certificates, proxies and passwords, and names one address. The service
gets the columns, the first row, the number of rows, the order, the filters and the search, and answers with rows. Answers
have a limit of time and size.
