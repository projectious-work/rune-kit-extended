# lit-scenes: requirements (feature, v1)

Normative, *EARS* style. IDs `LSC-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Without light of its own

- **LSC-001** A scene without `Lighting`, materials, colors at corners and sprites SHALL look as `scene-views@v1` says.
- **LSC-002** An object with a material in a scene without `Lighting` SHALL show the pictures of its color and the light
  of `scene-views@v1`.

## Surfaces

- **LSC-010** The color of a surface SHALL be the color of the object times the color at the corner times the color of
  the material times its picture. A body that is mirrored by its scale, or by most of its
  joints, SHALL be lit as any other.
- **LSC-011** A mesh with a picture SHALL show the pixel of the picture that its corners name, with the origin at the
  upper left as in glTF. A picture SHALL repeat beyond its edge.
- **LSC-012** Pictures SHALL be drawn from smaller copies at a distance, so that they do not flicker.
- **LSC-013** A rough surface SHALL spread the highlight of a lamp, a smooth one SHALL keep it small. A metal SHALL
  color what it mirrors and SHALL have no color of its own in the shade.
- **LSC-014** A surface with a picture of directions SHALL be lit by them. A mesh SHALL need no further data for it.
- **LSC-015** A surface that glows SHALL have its glow without any light. It SHALL NOT light other objects.
- **LSC-016** WHERE a material has a cut-out, pixels below its opacity SHALL be neither drawn nor cast a shadow.

## Light

- **LSC-020** The sun SHALL light all surfaces that face it alike. A lamp SHALL light with the square of the distance
  less, and not at all beyond its reach. A spot SHALL light only within its angle.
- **LSC-021** Light SHALL be added as light and shown as sRGB. A white surface that the sun with the strength 1 meets
  straight on SHALL be shown at least as bright as sRGB 0.85.
- **LSC-022** A scene SHALL show `MAX_LAMPS` lamps at once. A surface SHALL be computed only with the lamps that can reach
  its part of the view.
- **LSC-023** WHERE the lighting shows the sky, the background SHALL be a run from the color of the ground to that of the
  sky. WHERE it has haze, objects SHALL fade into that background with their distance.

## Shadows

- **LSC-030** WHEN the sun casts shadows, a surface SHALL get no sun where another object lies between both, also if that
  object stands outside of the view.
- **LSC-031** Shadows of the sun SHALL be finer near the camera than far away. Their edges SHALL stand still while the
  camera only moves or turns.
- **LSC-032** Spots and lamps SHALL cast shadows within `MAX_SHADOW_FACES`; a spot takes one and a lamp six. Lamps beyond
  that SHALL light without shadows, in the order of the lamps.
- **LSC-033** A lit surface SHALL NOT show a pattern of its own shadow, and a shadow SHALL start at the foot of an object.
- **LSC-034** What the section cuts away, see-through objects, clouds of points and sprites SHALL cast no shadow.
- **LSC-035** A shadow SHALL be computed anew only if the scene or what it covers changed.

## Sprites

- **LSC-040** Sprites SHALL face the camera, be hidden by bodies and hide none. They SHALL be mixed from back to front, or
  added where they glow.
- **LSC-041** People SHALL NOT be able to choose sprites, and the list SHALL NOT name them.

## Limits

- **LSC-050** Numbers that are not finite, strengths below zero, pictures that do not fit and more lamps or sprites than
  allowed SHALL be refused with a typed error, and the scene SHALL stay as it was.
- **LSC-051** A picture that is larger than the GPU allows SHALL be drawn smaller.
- **LSC-052** Scenes SHALL draw on a GPU without compute shaders and without storage buffers.

## Quality

- **Performance efficiency (time behaviour):** on the reference desktop 95 of 100 frames need at most 16.7 ms of the
  application and at most 16.7 ms of the GPU for 10,000 textured objects with sun, shadows and 64 lamps.
  This is a goal; its proof is the measuring on the Mac, which is still to come.
- **Performance efficiency (resource utilization):** 0 paintings while nothing changes (`SCV-003`).

## Security and data

Pictures and numbers can come from untrusted files. *Denial of service:* `LSC-050` and `LSC-051` bound lamps, sprites and
pictures; the sizes of shadows are constants. Errors name no content of pictures. No secrets, no network, no files.
