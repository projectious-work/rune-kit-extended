# image-editing: requirements (feature, v1)

Normative, *EARS* style. IDs `IME-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Edits

- **IME-001** The editor SHALL NOT change the image of the host. Edits SHALL be a value that the host can keep and hand back.
- **IME-002** The user SHALL be able to turn the image by quarters in both directions, to mirror it and to cut it, freely or
  in a fixed shape. At least 2 percent of each side SHALL stay.
- **IME-003** Marks SHALL keep their place on the image when it is turned, mirrored or cut.
- **IME-004** Pen, arrow, box, ellipse and cover SHALL be drawn in the chosen color, the first four with the chosen width.
- **IME-005** The new image SHALL hold no pixel that was cut away or covered, and nothing that would bring it back.

## Limits

- **IME-010** An image without pixels, of more than 64 million pixels or with bytes that do not fit its size SHALL be
  refused, and so SHALL more than 500 marks, more than 5,000 points of a line, and places that are not finite.
  WHEN a line drawn by hand has 5,000 points, it SHALL end there and stay. WHEN no further line or mark fits, the editor
  SHALL say so.

## Steps

- **IME-020** Each completed edit SHALL be one step for undo and redo. A drag that is called off SHALL change nothing.
- **IME-021** A new edit SHALL end the way forward.
- **IME-022** Marks SHALL be chosen on the image and in a list below it, moved, changed in size and removed.
- **IME-023** WHEN the user saves, the host SHALL get the edits; WHEN the user cancels, it SHALL be told. The editor SHALL
  store nothing.

## Look and use

- **IME-030** Distances, colors and type SHALL come from the design layer, texts from `ViewerMessages`. Everything SHALL fit
  into 360 points, handles SHALL have the least size for touch, and WHERE the `Kit` has touch sizes, every control SHALL be at
  least 44 points high and wide.
- **IME-031** Every tool SHALL work with the keyboard: Enter adds a mark in the middle, the arrow keys move a mark or the
  cut, with Shift they change its size, Delete removes a mark, Ctrl or Cmd with Z undoes.
- **IME-032** Colors and widths SHALL have names. The chosen mark SHALL be told in words in the list.

## Quality

- **Interaction capability (accessibility):** 0 actions need a drag (`IME-031`).
- **Security (confidentiality):** 0 pixels below a cover are in the new image (`IME-005`).

## Security and data

*Information disclosure:* a cover replaces pixels (`IME-005`). The kept original and the edits still hold what is covered;
the host must pass on the new image only. Data beside the pixels, such as the place where a photo was taken, never reach the
editor; the host decides whether it writes them again. *Denial of service:* `IME-010`.

**Data and class:** an image, possibly of people; class set by the host. It is held in memory only, and debug output holds
only its size. **Secrets, authentication, cryptography:** none.
