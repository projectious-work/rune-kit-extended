# Editing appointments in the calendar

## In short

Users press the second button on an appointment and change it: its time, its category, its reminder, whether it is private, and
which dates of a repeated one they mean. A form holds the rest. It works close to the calendar of Microsoft Outlook.

## What changes

| Topic | Before | After |
|---|---|---|
| The second button of the mouse | Nothing | A menu for an appointment and one for a free time |
| Title, place, guests, notes | Set by the application only | A form in the calendar |
| Repeated appointments | A switch beside the calendar | The calendar asks: this date, the following ones, or all |
| Copying and deleting | Not possible | By menu and by the usual keys |
| Free, busy, away | Not known | Shown by the ground, the line and words |

Version 2 adds that the form shows only the beginning of a text that takes too long, and keeps the text as it is.

## What it looks like

![The menu of an appointment](design/menu.png)

![The form of an appointment](design/form.png)

![The menu on a phone](design/menu-phone.png)

## What you decide

| Point | What it means |
|---|---|
| The application takes each edit over | It can refuse one with a reason that the user reads. |
| No invitation is sent | The application gets the guests and answers and sends the mail itself. |
| No reminder pops up by itself | The application asks which reminders are due and shows them its own way. |
| One category for an appointment | Outlook allows several; here the category is the color. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| Nothing changes without the application. | `APE-009` |
| A change of a repeated appointment never reaches dates that the user did not name. | `APE-004`, `APE-011`, `APE-012` |
| Typed words are not lost by a press beside the form. | `APE-027` |
| Very long texts of others neither stop the calendar nor get lost. | `APE-029` |

## The contract in prose

The application gives a schedule and a place for menus and forms. The user opens the menu of an appointment or of a free time and
chooses what to do. For an appointment that repeats, the calendar asks which dates are meant.

The form has title, place, times, repetition, how the time is shown, reminder, category, guests and notes. If something is missing
or does not fit, the form stays open and says what. Saving reports one edit with all of it.

The application makes the new schedule from the edit with one call and gives it back to the calendar. If it cannot, it says why, and
the calendar shows the reason. The application also sends invitations and shows reminders, because only it knows the mail and the
clock.
