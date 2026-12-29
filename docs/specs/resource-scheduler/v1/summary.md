# Rooms and people booked by the hour, without overlaps

## In short

Planners see who and what is taken at which hour, move bookings to a free time or to another room or person, and cannot book
the same one twice. It works with pointer, finger, keyboard and screen reader.

## What changes

| Topic | Before | After |
|---|---|---|
| Bookings by the hour | The resources view shows work by day | Each room and person has a row with the hours |
| Two bookings at once | Not to be seen | Marked, and a new one is refused |
| Another room or person | Not possible | By a drag to another row, or by keys and buttons |

## What it looks like

![Rooms and people of a day](design/bookings-day.png)

![A time that is taken](design/refused.png)

![The same on a phone](design/bookings-phone.png)

## What you decide

| Point | What it means |
|---|---|
| A taken time is refused at once | The application is not asked. It still decides about every free one. |
| Overlaps that are there are shown | An application may load bookings that overlap; they are marked, not hidden or repaired. |
| Outside the working hours is allowed | Those hours are grey, but a booking there is not refused; the application can refuse it. |
| All of a booking must be free | A meeting with a room and two people moves only where all three are free. |

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| No proposal overlaps another booking that the view knows. | `RSC-021`, `RSC-022` |
| Thousands of rooms do not slow the view down. | `RSC-012` |
| Everything that a drag does can be done with keys and buttons. | `RSC-023` |

## The contract in prose

The application gives the bookings, the rooms and people in their order, and a time zone. The view shows a day hour by hour, or
a week. Each room or person has a row; its name stays while the hours scroll.

A booking may need several of them and then stands in each of their rows. Bookings that overlap share the height of the row, and
the row says how many they are.

A drag moves a booking in time and to another row. If the new time is taken, nothing is changed and a line says by what. By
keys the booking stays in the hand, so that the user can go on to a free time.

The view changes nothing itself. It sends one proposal, and the application accepts or refuses it. Others may have booked
meanwhile, so the application checks again before it stores.
