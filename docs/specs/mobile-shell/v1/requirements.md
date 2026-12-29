# mobile-shell: requirements (feature, v1)

Normative, *EARS* style. IDs `MOS-NNN` are unique in this slug and never reused. Names and values are in `interfaces.toml`, which
prevails for them. "Narrow" means less width than the first breakpoint of the design layer.

## Navigation

- **MOS-001** The frame SHALL stand in the whole area that its parent gives it. No text and no control of the bar or of the navigation SHALL
  stand under the edges that the system covers, on any of the four sides; their ground SHALL reach the edge.
- **MOS-002** While the frame is narrow, the navigation SHALL stand at the bottom with at most `room` places of the same width. Of more
  places, the first `room - 1` SHALL stand there, and the others in a sheet behind a button named by `more`.
- **MOS-003** While the frame is not narrow, all places SHALL stand in a column at the left side, which scrolls where it is too low.
- **MOS-004** Each place SHALL show its sign and its name; the current one SHALL be marked by more than its color and be announced as the current page.
  A place with new things SHALL show their number, above `most` as `most` with a plus, and say the exact number to a screen reader.
- **MOS-005** Pressing a place SHALL report `Selected` with its identity, also for the current one. The frame SHALL change no place by itself.
- **MOS-006** Where the host says that the page can be left, the bar SHALL begin with a button that reports `Back`.

## Keyboard and content

- **MOS-010** While the keyboard of the system is open, the navigation at the bottom SHALL be hidden and the content SHALL end above the keyboard. When it
  closes, the navigation SHALL come back.
- **MOS-011** The content SHALL scroll unless the host says that it fills the room; then it SHALL get exactly the room between bar and navigation.

## Loading again

- **MOS-020** Where the host allows it, content that a finger pulls down by at least `size.touch` and lets go SHALL report `Refresh` once.
  Pulling less, or going back up before letting go, SHALL report nothing. Before the finger lets go, a text SHALL say what will happen.
- **MOS-021** A button in the bar SHALL report the same. While the host loads, the frame SHALL say so, and neither pulling nor the button SHALL
  report again.

## For all

- **MOS-030** Texts SHALL come from `MobileMessages`, sizes and colors from the design layer. Every control SHALL be at least `size.touch`
  high and wide, usable by keyboard and named for a screen reader.

## Quality

- **Interaction capability (accessibility):** all controls at least 44 by 44 points; contrast as in the design layer.
- **Flexibility (adaptability):** widths from 320 to 1,400 points, upright and sideways, without text that is cut off by an edge.

## Security and data

**External surfaces and trust boundaries (*STRIDE*):** none; host and frame live in the same process, and the names of places are texts of the
host, which are only drawn. No threat of the six kinds applies.

**Data and class:** none. **Retention and deletion:** nothing is stored. **Secrets, authentication, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017` (no connections) and `SDC-018` (no cryptography).
