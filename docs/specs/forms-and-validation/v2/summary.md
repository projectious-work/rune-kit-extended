# Dates, lists and longer texts in forms

## In short

Forms get three more kinds of field: a date with a calendar, a choice from a list that opens, and a text of several
lines. Everything else stays as it was.

## What changes

| Topic | Before | After |
|---|---|---|
| Date | Typed as 2026-12-29 | Typed in parts in the order of the country, or chosen in a calendar |
| Choice of many | Radio buttons, one below the other | A list that opens |
| Long text | One line | Several lines |

## What it looks like

![A form with the new fields](design/form.png)

## What you decide

| Point | What it means |
|---|---|
| How a date is stored | Always as year, month and day, whatever the user sees. |
| Half a date | It stays in the field and is named as an error; it is not deleted. |
| Enter in a longer text | It begins a new line. The form is sent with its button. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## What you or others have to do

| Who | What to do |
|---|---|
| Applications that handle every kind of field or every error themselves | Add the three kinds and the new error, or it no longer compiles. |
| All others | Nothing |

## Promises

| Promise | Kept by |
|---|---|
| No impossible day is ever submitted. | `FRM-050` |
| Nothing typed is lost. | `FRM-023`, `FRM-050` |
| Everything works by keyboard. | `FRM-034` |

## The contract in prose

A form shows its fields in order and checks them while the user fills it in, as before. An error appears only after
the user has left a field or tried to send the form.

**Date.** Year, month and day are three parts of one field, in the order and with the sign of the user's country. A
button opens a calendar. A date that is not complete, or a day that does not exist, is an error with its own text.

**List.** The options open below the field. Arrow keys and typing move in it. If the field is not required, the first
entry takes the choice back.

**Several lines.** The field grows with a scroll bar and takes line breaks.

An open list or calendar can stand above the whole window, so that nothing covers it.
