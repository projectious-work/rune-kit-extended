# workbench-examples: overview (feature, v2)

Non-normative. Requirements (`WBX-NNN`) are in `requirements.md`; names in `interfaces.toml`; changes from v1 in `CHANGES.md`.

## Goal

Developers can start from complete analytics, planning and document applications (F-21) in which everything can be edited (F-151).

## Scope and non-goals

1. **Examples only.** The gallery group *Workbenches* gets four pages: `Customers` (`linked-workbench@v1`,
   unchanged, page `workbench`), `Analytics`, `Project` and `Report`. No new library interface.
2. Each new workbench is one file, `examples/gallery/bench_<name>.rs`: state, made-up data, view and commands. An
   application copies the file and implements the two methods of its `Host` trait.
3. `examples/gallery/benches.rs` is the gallery's own glue: the three `Host` implementations and the command palette. A copy does not need it.

## Decisions and alternatives

- **One filter in analytics:** the filter of the grid. A choice in a chart writes it. A chart leaves out the filter
  of its own column, so another value can be chosen there.
- **One history in planning:** the plan is one value; each change keeps the plan before it, whichever panel asked for it.
- **The control that gives a task to a person stands above the panels,** because the panel of the people has its own buttons now.
- **One action clears:** *Clear filters* of analytics removes the filters, the search and the selection (was X1).
- **The report has no data of its own:** the Markdown is written anew from two numbers.

## Success criteria

- A user creates a task, gives it to someone and changes its share in the panel of the people, and takes all three back.
- Every panel shows a change in the frame after it was accepted.

## Assumptions and dependencies

- `gantt-editing@v3` and `planning-views@v3` propose the changes; the workbench applies them with `Plan::worked`.

## Risks

| Risk | Level | Response |
|---|---|---|
| Developers copy the example and forget to check changes | medium | The head comment says that the plan is checked with each change and where a host authorizes it |

## Open points

None. X2 of v1 is settled: the resource view itself changes work now. X3 is settled: the examples stay pages of the gallery.

**Non-goals:** the properties of several tasks at once, storing the plan.

## Release and rollback

Examples are no part of the library; a release without the change shows the pages as before.
