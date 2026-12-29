# Users learn an application step by step

## In short

Whoever opens an application for the first time needs to know where things are and what to do first. A tour lights up one part of the window
after the other and says in a few words what it is for. A list of first tasks shows what is left to do.

## What changes

| Topic | Before | After |
|---|---|---|
| Find out what a part is for | Read a manual | A card beside the part |
| Know what to do first | Not available | A list with buttons and progress |
| Leave the help | Not available | One key at every step |

## What it looks like

![A step of a tour](design/step.png)

![The first tasks](design/quick-start.png)

![A step on a phone](design/phone.png)

## What you decide

| Point | What it means |
|---|---|
| Nothing else works during a tour | Nobody changes something by accident. Leaving is always one press away. |
| The library never starts a tour | The application decides when, and remembers who has seen it. |

## Promises

| Promise | Kept by |
|---|---|
| Everything works with the keyboard alone and with a finger alone. | `GDT-008`, `GDT-012` |
| A tour never blocks the application, even if a part is missing. | `GDT-003`, `GDT-006` |

## The contract in prose

The application writes the steps: a title, one or two sentences, and the part of the window that they are about. When the tour starts, the
window gets dark except for that part, and a card beside it holds the words. The user goes on, back or leaves. If the part is further down,
the page scrolls to it. If it is missing, the card stands in the middle.

The list of first tasks shows what is done and what is open. The next task has the strongest button. The application hears which task the
user begins, and marks it when it is done. When everything is done, the list says so and can be hidden.
