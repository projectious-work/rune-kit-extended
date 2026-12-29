# resource-scheduler: requirements (feature, v1)

Normative, *EARS* style. IDs `RSC-NNN` are unique in this slug and never reused. Names and keys are in
`interfaces.toml`, which prevails for them. The proposals, answers, locks and messages of `calendar-hours` (`CHR-030`,
`CHR-034`, `CHR-035`, `CHR-037`) hold here too.

## Conflicts

- **RSC-001** Two bookings of one resource SHALL conflict if they share time. Bookings that only touch SHALL not conflict. A
  booking of whole days SHALL take the days in the zone of the view.

## What is shown

- **RSC-010** Each resource SHALL have a row in the order of the host, with its name and detail. A booking SHALL stand at its time
  in the row of each resource that it uses.
- **RSC-011** While the view scrolls, the names and the hours SHALL stay in view.
- **RSC-012** The number of built elements SHALL depend on the rows in view and not on the number of resources.
- **RSC-013** Bookings of one resource that overlap SHALL stand below each other in its row, SHALL be marked by more than color,
  and the row SHALL say how many they are. Their names SHALL give what they overlap.
- **RSC-014** Hours at which a resource cannot be booked SHALL have another ground, and the name of the slot SHALL say so.
- **RSC-015** The keys of `keys.bookings` SHALL go through resources, times and bookings, and the view SHALL say each new place
  with its resource.
- **RSC-016** When the user presses Enter on a free slot, or presses a slot at which the cursor stands, the view SHALL report
  `Requested` with the resource and the time, if it may be edited.
- **RSC-017** Where nothing can be booked, the view SHALL say so.
- **RSC-018** The user SHALL change between a day and a week, page, and go to today, by buttons and by keys.

## Changing

- **RSC-020** A drag SHALL move a booking in time and to the row of another resource. The proposal SHALL name the old and the new
  resource; the other resources of the booking SHALL stay.
- **RSC-021** If the new time is taken, then the view SHALL give no proposal and SHALL say which resource is taken by what. After a
  drag the booking SHALL be where it was; after Enter the change SHALL go on.
- **RSC-022** A booking of several resources SHALL move only where all of them are free. It SHALL not go to the row of a resource
  that it uses already.
- **RSC-023** The keys and the buttons below the view SHALL do all that a drag does.
- **RSC-024** A finger SHALL drag only the chosen booking; elsewhere it SHALL scroll in both directions. With touch controls, every
  button SHALL be at least 44 by 44 points.
- **RSC-025** Without editing, and for a locked booking, nothing SHALL change.

## Texts

- **RSC-030** Every text SHALL come from `ScheduleMessages` or `Messages`, every color and distance from tokens.

## Quality

- **Functional suitability (correctness):** 0 proposals that overlap a known booking of the same resource (`RSC-021`, `RSC-022`).
- **Performance efficiency (capacity):** 3,000 resources with fewer than 4,000 built elements (`RSC-012`).
- **Interaction capability (accessibility):** 100 % of the changes can be made by keyboard (`RSC-023`).

## Security and data

The component holds the host's bookings in memory, changes none of them, reads no clock, and opens no file or network
connection. Names and titles are untrusted text: they are shown as text and never read as markup or commands. The check for
overlaps is a help for the user and no protection: the host checks again before it stores.
