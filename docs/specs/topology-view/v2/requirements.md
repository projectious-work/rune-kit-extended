# topology-view: requirements (feature, v2)

Normative, *EARS* style. IDs `TPV-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`, which
prevails for them.

## Systems and groups

- **TPV-010** A group SHALL surround what belongs to it, and boxes that do not contain each other SHALL not overlap. A
  line SHALL pass beside the systems that it does not connect.
- **TPV-011** A group SHALL have the worst state of the systems in it and SHALL count the systems of each state. From
  worst to best the states are failed, warning, unknown and working.
- **TPV-012** WHERE a group is closed, it SHALL stand for the systems in it: connections SHALL lead to the group, and
  several between the same two boxes SHALL be one line with the worst state.
- **TPV-013** If an identity occurs twice, a group or an end is unknown, groups stand in themselves or in a system, or there are more
  parts than the limits, then the model SHALL refuse the topology with a code.
- **TPV-014** Every topology within the limits SHALL be arranged, whatever its shape.

## States

- **TPV-020** Each state SHALL be shown by a sign, a word and a color. The list SHALL name all problems, the worst
  first.
- **TPV-021** WHERE the user asks for problems only, the view SHALL show the systems and connections that do not work,
  with the groups around them, and SHALL say so if there are none.
- **TPV-022** A closed group SHALL show how many of its systems have each problem. The view SHALL report each
  change of the closed groups, also by the buttons for all of them.
- **TPV-025** WHEN the application gives a new report, the view SHALL keep the zoom, the place, the selection and what
  is closed.
- **TPV-027** WHEN a drawing that does not fit is first shown without a selection, the view SHALL start at the system
  with the worst problem, in a size that `NED-029` allows. The title of a group that is cut at its
  left or right edge SHALL stay in view.

## Use

- **TPV-023** The keyboard SHALL reach each system, group and connection, SHALL open and close groups with Space, and
  SHALL report with Enter that something is opened.
- **TPV-024** WHEN the user presses a system, a group or a line, the view SHALL select it and report that. Dragging
  SHALL only move the picture.
- **TPV-031** WHERE operators may change the topology, dragging and double presses follow `GRE-029` and `GRE-034`,
  and `TPV-024` SHALL hold for the rest.
- **TPV-026** The view SHALL show loading, empty and failed data as `NWL-027` says. In a window of 390 points the
  drawing SHALL keep room.

## Quality

- **Reliability (fault tolerance):** a refused report changes 0 states (`TPV-030`).
- **Interaction capability (accessibility):** 0 states are told by color alone (`TPV-020`).

- **TPV-030** A topology that the model refuses SHALL never reach the view; the one before SHALL stay.

## Security and data

Names of systems can tell an attacker how a site is built; the application decides who sees them. They are held in
memory only, drawn as plain text and never logged. *Denial of service:* systems, groups and connections have limits
(`TPV-013`), and every arrangement ends (`TPV-014`). The view starts, stops and queries no system. No secrets,
authentication or cryptography.
