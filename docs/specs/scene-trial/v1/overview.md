# scene-trial: overview (feature, v1)

Non-normative. Requirements (`SCT-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Measurements on the reference desktop and in a browser show whether 2D and 3D scenes are drawn fast enough through Rune's compositor (roadmap F-58).

## Scope and non-goals

The page Trial of the example `scene-gallery`, the script `scripts/scene-gallery.sh`, the rule for the verdict and the place of the results.

**Non-goals:** a benchmark that runs by itself, comparisons with other libraries, figures from software drawing.

## Success criteria

- Results of the Mac and of one browser lie in this repository, with a verdict for each scene.

## Assumptions and dependencies

- ADR-0008 asks for this trial before the specification of the scene package; `scene-views`, `scene-tools`, `charts-3d` and `digital-twin` stay drafts until then.
- Rune reports the time of frames, and of the graphics card where the system allows it.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| A page in the example | a program of its own | it measures what users see, with Rune's frame around it |
| 95 of 100 frames | the average | single slow frames are what people notice |
| The user copies the text | sending it | the library opens no connection |

## Risks

| Risk | Level | Response |
|---|---|---|
| Another program disturbs the measurement | medium | the page asks to leave the computer alone; a repetition shows it |
| Only one kind of graphics card is measured | medium | the text names the system; more results can be added |

## Open points

| Point | Who decides | By when |
|---|---|---|
| The results on the Mac and in a browser | The owner of the library | Before the specification is frozen |

## Release and rollback

The trial is part of an example and of no interface. It can be removed without effect.
