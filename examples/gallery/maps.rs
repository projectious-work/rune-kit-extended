//! The page `maps`: values of countries, places with connections, and own regions from GeoJSON, all
//! made up (`maps@v1`).

use rune::{El, Tx, col};
use rune_kit_extended::model::map::{
    MapExtent, MapItem, MapLink, MapPlace, MapScale, MapShapes, MapSpec,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::map::{MapEvent, MapState, MapView};

use super::patterns::{note, words};
use super::{Gallery, export, space};

const HEIGHT: f32 = 480.0;

/// The maps of the page.
pub struct Maps {
    maps: [MapState; 3],
    /// What the user did last with each of the three.
    said: [String; 3],
}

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

fn world() -> MapSpec {
    MapSpec::new("Customers, change in a year", MapShapes::world())
        .scale(MapScale::Diverging {
            middle: 0.0,
            steps: 3,
        })
        .values("Change", CHANGE.iter().copied())
}

fn europe() -> MapSpec {
    let place = MapPlace::new;
    let link = MapLink::new;
    let sales = [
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
    MapSpec::new("Sales and warehouses", MapShapes::world())
        .extent(MapExtent::EUROPE)
        .values("Sales", sales)
        .places(
            "Pallets",
            vec![
                place("hamburg", "Hamburg", [10.0, 53.55]).value(5200.0),
                place("lyon", "Lyon", [4.84, 45.76]).value(2100.0),
                place("madrid", "Madrid", [-3.7, 40.42]).value(1400.0),
                place("warsaw", "Warsaw", [21.01, 52.23]).value(900.0),
                place("stockholm", "Stockholm", [18.07, 59.33]).value(400.0),
            ],
        )
        .links(
            "Trucks a week",
            vec![
                link("a", "hamburg", "lyon").value(38.0),
                link("b", "lyon", "madrid").value(21.0),
                link("c", "hamburg", "warsaw").value(16.0),
                link("d", "hamburg", "stockholm").value(7.0),
            ],
        )
}

fn districts() -> Option<MapSpec> {
    let shapes = MapShapes::from_geojson(DISTRICTS, "code", "name").ok()?;
    let homes = [
        ("north", 5400.0),
        ("west", 3100.0),
        ("centre", 12_800.0),
        ("east", 7600.0),
        ("south", 4200.0),
    ];
    let spec = MapSpec::new("Homes by district", shapes);
    Some(spec.scale(MapScale::Even(4)).values("Homes", homes))
}

impl Maps {
    /// The maps as the page first shows them. `None` would be a mistake in this file.
    pub fn new() -> Option<Maps> {
        Some(Maps {
            maps: [
                MapState::new("maps-world", world()).ok()?,
                MapState::new("maps-europe", europe()).ok()?,
                MapState::new("maps-districts", districts()?).ok()?,
            ],
            said: std::array::from_fn(|_| {
                "Choose with the arrow keys or a press, zoom with + and -.".into()
            }),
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
fn name(spec: &MapSpec, item: &MapItem) -> String {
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
        MapEvent::Selected(Some(item)) => format!("Selected: {}", name(spec, &item)),
        MapEvent::Activated(item) => format!("Opened: {}", name(spec, &item)),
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
    let map = MapView::new(|g| &own(g).maps[N], |g| &mut own_mut(g).maps[N])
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
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(words(k, lead))
        .child(col().h(HEIGHT).self_stretch().child(map))
        .child(note(k, key, &maps.said[N]))
}
