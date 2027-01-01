# free-cameras: requirements (feature, v1)

Normative, *EARS* style. IDs `FCM-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## The camera

- **FCM-001** A camera SHALL be able to stand at any place, look in any direction and lean to a side. Looking, pressing and
  names SHALL fit each other for every such camera (`SCV-021`).
- **FCM-002** Turning the head SHALL keep the place of the camera. Going SHALL keep its direction.
- **FCM-003** Numbers that are not finite SHALL leave the camera as it was. It SHALL stay within `MAX_NUMBER`.

## By hand

- **FCM-010** WHEN the tool Fly is chosen, dragging SHALL turn the head, and wheel and two fingers SHALL go ahead or back.
- **FCM-011** With the focus in the scene and the tool Fly, W, A, S, D and the arrow keys SHALL go, E and Q SHALL rise and
  sink, Alt with an arrow key SHALL turn the head, and Shift SHALL make the step larger. All other keys SHALL do what `SCV-034` says.
- **FCM-012** The view SHALL offer the tool Fly only if the host asks for it.
- **FCM-013** The host SHALL be able to switch off that people move the camera, so that it guides the camera alone. Choosing
  SHALL stay possible.

## By the host

- **FCM-020** A `Flight` SHALL go in a wished direction with a speed, and SHALL start and stop softly. A `Chase` SHALL
  follow a place and a direction softly from behind.
- **FCM-021** For the same wish, or the same even movement of what they follow, both SHALL end at the same place after the
  same time, whatever the number of steps, within 1 percent of the way.

## Quality

- **Interaction capability (accessibility):** 0 movements of the tool Fly need a pointer (`FCM-011`).

## Security and data

Only numbers of the host; `FCM-003` bounds them. No secrets, no network, no files.
