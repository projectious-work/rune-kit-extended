# Limits for a document as a whole

## In short

A document from a stranger can no longer stop the application by many slow paragraphs together or by an endless list. Before, only each
paragraph was checked alone. Such a document is refused, and the old one stays.

## What changes

| Topic | Before | After |
|---|---|---|
| Many slow paragraphs in one document | Each checked alone; together they stopped the window | Counted together; the document is refused |
| Very long documents | Only the size in bytes was limited | At most 500,000 lines, 400,000 signs of Markdown, 100,000 elements, and 40,000 elements in one list or quote. A plain list ends at about 20,000 items |
| One very long list or short document | Drawn, however long it takes | Refused from about a million English letters, or 150,000 letters of most other scripts. In a script with many vowel signs, such as Burmese or Tibetan, it can be from about 20,000 letters on. One paragraph alone can hold about half of that in English, and at least 5,000 characters in any script |
| Invisible characters in the target of a link | Some were refused | All known ones are refused; the link is shown as text |

## What it looks like

An application sees the refusal as the error it already knows:

```rust
let refused = state.set_source("- item\n".repeat(60_000), &DocumentLimits::default());
assert_eq!(refused, Err(ModelError::LimitExceeded { limit: "paragraph_effort" }));
```

## What you decide

| Point | What it means |
|---|---|
| Applications cannot change the new limits | They stand above everyday documents. A longer list or table has to be split or shown as a code block. |
| Scripts with many vowel signs have the lowest limit in diagrams | Labels in Hindi, Telugu or Tibetan, for example, are refused from about 5,000 to 8,000 letters in one diagram. |
| The densest allowed text can still stop scrolling briefly | A tighter limit would refuse everyday Burmese. |
| Long documents in a few languages are refused | Shan, Khün in the Tai Tham script, and Sanskrit with the accents of the Vedas have as many marks as the prepared documents. From a few thousand letters on, such a document has to be split. |
| The whole document is refused | Not only the part that is too much, as with the other limits. |

## Status

| Step | State | Deviation |
|---|---|---|
| Limits and their tests | done | They are built before this contract, because the test found the gap late |
| Entry in the changelog | done | None |
| Security test of the release | done | Passed on 2026-12-30 on the code that is on `main` |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that show very long lists from machines | Split them, or show them as a code block. Going back means doing nothing. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| A document that would stop the application for long is refused, also when only all its parts together would do so. | `DOC-008`, `DOC-009` |
| After a refusal the old document is still there. | `DOC-001` |
| A link with hidden characters in its target is never offered as a link. | `DOC-021` |

## The contract in prose

The viewer shows a document that the application supplies. Readers move by its outline, search it, copy from it and follow links.
Links are only reported to the application, and pictures are requested only through it. All of this stays as it was.

Before a new document is drawn, the viewer already checks its size, its nesting, each diagram and each paragraph. Now it also adds up:
the web addresses it has to look for, and all texts that are laid out at the same time, such as one long list or a short document. And
it counts lines, signs of Markdown and elements. An element is a paragraph, a heading, a list item, a picture, a code block or a table.

If something is too much, the document is refused with the same error as before, and the viewer keeps what it showed. The summary
below a chart in a document shows long and slow names only in part.

A link is offered only if its target has no hidden characters. Otherwise its text is shown without a link.
