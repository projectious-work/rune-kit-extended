# A version history that stays quick with prepared texts

## In short

A version with prepared texts from a stranger can no longer freeze the window. The history shows only the beginning of such texts.

## What changes

| Topic | Before | After |
|---|---|---|
| Slow texts in versions and fields | Drawn, however long it takes | Shown up to their beginning |
| Whole texts with far more marks on their letters than nearly every language has | Compared and drawn, however long it takes | Not compared; the application gets an error |

## What it looks like

As before:

![A document compared line by line](design/text.png)

![A record compared field by field](design/record.png)

![How a version is restored](diagrams/restore.toml)

## What you decide

| Point | What it means |
|---|---|
| The end of such a text is not visible | The history still says correctly whether two versions differ. Everyday text is shortened too where much of it is in view at once in a script with many marks: a text of 5,000 characters in Burmese, Khmer or Tibetan, or about half of 60 long fields in Burmese. |

## Terms and idea explained

- **Version:** a state of a document or record that the application kept, with the time it was made.
- **Present version:** the state in use now. Every comparison is with it.

## Status

| Step | State | Deviation |
|---|---|---|
| Limits and their tests | done | They are built before this contract, because the test found the gap late |
| Entry in the changelog | done | None |
| Security test of the release | done | Passed on 2026-12-30 on the code that is on `main` |

## What you or others have to do

| Who | What to do |
|---|---|
| All applications | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Showing prepared texts cannot stop the window. The application can compare large texts in a thread of its own. | `VHI-023`, `VHI-062`, `VHI-063` |
| "No difference" is still said only if both versions are the same to the last character. | `VHI-020` |
| Nothing is restored without a question. | `VHI-040` |

## The contract in prose

The application hands over a list of versions in its own order. Each has a time in the words of the application and, if wanted, an
author and a note; one is marked as the present version. Pressing a version, or moving to it with the arrow keys, chooses it. The
history reports the choice with a number; the application gets the content, compares it and answers with that number. If the user has
moved on, the old request is called off, and a late answer changes nothing.

Texts are compared by line, and within changed lines by word, in one column or side by side. Lines that are alike are folded until the
user asks for them. If only the characters at the ends of the lines differ, the history says so instead of showing nothing. Texts above
8 MiB are refused; the application can set another limit. Large texts can be compared away from the thread that draws.

Records are compared by the identities of their fields. Each field is alike, changed, only in the earlier or only in the present
version. The values are shown as the application writes them.

Restoring asks first. After the answer the history reports the version and waits; the application keeps the present version, restores
the other one and says that it is done, or why not. The history shows either. The application can switch restoring off.

Nothing is stored or sent, and no content appears in debug output.

New is that texts which take far more work to draw than their length suggests are shown only up to their beginning, with an
ellipsis. The comparison itself still uses the whole texts.
