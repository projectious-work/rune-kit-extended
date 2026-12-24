# workbench-examples: overview (feature, v1)

Non-normative. Requirements (`WBX-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Developers can start from complete analytics, planning and document applications (roadmap F-21).

## Parts

1. **Examples only.** The gallery group *Workbenches* gets four pages: `Customers` (`linked-workbench@v1`,
   unchanged, page `workbench`), `Analytics`, `Project` and `Report`. No new library interface.
2. Each new workbench is one file, `examples/gallery/bench_<name>.rs`: state, made-up data, view and commands. An
   application copies the file and implements the two methods of its `Host` trait.
3. `examples/gallery/benches.rs` is the gallery's own glue: the three `Host` implementations and the command palette. A copy does not need it.

## Design notes

- **One filter in analytics:** the filter of the grid. A choice in a chart writes it. A chart leaves out the filter
  of its own column, so another value can be chosen there.
- **One history in planning:** the application's data are one value; each change keeps the value before it.
- **The report has no data of its own:** the Markdown is written anew from two numbers.

## Open questions for the owner

| No. | Question | Proposal until answered |
|---|---|---|
| X1 | Should *Clear filters* of analytics also clear the selection of the grid? | No: the grid has no way for a host to set its selection; *Escape* in the grid reduces it |
| X2 | Should the resource view itself move work between people? | Not in this version: it only reads (`planning-views@v1`); the example gives a task to a person with a control above it |
| X3 | Should the examples become their own `[[example]]` targets? | No: that changes `Cargo.toml`, which a frozen specification fixes |
