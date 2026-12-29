# Look at earlier versions and bring one back

## In short

Users see the earlier versions of a document or record, compare one with the present version and restore it. The application
keeps the versions; the library shows them, compares them and asks before anything is restored.

## What changes

| Topic | Before | After |
|---|---|---|
| Earlier states | Undo, until the application closes | A list of all versions that the application keeps, with time, author and note |
| What differs | Found by reading both | Marked by line and word in texts, by field in records |
| Going back | Built by each application | One button with a question; the application does it and answers |

## What it looks like

![A document compared line by line](design/text.png)

![A record compared field by field](design/record.png)

![How a version is restored](diagrams/restore.toml)

## What you decide

| Point | What it means |
|---|---|
| Texts are compared by line, and changed lines by word | Good for Markdown. A paragraph on one line shows its changed words. |
| Only with the present version | Two earlier versions cannot be compared with each other yet. |
| The application stores | The library cannot promise that the replaced version is kept; the question says so on behalf of the application, which has to do it. |
| Restoring needs a visible comparison | While a version is loading or its content is missing, its button does nothing. |
| No single parts are restored | A version comes back as a whole. |
| New texts | An application that lists every text of the library itself has to add the new ones, or it no longer compiles. |

## Terms and idea explained

- **Version:** a state of a document or record that the application kept, with the time it was made.
- **Present version:** the state in use now. Every comparison is with it.

Example: Ben changed the date of a delivery on Monday, and Ada changed it again today. Ada picks "Monday, 16:02", sees that only the
date and one sentence differ, and restores it. The version from this morning stays in the list.

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac and in a browser | not started | None |
| Security test of the release | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that want a history | Keep the versions, hand over the list, answer a choice with the comparison and a confirmed question by restoring. |
| Applications that list every text of the library | Add the new texts, or use the default for the rest. Going back means removing them. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Nothing is restored without a question. | `VHI-040` |
| "No difference" is said only if both versions are the same to the last character. | `VHI-020` |
| A late answer never shows under another version. | `VHI-031` |
| Color is never the only sign of a difference. | `VHI-052` |
| Everything works with the keyboard. | `VHI-034`, `VHI-053` |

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
