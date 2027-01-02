# moving-figures: requirements (feature, v1)

Normative, *EARS* style. IDs `MVF-NNN` are unique in this slug and never reused. Names are in
`interfaces.toml`, which prevails for them.

## Joints and poses

- **MVF-001** A rig SHALL hold joints, each after its parent. Another order, a missing parent and more than `MAX_RIG`
  joints SHALL be refused, and more than `MAX_JOINTS` for one mesh or `MAX_POSED` for one scene.
- **MVF-002** The corners of a mesh with a skin SHALL follow up to four joints by their weights. Weights SHALL be made
  to add up to 1.
- **MVF-003** A figure in the pose in which it was made SHALL look like its mesh.
- **MVF-004** Many objects SHALL be able to share one mesh, each with a posture of its own, and SHALL be drawn together.

## Motions

- **MVF-010** A clip SHALL give the pose at a time between its keys: in steps, along a line, or along a cubic curve as in
  glTF. Turns SHALL take the shorter way. Before the first and after the last key the nearest key SHALL count.
- **MVF-011** Two poses SHALL be mixable by a part from 0 to 1, for all joints or for a branch of them.
- **MVF-012** A player SHALL start, repeat and stop clips and SHALL go over from one to the other within a given time. The
  same calls SHALL give the same pose.
- **MVF-013** A posture SHALL also be made from places in the world, such as those of a `TreeFrame`.

## In the scene

- **MVF-020** The box around a figure, the choice by pointer, the shadow and the line around a chosen figure SHALL follow
  its posture.
- **MVF-021** A posture that does not fit to the skin of its mesh SHALL be refused.

## Files

- **MVF-030** `load_model` SHALL read from glTF 2.0 what `load` reads, and materials with their pictures, colors at corners,
  skins and animations of places, turns and sizes.
- **MVF-031** The host SHALL decode pictures. A picture that it does not give SHALL be left out and named.
- **MVF-032** What the package leaves out SHALL be named. The limits of `SCL-031` SHALL hold, with keys of animations and
  pixels of pictures counted.
- **MVF-033** A broken or malicious file SHALL end with a typed error or a result, never with a crash.

## Quality

- **Performance efficiency (time behaviour):** on the reference desktop 95 of 100 frames need at most 16.7 ms of the
  application and at most 16.7 ms of the GPU for 200 moving figures with 40 joints each.
  This is a goal; its proof is the measuring on the Mac, which is still to come.
- **Reliability (fault tolerance):** 0 crashes for each cut of a file and 5,000 changed files (`MVF-033`).

## Security and data

Files can come from strangers. *Denial of service:* `MVF-001` and `MVF-032` bound joints, keys, pixels and memory. Errors
name no content of a file. The package opens no files and no network; the host gives bytes.
