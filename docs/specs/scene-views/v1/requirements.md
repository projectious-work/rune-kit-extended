# scene-views: requirements (feature, v1)

Normative, *EARS* style. IDs `SCV-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Drawing

- **SCV-001** The views SHALL draw 2D and 3D scenes in light and dark on Rune's GPU device, inside a normal layout.
- **SCV-002** The triangles of a polygon SHALL fill exactly its area. A polygon that crosses itself SHALL be refused.
- **SCV-003** A scene SHALL be painted anew only if the scene, the camera, the size or the colors changed. The stage
  SHALL keep at most 64 scenes and drop those that showed longest ago.
- **SCV-004** Numbers that are not finite or larger than `MAX_NUMBER`, identities that occur twice, shapes without
  size and more objects than allowed SHALL be refused with a typed error, and the scene SHALL stay as it was.
- **SCV-005** A 2D scene SHALL also be drawn with Rune's CPU renderer.

## Cameras

- **SCV-010** Zooming in 2D SHALL keep the place under the pointer. Moving the view SHALL follow the pointer exactly.
- **SCV-020** Bodies SHALL show their outer side. A surface SHALL leave a hole where a height is missing.
- **SCV-021** A ray through a point of the view SHALL meet the place that shows there. A place behind the camera SHALL
  have no point. Showing everything SHALL show the whole box of the scene.
- **SCV-022** The grid SHALL never show through a body that stands before it.

## Choosing and moving

- **SCV-030** WHEN the user presses an object, it SHALL be chosen and reported with place and part. With Shift it
  SHALL be added or removed. Scenery SHALL NOT be chosen.
- **SCV-031** Dragging beyond a small distance SHALL move the look and choose nothing.
- **SCV-032** The list SHALL name every object that can be chosen, with its state. It SHALL be one stop of the Tab
  key; Up, Down, Home and End SHALL choose and stop at the ends.
- **SCV-033** Moving a movable object SHALL be a proposal. If the host does not change the object, it SHALL stand
  where it was.
- **SCV-034** With the focus in the scene, the arrow keys SHALL turn or move the look, plus and minus SHALL zoom, 0
  SHALL show everything, Enter SHALL open the chosen object, and Escape SHALL end the choice.
- **SCV-035** The wheel SHALL move the page until the scene has the focus or a modifier key is held.
- **SCV-036** A finger SHALL choose and turn; two fingers SHALL zoom. Objects SHALL be found within a larger distance
  than with a pointer.

## Where it cannot be drawn

- **SCV-040** IF Rune draws without a GPU, THEN a 3D view SHALL say so and SHALL show the list. While the GPU is being
  prepared, it SHALL say that.
- **SCV-041** IF the host did not install the stage, THEN the view SHALL say so and SHALL show the list.

## Look

- **SCV-042** Distances, type and controls SHALL come from the design layer, the colors of objects from `SceneTokens`.
  All texts SHALL come from `SceneMessages`, with a German set. Names SHALL NOT lie on each other.
- **SCV-050** `scene-gallery` SHALL show each view in light and dark and at a width of 390 points, with a stable key
  for each page.

## Quality

- **Performance efficiency (time behaviour):** 95 of 100 frames within 1.5 intervals of the screen for the scenes of `scene-trial`.
- **Interaction capability (accessibility):** 0 actions need a pointer (`SCV-032`, `SCV-034`).
- **Performance efficiency (resource utilization):** 0 paintings while nothing changes (`SCV-003`).

## Security and data

Scenes are data of the host; they stay in memory and on the graphics card and are not stored or sent. *Denial of service:* `SCV-004` bounds objects, corners, points and pictures. Names are drawn as plain text and do not appear in errors, only identities do. No secrets, no network, no files; unsafe code is forbidden.
