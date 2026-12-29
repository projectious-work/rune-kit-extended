# The whole library in German

## In short

Everything that the library itself writes on the screen now exists in German. One call turns a whole application to
German texts, numbers and dates.

## What changes

| Topic | Before | After |
|---|---|---|
| Texts of the library | English; each application translated them itself | English and German |
| Numbers and dates | Set one by one | Set with the language: 1.234,50 and 29.12.2026 |

## What it looks like

![A form in German](design/german.png)

## What you decide

| Point | What it means |
|---|---|
| Form of address | The texts say "Sie", for example "Geben Sie eine Zahl ein". |
| Single texts | An application can replace any of them. |
| Other languages | Not part of it; the same way is open for them. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| No text of the library is forgotten. | `GER-001`, `GER-003` |
| Numbers and names stand at the right place in each text. | `GER-002` |
| Every component takes the German texts. | `GER-010` |

## The contract in prose

The library has about 700 texts of its own, such as "Weiter" or "Geben Sie eine Zahl ein". Each has a German one. If a
new text has none, the library no longer compiles, so that none can be forgotten.

One call gives a kit with all German texts, with a comma in numbers, a point between thousands, and dates such as
29.12.2026. Applications that use the kit need to change nothing else. They can replace single texts afterwards.

Some words come from Rune, the base of the library, for example in the menu of a text field. Rune keeps them for the
whole program; the library offers their German names, too. One word of Rune cannot be replaced from outside: the name
that screen readers give to the grip between two docked areas.
