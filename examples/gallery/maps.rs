//! The page `maps`: values of countries, places with connections, and own regions from GeoJSON, all
//! made up (`maps@v1`).

use std::collections::HashSet;

use rune::{El, Tx, col};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::map::{
    MapError, MapExtent, MapItem, MapLink, MapPlace, MapScale, MapShapes, MapSpec,
};
use rune_kit_extended::rune_kit::{Kit, SegmentedControl};
use rune_kit_extended::view::map::{MapEvent, MapState, MapView};

use super::patterns::{note, words};
use super::tabled::{
    First, Made, Read, Table, Tabled, Wrong, cells, name, named, names, numbers, quoted, short,
    typed, with,
};
use super::values::{Row, number};
use super::{Gallery, export, layout, space, tabled};

const HEIGHT: f32 = 480.0;

/// The maps of the page.
pub struct Maps {
    maps: [MapState; 3],
    /// What the user did last with each of the three.
    said: [String; 3],
    /// Which table of the second map is shown.
    part: usize,
}

/// The tables of the page. The second map has three.
pub static TABLES: [Table; 5] = [
    Table {
        id: "maps-world",
        first: |_| {
            let row = |(code, value): &(&str, f64)| cells![country(code), value];
            Some(First {
                columns: with(names("Country"), &["Change, %"]),
                rows: CHANGE.iter().map(row).collect(),
            })
        },
        draw: |g, _, rows| set(&mut own_mut(g).maps[0], world(rows)?),
    },
    Table {
        id: PARTS[0],
        first: |_| {
            let row = |(code, value): &(&str, Option<f64>)| cells![country(code), typed(*value)];
            Some(First {
                columns: with(names("Country"), &["Sales, k€"]),
                rows: SALES.iter().map(row).collect(),
            })
        },
        draw: draw_europe,
    },
    Table {
        id: PARTS[1],
        first: |_| {
            let rows: &[(&str, &[f64])] = &[
                ("Hamburg", &[10.0, 53.55, 5200.0]),
                ("Lyon", &[4.84, 45.76, 2100.0]),
                ("Madrid", &[-3.7, 40.42, 1400.0]),
                ("Warsaw", &[21.01, 52.23, 900.0]),
                ("Stockholm", &[18.07, 59.33, 400.0]),
            ];
            Some(First {
                columns: with(short("Place"), &["East, °", "North, °", "Pallets"]),
                rows: named(rows),
            })
        },
        draw: draw_europe,
    },
    Table {
        id: PARTS[2],
        first: |_| {
            Some(First {
                columns: vec![short("From"), short("To"), numbers("Trucks")],
                rows: vec![
                    cells!["Hamburg", "Lyon", 38],
                    cells!["Lyon", "Madrid", 21],
                    cells!["Hamburg", "Warsaw", 16],
                    cells!["Hamburg", "Stockholm", 7],
                ],
            })
        },
        draw: draw_europe,
    },
    Table {
        id: "maps-districts",
        first: |_| {
            let rows: &[(&str, &[f64])] = &[
                ("North", &[5400.0]),
                ("West", &[3100.0]),
                ("Centre", &[12_800.0]),
                ("East", &[7600.0]),
                ("South", &[4200.0]),
            ];
            Some(First {
                columns: with(names("District"), &["Homes"]),
                rows: named(rows),
            })
        },
        draw: |g, _, rows| set(&mut own_mut(g).maps[2], districts(rows)?),
    },
];

/// The tables of the second map.
const PARTS: [&str; 3] = ["maps-countries", "maps-warehouses", "maps-trucks"];
const PART_NAMES: [&str; 3] = ["Countries", "Warehouses", "Trucks"];
/// What the page says below the second map.
const MOVES: &str = "Drag a warehouse to move it, or choose it and press Alt with an arrow key. \
    On a phone, tap it and pull its ring.";
/// The width of the choice between them.
const PARTS_WIDE: f32 = 320.0;

/// The change of the customers in a year, in percent.
const CHANGE: &[(&str, f64)] = &[
    ("US", 12.0),
    ("CA", 6.5),
    ("MX", 3.0),
    ("BR", -7.5),
    ("AR", -14.0),
    ("CL", 2.5),
    ("CO", 8.0),
    ("PE", -2.0),
    ("DE", 4.5),
    ("FR", -3.5),
    ("ES", 11.0),
    ("IT", -1.0),
    ("GB", -6.0),
    ("SE", 7.0),
    ("NO", 5.5),
    ("PL", 14.5),
    ("TR", -11.0),
    ("EG", 9.0),
    ("NG", 16.0),
    ("KE", 13.0),
    ("ZA", -4.0),
    ("MA", 2.0),
    ("SA", 6.0),
    ("IN", 18.0),
    ("CN", -8.5),
    ("JP", -2.5),
    ("KR", 3.5),
    ("ID", 12.5),
    ("VN", 15.0),
    ("AU", 5.0),
    ("NZ", 1.5),
    ("SG", 7.5),
];

/// The districts of a town that does not exist, as a host would load them from a file.
const DISTRICTS: &str = r#"{"type": "FeatureCollection", "features": [
{"type": "Feature", "properties": {"code": "north", "name": "North"},
 "geometry": {"type": "Polygon", "coordinates": [[
  [13.242, 52.506], [13.2735, 52.5062], [13.305, 52.506], [13.3225, 52.5058], [13.34, 52.507],
  [13.3653, 52.5105], [13.391, 52.512], [13.3977, 52.5232], [13.401, 52.535], [13.431, 52.5377],
  [13.46, 52.543], [13.448, 52.5558], [13.441, 52.57], [13.4203, 52.571], [13.4, 52.568],
  [13.3701, 52.5685], [13.341, 52.573], [13.3259, 52.5707], [13.311, 52.568], [13.2753, 52.5678],
  [13.24, 52.571], [13.2507, 52.558], [13.261, 52.545], [13.2476, 52.5263], [13.242, 52.506]
 ]]}},
{"type": "Feature", "properties": {"code": "west", "name": "West"},
 "geometry": {"type": "Polygon", "coordinates": [[
  [13.193, 52.478], [13.2264, 52.476], [13.26, 52.477], [13.254, 52.4663], [13.253, 52.455],
  [13.2796, 52.4535], [13.306, 52.456], [13.3036, 52.466], [13.302, 52.476], [13.3056, 52.4909],
  [13.305, 52.506], [13.2735, 52.5062], [13.242, 52.506], [13.2476, 52.5263], [13.261, 52.545],
  [13.2283, 52.5411], [13.195, 52.54], [13.203, 52.5255], [13.211, 52.511], [13.2037, 52.4941],
  [13.193, 52.478]
 ]]}},
{"type": "Feature", "properties": {"code": "centre", "name": "Centre"},
 "geometry": {"type": "Polygon", "coordinates": [[
  [13.302, 52.476], [13.3251, 52.4772], [13.348, 52.479], [13.3745, 52.4779], [13.401, 52.479],
  [13.3977, 52.4957], [13.391, 52.512], [13.3653, 52.5105], [13.34, 52.507], [13.3225, 52.5058],
  [13.305, 52.506], [13.3056, 52.4909], [13.302, 52.476]
 ]]}},
{"type": "Feature", "properties": {"code": "east", "name": "East"},
 "geometry": {"type": "Polygon", "coordinates": [[
  [13.391, 52.452], [13.4261, 52.4523], [13.461, 52.45], [13.4777, 52.4531], [13.495, 52.454],
  [13.4992, 52.4651], [13.505, 52.476], [13.4991, 52.4929], [13.496, 52.51], [13.4954, 52.5258],
  [13.489, 52.541], [13.4745, 52.542], [13.46, 52.543], [13.431, 52.5377], [13.401, 52.535],
  [13.3977, 52.5232], [13.391, 52.512], [13.3977, 52.4957], [13.401, 52.479], [13.3934, 52.4659],
  [13.391, 52.452]
 ]]}},
{"type": "Feature", "properties": {"code": "south", "name": "South"},
 "geometry": {"type": "Polygon", "coordinates": [[
  [13.246, 52.427], [13.2676, 52.4234], [13.29, 52.424], [13.3186, 52.4231], [13.347, 52.425],
  [13.3746, 52.4256], [13.402, 52.424], [13.422, 52.4223], [13.441, 52.418], [13.4522, 52.4337],
  [13.461, 52.45], [13.4261, 52.4523], [13.391, 52.452], [13.3934, 52.4659], [13.401, 52.479],
  [13.3745, 52.4779], [13.348, 52.479], [13.3251, 52.4772], [13.302, 52.476], [13.3036, 52.466],
  [13.306, 52.456], [13.2796, 52.4535], [13.253, 52.455], [13.2475, 52.4412], [13.246, 52.427]
 ]]}}
]}"#;

/// The sales in thousand euros.
const SALES: &[(&str, Option<f64>)] = &[
    ("DE", Some(420.0)),
    ("FR", Some(310.0)),
    ("IT", Some(210.0)),
    ("ES", Some(125.0)),
    ("PL", Some(90.0)),
    ("SE", Some(60.0)),
    ("RO", Some(35.0)),
    ("LU", Some(12.0)),
    ("GR", None),
];

/// The name of a country by its code.
fn country(code: &str) -> String {
    let shapes = MapShapes::world();
    let at = shapes.find(&Id::new(code));
    at.map_or_else(|| code.into(), |at| shapes.regions()[at].title.clone())
}

fn wrong(error: MapError) -> Wrong {
    match error {
        MapError::Model(error) => error.into(),
        MapError::NegativeValue { .. } => "A circle or line cannot show a value below zero".into(),
        MapError::InvalidPlace { .. } => {
            "Places lie from -180 to 180 degrees east and -90 to 90 degrees north".into()
        }
        _ => "The map cannot show these values".into(),
    }
}

/// Shows other values. The view stays, because the ground is the same.
fn set(map: &mut MapState, spec: MapSpec) -> Made<()> {
    map.set_spec(spec).map_err(wrong)
}

/// The map with the values of the regions that the rows name.
fn valued(spec: MapSpec, what: &str, rows: &Read<'_>) -> Made<MapSpec> {
    let mut seen = HashSet::new();
    for row in rows.rows() {
        let named = row.needs(
            Some(name(row, 0)).filter(|name| !name.is_empty()),
            "The name",
        )?;
        let Some(id) = spec.shapes().named(named) else {
            let words = format!("The map has no region with the name {}", quoted(named));
            return Err(words.into());
        };
        if !seen.insert(id) {
            return Err(row.fault("This region is there twice").into());
        }
    }
    let values = rows.names(0).into_iter().zip(rows.numbers(1));
    Ok(spec.named_values(what, values).0)
}

fn world(rows: &Read<'_>) -> Made<MapSpec> {
    let spec = MapSpec::new("Customers, change in a year", MapShapes::world());
    let spec = spec.scale(MapScale::Diverging {
        middle: 0.0,
        steps: 3,
    });
    valued(spec, "Change", rows)
}

fn europe([sales, places, trucks]: [&Read<'_>; 3]) -> Made<MapSpec> {
    let spec = MapSpec::new("Sales and warehouses", MapShapes::world()).extent(MapExtent::EUROPE);
    let place = |row| {
        let at = [places.need(row, 1)?, places.need(row, 2)?];
        let named = name(row, 0);
        let place = MapPlace::new(named, named, at);
        Ok(match row.number(3) {
            Some(value) => place.value(value),
            None => place,
        })
    };
    let link = |(at, row): (usize, _)| {
        let link = MapLink::new(format!("way-{at}"), name(row, 0), name(row, 1));
        match row.number(2) {
            Some(value) => link.value(value),
            None => link,
        }
    };
    let known: HashSet<String> = places.names(0).into_iter().collect();
    let ends = trucks.names(0).into_iter().chain(trucks.names(1));
    if let Some(missing) = ends.into_iter().find(|end| !known.contains(end)) {
        let missing = quoted(&missing);
        return Err(format!("{missing} is no warehouse; add it to the warehouses first").into());
    }
    let all = places.rows().map(place).collect::<Made<_>>()?;
    let links = trucks.rows().enumerate().map(link).collect();
    let spec = valued(spec, "Sales", sales)?;
    Ok(spec.places("Pallets", all).links("Trucks a week", links))
}

/// Draws the second map from its three tables, of which `rows` are those of `id`.
fn draw_europe(g: &mut Gallery, id: &'static str, rows: &Read<'_>) -> Made<()> {
    let [sales, places, trucks] = PARTS.map(|part| {
        if part == id {
            Some(rows.clone())
        } else {
            g.tabled.read(part)
        }
    });
    let (Some(sales), Some(places), Some(trucks)) = (sales, places, trucks) else {
        return Err("A table is missing".into());
    };
    let spec = europe([&sales, &places, &trucks])?;
    set(&mut own_mut(g).maps[1], spec)?;
    // A place that one table missed can stand in another one by now.
    PARTS.iter().for_each(|part| g.tabled.settle(part));
    Ok(())
}

fn districts(rows: &Read<'_>) -> Made<MapSpec> {
    let shapes = MapShapes::from_geojson(DISTRICTS, "code", "name").map_err(wrong)?;
    let spec = MapSpec::new("Homes by district", shapes).scale(MapScale::Even(4));
    valued(spec, "Homes", rows)
}

impl Maps {
    /// The maps as the page first shows them. `None` would be a mistake in this file.
    pub fn new(tables: &Tabled) -> Option<Maps> {
        let read = |id: &str| tables.read(id);
        let [sales, places, trucks] = PARTS.map(read);
        let europe = europe([&sales?, &places?, &trucks?]).ok()?;
        let districts = districts(&read("maps-districts")?).ok()?;
        Some(Maps {
            maps: [
                MapState::new("maps-world", world(&read("maps-world")?).ok()?).ok()?,
                MapState::new("maps-europe", europe).ok()?,
                MapState::new("maps-districts", districts).ok()?,
            ],
            said: std::array::from_fn(|_| {
                "Choose with the arrow keys or a press, zoom with + and -.".into()
            }),
            part: 0,
        })
    }
}

/// The state of the page. The page asks only while the maps are there.
fn own(g: &Gallery) -> &Maps {
    g.maps.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Maps {
    g.maps.as_mut().unwrap_or_else(|| unreachable!())
}

/// The name of an item as the map shows it.
fn titled(spec: &MapSpec, item: &MapItem) -> String {
    let found = match item {
        MapItem::Region(id) => {
            let at = spec.shapes().find(id);
            at.map(|at| spec.shapes().regions()[at].title.clone())
        }
        MapItem::Place(id) | MapItem::Link(id) => Some(id.to_string()),
        // Also what a later version adds.
        _ => None,
    };
    found.unwrap_or_default()
}

fn told<const N: usize>(g: &mut Gallery, event: MapEvent, _: &mut Tx) {
    let own = own_mut(g);
    let spec = own.maps[N].spec();
    own.said[N] = match event {
        MapEvent::Selected(None) => "Nothing selected".into(),
        MapEvent::Selected(Some(item)) => format!("Selected: {}", titled(spec, &item)),
        MapEvent::Activated(item) => format!("Opened: {}", titled(spec, &item)),
        MapEvent::ViewChanged(view) => format!("Zoom {:.1}", view.zoom),
        MapEvent::TableToggled(true) => "Table shown".into(),
        MapEvent::TableToggled(false) => "Map shown".into(),
        // Also what a later version adds.
        _ => return,
    };
}

/// A whole number with a comma for each thousand.
fn whole(value: f64) -> String {
    let digits = format!("{value:.0}");
    let mut out = String::new();
    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

/// The change by country (0), sales with warehouses (1) or own regions (2).
pub fn chart<const N: usize>(state: &Gallery, k: &Kit) -> El {
    let Some(maps) = &state.maps else {
        return col();
    };
    let mut map = MapView::new(|g| &own(g).maps[N], |g| &mut own_mut(g).maps[N]);
    if N == 1 {
        map = map.on_move(|g, moved, _| {
            let row = g.tabled.read(PARTS[1]).and_then(|rows| {
                let mut rows = rows.rows();
                rows.find(|row| name(*row, 0) == moved.place.as_str())
            });
            let Some(row) = row.map(Row::place) else {
                return;
            };
            let [east, north] = moved.to.map(number);
            tabled::put(g, PARTS[1], &[(row, 1, east), (row, 2, north)]);
        });
    }
    let map = map
        .format_value(|value| match N {
            0 if value == 0.0 => "0 %".into(),
            0 => format!("{value:+} %").replace('-', "\u{2212}"),
            1 => format!("{value} k\u{20ac}"),
            _ => whole(value),
        })
        .format_place(whole)
        .on_event(told::<N>)
        .build(state, k);
    let lead = [
        "Blue countries grew, red ones shrank. Countries of the world are part of the library.",
        "Circles are warehouses, lines the trucks between them, drawn as wide as they are busy.",
        "Regions of the host's own, read from a GeoJSON text.",
    ][N];
    let key = ["maps/world", "maps/europe", "maps/districts"][N];
    let map = export::on(state, k, key, |g| &own(g).maps[N], map);
    let map = col().h(HEIGHT).self_stretch().child(map);
    let whole = match N {
        0 => tabled::beside(state, k, "maps-world", map),
        1 => {
            let map = tabled::moving(k, PARTS[1], MOVES, map);
            layout::with_values(k, map, parts(state, k, maps.part))
        }
        _ => tabled::beside(state, k, "maps-districts", map),
    };
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(whole)
        .child(note(k, key, &maps.said[N]))
}

/// One of the tables of the second map, below the choice between them.
fn parts(state: &Gallery, k: &Kit, shown: usize) -> El {
    let control = SegmentedControl::new(&PART_NAMES, Some(shown))
        .label("Table")
        .key("maps/part");
    let mut control = layout::choice(k, control, PARTS_WIDE);
    for at in 0..PARTS.len() {
        control = control.segment_key(at, format!("maps/part/{at}"));
    }
    let control = control.on_pick(|g: &mut Gallery, at, _| own_mut(g).part = at);
    let table = tabled::table(state, k, PARTS[shown.min(PARTS.len() - 1)]);
    let gap = space::of(k).group;
    col().w_full().gap(gap).children([control.build(k), table])
}
