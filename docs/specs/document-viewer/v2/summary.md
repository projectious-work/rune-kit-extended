# A limit for diagrams inside documents

## In short

Documents can contain diagrams that are written as text. Until now only the size of the whole document was limited. Now each diagram
has a limit of its own, so that a document from a stranger cannot keep the application busy with one huge diagram.

## What changes

| Topic | Before | After |
|---|---|---|
| Diagram in a document | Limited only by the size of the document | At most 262,144 bytes each, unless the application sets another limit |
| Document with a diagram that is too large | Drawn, however long it takes | Refused; the old document stays |
| Document with a paragraph that costs far too much work | Drawn, however long it takes | Refused; the old document stays |

## What it looks like

An application that sets its own limits now also names the limit for diagrams:

```rust
let limits = DocumentLimits {
    diagram_bytes: 65_536,
    ..DocumentLimits::default()
};
```

## What you decide

| Point | What it means |
|---|---|
| The whole document is refused | Not only the diagram, because the search would read the diagram anyway. |
| Applications that list every limit must add one line | Without it they no longer compile. Applications that use the defaults do nothing. |

## Status

| Step | State | Deviation |
|---|---|---|
| Check and its tests | done | None |
| Fixed limit for paragraphs | in progress | None |
| Entry in the changelog | done | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that list all limits of a document | Add the limit for diagrams, or use the default for the rest. Going back means removing the line. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| No diagram above the limit is drawn, also not inside a list or a quote. | `DOC-007` |
| A document that would stop the application is refused. | `DOC-008` |
| After a refusal the old document is still there. | `DOC-001` |
| Links are still only reported, and pictures still come only through the application. | `DOC-020`, `DOC-022` |

## The contract in prose

The viewer shows a document that the application supplies. Readers move by its outline, search it, copy from it and follow links.
Links are only reported to the application, pictures are requested only through it, and program code in the document is shown as
text. All of this stays as it was.

New is one check. If the application was built with diagrams, the viewer looks at every diagram in a new document before anything
is drawn, wherever it stands. If one is larger than the limit, the document is refused with an error that names the limit, and the
viewer keeps what it showed. Long blocks of other program code are not affected. If the application was built without diagrams, a
diagram is shown as text and is not checked.

The limit is 262,144 bytes and can be changed. Applications that list all limits by hand have to add this one.

A second check needs nothing from the application: a document with a paragraph whose layout costs far more work than its length
suggests is refused as well. This limit is fixed.
