# The document viewer

This page shows a **Markdown document** as an application can receive it from anyone. Use the contents on the left, or
search for *muller*: the search finds Müller as well.

## Links

The viewer opens nothing by itself. It reports each link, and the application decides:

- [an address](https://example.com/guide)
- [a file beside this document](guide.md)
- [a place in this document](#tables)

These targets are not allowed, so they are plain text: [a script](javascript:alert), [a local file](file:///etc/passwd).

## Images

![A picture that the application did not load](https://example.com/picture.png)

An image could tell its owner who reads the document. The viewer therefore asks the application first and shows the
description until then.

## Tables

| City | Customer | Amount |
|---|---|---:|
| Bonn | Müller GmbH | 7.10 |
| Ulm | Nordwind | 12.50 |

## Code

```rust
let sum = Decimal::parse("0.1")?.checked_add(Decimal::parse("0.20")?)?;
assert_eq!(sum.to_string(), "0.30");
```

### Raw HTML

<b>HTML</b> stays text, so that a reader sees what the document contains.

## Lists and quotes

1. First
2. Second
   - with a part
   - and another

> A quote from Müller.
