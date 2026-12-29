# Manage files and folders

## In short

Users go through folders, choose files and rename, move or delete them. The application does each change and may refuse it.

## What changes

| Topic | Before | After |
|---|---|---|
| Files of an application | A list that each application builds | One file manager with path, rows and tiles |
| Moving | Only by drag, or not at all | By drag, and with two buttons for keyboard and touch |
| Deleting | Different everywhere | One question that names what goes |

## What it looks like

![The files of a project](design/rows.png)

![On a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| No access to the disk | The application gives the entries and does the changes, on a disk or on a server. |
| One folder at a time | There is no tree of folders beside the list yet. |
| No undo of its own | The application has to offer that, as the gallery does. |

## Terms explained

- **Entry:** a file or a folder.
- **Request:** what the user wants, with a number under which the application answers.

## What you or others have to do

| Who | What to do |
|---|---|
| Applications | Give the entries of the open folder, do each request and answer with the new entries or the reason. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| Nothing is deleted without a question. | `FLM-023` |
| A late answer never shows in another folder. | `FLM-020` |
| A name that hides its real ending is refused. | `FLM-010` |
| Everything works with the keyboard and with a finger. | `FLM-040`, `FLM-024` |

## The contract in prose

The application gives the entries of a folder: name, size, the time of the last change, and whether the user may change it.
The file manager sorts them, folders first, and lets the user choose one or several.

Opening a folder, making, renaming, moving and deleting are requests with a number. While the application works, no other
change can start. It answers with the entries that the folder holds now, or with a reason, which the user sees above the
list.

Entries move by drag onto a folder or onto the path. Without a drag, the user presses Move, opens another folder and presses
Move here.
