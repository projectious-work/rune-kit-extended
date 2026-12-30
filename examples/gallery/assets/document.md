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

## Formulas

The mean of $n$ amounts is $\bar{x} = \frac{1}{n} \sum_{i=1}^{n} x_i$. An amount such as $5 stays text. How far the amounts
lie from their mean, says the standard deviation:

$$
s = \sqrt{\frac{1}{n-1} \sum_{i=1}^{n} \left(x_i - \bar{x}\right)^2}
$$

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

## Report

The application enables two kinds of data blocks. Each is checked completely before anything is drawn.

```rune-chart
{"schema": "rune-kit-extended/chart", "version": 1, "title": "Orders per month",
 "x": {"title": "Month", "kind": "categories", "categories": ["Jan", "Feb", "Mar", "Apr", "May", "Jun"]},
 "y": {"title": "Orders", "kind": "linear"},
 "series": [
   {"id": "north", "title": "North", "mark": "line", "values": [42, 48, 45, 61, 66, 72]},
   {"id": "south", "title": "South", "mark": "line", "values": [30, 33, null, 41, 39, 52]}
 ]}
```

```rune-plan
{"schema": "rune-kit-extended/plan", "version": 1, "title": "Rollout plan",
 "tasks": [
   {"id": "prepare", "title": "Preparation", "group": true},
   {"id": "design", "title": "Design", "parent": "prepare", "start": "2026-03-02", "end": "2026-03-16", "progress": 1},
   {"id": "build", "title": "Build", "parent": "prepare", "start": "2026-03-16", "end": "2026-04-13", "progress": 0.4},
   {"id": "live", "title": "Go live", "milestone": "2026-04-20"}
 ],
 "dependencies": [
   {"id": "d1", "from": "design", "to": "build"},
   {"id": "d2", "from": "build", "to": "live"}
 ]}
```

A block that does not match its schema shows why, with its source:

```rune-chart
{"schema": "rune-kit-extended/chart", "version": 1, "title": "Broken",
 "x": {"kind": "linear"}, "y": {"kind": "linear"},
 "series": [{"id": "a", "title": "A", "mark": "line", "points": [[1, 2], [2, 3]]}],
 "url": "https://example.com/data.json"}
```

The text goes on after it.
