# scene-speed: overview (feature, v1)

Non-normative. Requirements (`SPD-NNN`) are in `requirements.md`; names in `interfaces.toml`.

## Goal

Users move through large scenes and plans without waiting, and the computer has time left for the rest of the
application (F-161).

## Scope and non-goals

The package `rune-kit-extended-scene`: what a 2D or 3D scene keeps between two pictures, what it leaves out because it does
not show, simpler forms of what is small, clouds of points, the search for the object under the pointer, and programs
that measure all of this and the pages of the gallery.

**Non-goals:** drawing that the graphics card controls by itself with compute shaders, hiding what lies behind other
bodies, simpler forms of meshes from files that the host did not give, and the layout and text of Rune.

## Success criteria

- While only the camera moves, the work of the processor does not grow with the number of objects that stay.
- A change of a few objects costs by their number and not by that of all.
- Pictures look as without these measures.

## Assumptions and dependencies

- `scene-views@v1`, `lit-scenes@v1` and `scene-light@v1` say what scenes look like.
- Every GPU that Rune reaches, also in a browser with WebGL 2: neither storage buffers nor compute shaders.

## Decisions and alternatives

| Choice | Rejected | Why |
|---|---|---|
| Objects stay on the graphics card in blocks of 64 neighbours; a picture chooses blocks | a list of each object that shows, for each picture | the choice costs less than 1/50, and ordinary buffers are enough |
| The graphics card gets ranges of one buffer | drawing that the card controls by itself | it needs compute shaders, which WebGL 2 does not have |
| 2D triangles stay in sheets of 256 objects, in the order from below to above | one sheet for everything | one change makes only one sheet anew |
| Lines around objects, the grid and a moved object come on top | they stay too | their width in points does not depend on the zoom |
| A ball of a cloud is a dome that faces the camera | a whole ball; a square whose corners are cut off | a third of the triangles; the card can still skip what is hidden |
| Surfaces leave out rows and columns | a general method for all meshes | it is exact about how far it is off |

## Risks

| Risk | Level | Response |
|---|---|---|
| A kept picture is out of date | medium | tests compare kept pictures with new ones after each kind of change (`SPD-001`, `SPD-002`) |
| A change of the form is visible | low | a form is used only where it is off by less than a quarter of a point (`SPD-010`) |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Are the figures of the section Quality met on the reference desktop? | Bernhard, by running `scripts/scene-gallery.sh speed` on the Mac | Before the pull request is merged |

The lead of the roadmap set this time on 2027-01-02, as for `lit-scenes@v1`. If a figure is not met, the code gets faster or
the contract a new version.

## Release and rollback

Additions to a package that is not released yet. They are taken back by a release without them.
