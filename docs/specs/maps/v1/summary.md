# Maps without a network

## In short

A map colors countries or own regions by value, shows places as circles and connections as lines. The borders of all countries are part
of the library, so it works without a network and without license conditions.

## What changes

| Topic | Before | After |
|---|---|---|
| Values by country | Only as bars or a table | On a map, with legend and table |
| Places and routes | Not available | Circles and lines, sized by value |
| Own regions, such as sales districts | Not available | Read from a GeoJSON text |

## What it looks like

![The world](design/world.png)

![A part with places and connections](design/europe.png)

![On a phone](design/narrow.png)

## What you decide

| Point | What it means |
|---|---|
| Borders | They show who controls a place, not who claims it. Applications with other rules bring their own borders. |
| Classes instead of a gradient | A value is read as "200 to 300" from the color; the exact one stands beside the selection and in the table. |
| Wheel and finger | The wheel scrolls the page until the map was clicked. One finger scrolls it, two move and zoom the map. |
| No streets | Streets, satellite pictures and routes are not part of it. |

## Terms and idea explained

- **Projection:** the way a round earth becomes a flat picture. Both kinds used here keep areas true.
- **GeoJSON:** a widespread text format for shapes on the earth.
- **Class:** a range of values with one color.

Example: Germany sold 420, France 310. Both are blue, Germany darker, and the legend says "400 and more" and "300 to 400".

## Status

| Step | State | Deviation |
|---|---|---|
| Component and its tests | done | None |
| Page in the gallery | done | None |
| Trial on the Mac, on a phone and in a browser | not started | None |

## Promises

| Promise | Kept by |
|---|---|
| No network, and no conditions on the map data. | `MAP-001` |
| Areas on the map and of circles are true. | `MAP-010`, `MAP-013` |
| Everything can be used by keyboard and read in a table. | `MAP-030`, `MAP-036` |
| Foreign data cannot stop the window. | `MAP-004`, `MAP-005` |

## The contract in prose

An application that wants maps switches on the feature `maps`.

**Data.** The application names a title, the regions and their values. The countries of the earth are built in and found by their usual
codes, with English and German names. Own regions come from code or from a GeoJSON text. Places have a longitude and a
latitude, connections join two places. Wrong data are refused with a reason, and the old map stays. At most 5,000 regions, 5,000 places
and 5,000 connections are accepted.

**Picture.** Values fall into up to nine classes, and a legend gives the range of each color. For changes above and below zero there are two
colors. Regions without a value are gray. Circles grow in area with their value, lines in width. Names stand only where they fit. Very
small countries are dots until the user zooms in.

**Use.** The user moves the map by dragging, zooms with buttons, keys, the wheel or two fingers, and selects by a press or with the arrow keys. The name and value of
the selection are shown and spoken. On a phone one finger still scrolls the page around the map.
A key replaces the map by a table with every value. Nothing is stored or sent.
