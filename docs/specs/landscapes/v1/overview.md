# landscapes: overview (feature, v1)

Non-normative. Requirements (`LND-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users walk and fly through a landscape that looks real, and see how fast the engine draws it on their computer (F-167).

## Scope and non-goals

The module `land` of `rune-kit-extended-scene`: ground of 4,096 by 4,096 metres with hills beyond it, a lake with a river,
up to 12 million trees, smaller plants, grass, sky, clouds and light; and the page Forest of `scene-gallery` with a
measurement.

**Non-goals:** landscapes of one's own from files, seasons, rain and snow, animals, trees that fall, bodies that hit
trees, an editor.

## Success criteria

- People who see the page take it for a landscape and not for a drawing.
- The measurement tells for each place how many frames per second a computer draws.

## Assumptions and dependencies

- It stands on `scene-speed@v1` (F-161) and `lit-scenes@v1` (F-156), which are drafts.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| All forms are made by the package | scanned plants | no license of others, no download, a few kilobytes |
| Applications can give scans of ground, stone and bark | scans inside the package | real detail where somebody wants it; the package stays small |
| The page Forest loads free scans (CC0) from Poly Haven | pictures of its own only | Bernhard's choice on 2027-01-02: stones and bark looked flat |
| A renderer of its own behind the scene | trees as objects of the scene | ten million objects need another order: squares, pictures, one light for all |
| Surfaces are stored first and lit afterwards | light while drawing | a pixel that many leaves cover is lit once |
| The processor sorts out squares | the graphics card sorts out trees | no compute shaders, which not every browser has |
| Distant wood is a cover with the colors of trees | pictures of all trees up to the horizon | the number of trees in the view stays below an upper limit |

## Risks

| Risk | Level | Response |
|---|---|---|
| It is too slow on small graphics cards | medium | three grades of detail; fewer pixels than show |
| Much memory for the most trees | low | 8 bytes for each tree |
| Objects and the landscape cast no shadows on each other | low | named in the summary; a later version |

## Open points

| Point | Who decides | By when |
|---|---|---|
| How fast is it on the reference desktop, and which figures become a promise? | Bernhard, by the page Forest on the Mac | Before the contract is frozen |

## Release and rollback

Additions to a package that is not released yet. They are taken back by a release without them.
