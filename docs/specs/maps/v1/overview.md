# maps: overview (feature, v1)

Non-normative. Requirements (`MAP-NNN`) are in `requirements.md`; names and limits in `interfaces.toml`.

## Goal

Users see values where they belong on the earth, also without a network connection (roadmap F-30, `RKE-107`).

## Scope and non-goals

1. **Model** (`model.map`): the countries of the earth, own regions from code or GeoJSON, values of regions, places and connections;
   projections, classes and the camera as plain functions.
2. **View** (`view.map`): `MapView` with zoom, legend, readout and table; drawing in `view.render`.

**Non-goals:** streets, satellite pictures and map tiles; search for addresses; routes; time zones; drawing or editing
regions; several maps of values above each other.

## Success criteria

- A reader finds a country, reads its value and compares it with another one by keyboard alone.
- The program shows the world without any network access; no function of the library asks for one.
- Moving and zooming the world map redraws in one frame; also in a browser that draws without a graphics card.
- No text or shape that a host passes on from others stops the window for a second.

## Assumptions and dependencies

- The Cargo feature `maps` is on. It brings `charts-core`, whose toolbar, readout and table the map shares, and `serde_json`
  for GeoJSON.
- The view of the maps uses parts of the view of the charts; the architecture lists that dependency.

## Decisions and alternatives

- **Natural Earth at 1:50,000,000.** It is in the public domain, so hosts owe no notice, and takes 60 kB in the program. The scale 1:110,000,000
  lacks small states; 1:10,000,000 takes ten times the room. Data of OpenStreetMap were rejected, because their license puts
  conditions on hosts.
- **Two projections.** The whole earth in Equal Earth, a part of it in Lambert's azimuthal projection around its middle. Both keep areas,
  which matters where color stands for a value. Mercator was rejected, because it makes the north look far too large.
- **Classes, not a gradient.** A reader can match five colors with a legend, not fifty shades.
- **Selection is the current item.** What the keyboard is on and what is selected are the same, so there is one mark on the map.
- **Own texts and tokens.** `MapMessages` and `MapTokens` are types of their own, so that no host that lists every text has to change.

Approving this version settles these questions as written:

| Question | Decision |
|---|---|
| Whose borders? | Those of the source: who controls a place, not who claims it. A host that has to show others passes its own regions |
| What does the wheel do? | It scrolls the page, until the map has the focus or a modifier key is held |
| What does one finger do? | It scrolls the page or moves the map sideways, as in a chart; two fingers move and zoom. A host whose map fills the window lets one finger move it in every direction |
| Are very small countries visible? | As dots, until the user zooms in |
| Regions that a host has not named? | They are gray, take no selection and stand in no table |

## Risks

| Risk | Level | Response |
|---|---|---|
| Borders are disputed, and a host is blamed | medium | The documentation names source and rule; own regions replace the borders |
| Large countries draw more attention than small ones with the same value | medium | Projections keep areas, the table orders by value, and circles are there for amounts |
| Hostile shapes take long to fill | medium | Limits on points, crossings and pairs of edges (`MAP-005`), tested with six kinds of shapes |

## Open points

| Point | Who decides | By when |
|---|---|---|
| Trial with a real phone: whether one finger for the page and two for the map feel right | Bernhard | joint review before v1.0 |
| German texts for `MapMessages` | the package for German texts | joint review before v1.0 |

## Release and rollback

The feature is new and off unless it is turned on. It is taken back by a release without it; no stored data depend on it, except where a host keeps a
`MapViewport`.
