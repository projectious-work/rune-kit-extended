# Use the gallery by command

## In short

Scripts, tests and agents can open every page of the gallery, press its buttons and fill its fields. This is for developers, not for users
of a finished application. The access is a socket, a door between two programs on the same computer.

An example: a script opens the page Forms, writes "Ada" into the field Name, presses "Place order" and takes a picture.

## What changes

| Topic | Before | After |
|---|---|---|
| Start of the gallery | No access for scripts | The option `--control` opens it |
| Names of controls | The export buttons had none | Every control has one of its own |
| New pages | Nobody checked the names | A test checks every page |
| Guide | None | One page for programs, browsers and agents |

## What it looks like

Nothing on the screen changes. This is a script at work:

```sh
cargo run --example gallery --all-features -- --control /tmp/gallery.sock
rune inspect --socket /tmp/gallery.sock action --revision 4 --key tile/forms click
```

## What you decide

| Point | What it means |
|---|---|
| A release build stays closed | Whoever has this access can also press "Approve". Users get an access with limits instead, `host-commands`. |

## Status

| Step | State | Deviation |
|---|---|---|
| Names, option and test | done | None |
| Guide | done | None |
| Trial on a Mac and on a phone | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Every control can be named. | `OUC-001` |
| Nothing is open unless somebody asks for it. | `OUC-010` |

## The contract in prose

Rune brings the access and its protection. The library gives each control a key, and the gallery hands the socket on. The examples of Rune
itself stay as they are.
