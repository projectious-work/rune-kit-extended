# guided-tours: requirements (feature, v1)

Normative, *EARS* style. IDs `GDT-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`. **Target** means the
element whose key a step names. **Card** means the box with the words of a step.

## Tour

- **GDT-001** A tour SHALL be a list of steps, each with a title, words and, where it points at something, a target. The host SHALL be able
  to start it, to show any step and to end it; this SHALL be reported by no event.
- **GDT-002** While a step shows, everything but its target SHALL be darkened, and the card SHALL stand beside the target, on the side that the
  step names if there is room, else on another side. If no side has room, then it SHALL stand over the target. Light and card SHALL follow a target that moves or changes its size.
- **GDT-003** If a step has no target, or the target is not there, then the card SHALL stand in the middle of the window.
- **GDT-004** When the user goes to a step, a target that is out of sight SHALL be scrolled into sight. For a
  step that the host shows, the host scrolls.
- **GDT-005** The card SHALL say which step of how many it is, and lead on, back and out of the tour. The last step SHALL offer to finish
  in place of going on. Card and buttons SHALL be inside the window however large the target is and however long the words are; words that
  do not fit SHALL scroll, also with *Page Up* and *Page Down*.
- **GDT-006** While a tour runs, nothing behind it SHALL be used by pointer, keyboard or assistive technology. *Escape* SHALL leave the tour. A
  press beside the card SHALL change nothing.
- **GDT-007** Each step that the user goes to, finishing and leaving SHALL be reported once.
- **GDT-008** When a tour starts, the focus SHALL be on the button that leads on and SHALL stay there from step to step; the words of each
  further step SHALL be announced. If the button that the user pressed is gone, then the focus SHALL be on the one that leads on. After the tour the focus SHALL be where it was before.

## Quick start

- **GDT-009** A quick start SHALL show its tasks in the order of the host, each with whether it is done, and how many are done. An open task
  SHALL have a button; the first open one SHALL stand out by more than a color.
- **GDT-010** Beginning a task and hiding the list SHALL be reported once. Only the host SHALL mark a task as done.
- **GDT-011** When all tasks are done, the quick start SHALL say so.

## Access and appearance

- **GDT-012** Where the `Kit` has touch sizes, every control SHALL be at least 44 points high and wide. In a window of 360 points nothing
  SHALL stand outside it (`RKE-092`).
- **GDT-013** Movement from step to step SHALL follow `purposeful-motion`. Texts SHALL come from `TourMessages`, distances and colors from
  the design layer.

## Quality

- **Interaction capability (user assistance):** a user can leave a tour at every step with one key or one press (`GDT-005`, `GDT-006`).
- **Reliability (fault tolerance):** a step for an element that was renamed still shows its words (`GDT-003`).

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** none; steps and tasks are texts of the host, shown as text and never read as markup.

**Data and class:** which step shows and which tasks are done; class set by the host. **Retention and deletion:** the library stores nothing.
**Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
