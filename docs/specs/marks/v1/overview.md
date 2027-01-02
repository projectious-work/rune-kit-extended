# marks: overview (feature, v1)

Non-normative. Requirements (`MRK-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

An application shows documents, tables, pictures, charts and drawings with the views of this library. Its users comment on all of them in
the same way, and the comments stay where they belong (F-159).

## Scope and non-goals

1. **One layer:** `MarkLayer` goes around any element. It has the tools, draws the marks and shows their comments.
2. **Five kinds:** point, circle, underline, highlight, frame with a label.
3. **Base level:** every element can be marked by its key, and the words of every text, without any help of the view.
4. **Exact places:** a view tells its parts with `MarkMap`: pages with their words, cells, nodes, values, areas of a picture.
5. **Format:** `write_marks` and `read_marks`, version 1.

**Non-goals:** storing marks, files and rights, which belong to the application; signatures themselves; drawing by hand, which
`image-editing` and `canvas` have; changing the text that is marked.

## Success criteria

- A user marks words, a picture and a table row on one page with one tool each, and with the keys alone.
- After new rows, another width and another zoom, each mark is on the same thing.

## Assumptions and dependencies

- Rune tells where each element of a window is and which letter is at a point.
- The conversations come from `comments@v1`.
- What scrolls has elements with keys, as lists in Rune need them anyway.

## Decisions and alternatives

- **The layer reads the window instead of each view drawing marks.** So it works on views that know nothing of it, and on those of the
  application. The alternative, marks in each view, would need about ninety views to change.
- **Words are found by asking for points.** Rune says which byte is at a point, also in texts with several styles, centered or broken into
  lines. The alternative, laying the text out a second time, is wrong as soon as one word is bold.
- **Shares of a box, not points.** A place in a picture is stored in shares of it, so it is right at every size.
- **Words with what stands around them.** They are found again after changes before them. The same words elsewhere win only if the text
  around them is more alike.
- **One comment list for all.** It is that of the editors and of the canvas, with other words for a few texts.
- **The mark is drawn when the application has answered.** So nothing shows that is not stored.

## Risks

| Risk | Level | Response |
|---|---|---|
| A view without keys scrolls its content, and marks stand still until the next change | medium | The documentation says so; the views of this library have keys |
| A page with very many elements takes long | medium | Limits for elements, texts and marks; nothing runs without marks or a tool |
| Two things have the same key | low | Such keys do not count, and the way from the next key names the thing |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Trial on real phones | the owner | before the release of v1.1.0 |

## Release and rollback

Additive, in a feature of its own. It is taken back by a release without it; stored marks stay readable as JSON.
