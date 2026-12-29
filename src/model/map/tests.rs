//! Tests of the map model.

use super::*;

fn square(id: &str, [x, y]: [f64; 2], side: f64) -> MapRegion {
    let ring = vec![[x, y], [x + side, y], [x + side, y + side], [x, y + side]];
    MapRegion::new(id, id.to_uppercase()).polygon(vec![ring])
}

fn world() -> MapSpec {
    MapSpec::new("World", MapShapes::world())
}

fn at(layout: &Layout, lon: f64, lat: f64) -> Option<usize> {
    let [x, y] = layout.place([lon, lat]).unwrap();
    layout.region_at([f64::from(x), f64::from(y)])
}

#[test]
fn the_world_has_its_countries_where_they_are() {
    let shapes = MapShapes::world();
    assert_eq!(shapes.regions().len(), 242);
    let layout = Layout::new(&world()).unwrap();
    for (lon, lat, code) in [
        (13.4, 52.5, "DE"),
        (-99.1, 19.4, "MX"),
        (151.0, -33.0, "AU"),
        (178.0, 66.5, "RU"),
        (-175.0, 66.5, "RU"),
        (28.2, -29.5, "LS"),
        (28.2, -25.7, "ZA"),
        (0.0, -85.0, "AQ"),
    ] {
        let found = at(&layout, lon, lat).map(|i| shapes.regions()[i].id.clone());
        assert_eq!(found, Some(Id::new(code)), "{lon} {lat}");
    }
    assert_eq!(at(&layout, -30.0, 0.0), None);
}

#[test]
fn a_country_is_found_by_each_of_its_codes() {
    for code in ["DE", "de", "DEU", "276"] {
        assert_eq!(MapShapes::country(code), Some(Id::new("DE")), "{code}");
    }
    assert_eq!(MapShapes::country("XX"), None);
    let german = MapShapes::world().renamed(MapShapes::german_name);
    let title = |code: &str| {
        let at = german.find(&Id::new(code)).unwrap();
        german.regions()[at].title.clone()
    };
    assert_eq!(title("DE"), "Deutschland");
    assert_eq!(title("AT"), "Österreich");
}

#[test]
fn an_extent_shows_only_what_is_near() {
    let layout = Layout::new(&world().extent(MapExtent::EUROPE)).unwrap();
    let at = |code: &str| MapShapes::world().find(&Id::new(code)).unwrap();
    assert!(layout.regions[at("DE")].is_some());
    assert!(layout.regions[at("AU")].is_none());
    // Where a place is on the map leads back to where it is on the earth.
    let earth = [13.4, 52.5];
    let back = layout.to_earth(layout.center(earth).unwrap());
    assert!((back[0] - earth[0]).abs() < 1e-6 && (back[1] - earth[1]).abs() < 1e-6);
}

#[test]
fn refused_maps_say_why() {
    let shapes = || MapShapes::new(vec![square("a", [0.0, 0.0], 5.0)]).unwrap();
    let spec = || MapSpec::new("Test", shapes());
    let twice = MapShapes::new(vec![
        square("a", [0.0, 0.0], 5.0),
        square("a", [9.0, 0.0], 5.0),
    ]);
    assert!(matches!(twice, Err(MapError::Model(_))));
    let unknown = spec().values("V", [("b", 1.0)]).check();
    assert!(matches!(unknown, Err(MapError::Model(_))), "{unknown:?}");
    let odd = spec().values("V", [("a", f64::NAN)]).check();
    assert!(odd.is_err());
    let place = |at| {
        spec()
            .places("P", vec![MapPlace::new("p", "P", at)])
            .check()
    };
    assert!(place([0.0, 91.0]).is_err());
    assert!(place([f64::INFINITY, 0.0]).is_err());
    assert!(place([180.0, 90.0]).is_ok());
    let negative = MapPlace::new("p", "P", [0.0, 0.0]).value(-1.0);
    assert!(spec().places("P", vec![negative]).check().is_err());
    let ends = spec()
        .places("P", vec![MapPlace::new("p", "P", [0.0, 0.0])])
        .links("L", vec![MapLink::new("l", "p", "q")]);
    assert!(ends.check().is_err());
    let flat = MapExtent::Bounds {
        west: 5.0,
        south: 10.0,
        east: 9.0,
        north: 10.0,
    };
    assert!(spec().extent(flat).check().is_err());
    assert!(spec().scale(MapScale::Even(0)).check().is_err());
    assert!(
        spec()
            .scale(MapScale::Breaks(vec![2.0, 1.0]))
            .check()
            .is_err()
    );
}

#[test]
fn values_fall_into_their_classes() {
    let values = [1.0, 2.0, 3.0, 4.0, 100.0];
    let of = |scale: MapScale| Classes::of(&scale, values.into_iter());
    let even = of(MapScale::Even(4));
    assert_eq!((even.class(1.0), even.class(100.0)), (0, even.count() - 1));
    assert_eq!(even.class(4.0), 0);
    let quantiles = of(MapScale::Quantiles(5));
    let classes = values.map(|v| quantiles.class(v));
    assert!(classes.windows(2).all(|w| w[0] <= w[1]), "{classes:?}");
    assert!(classes[3] > classes[0]);
    let breaks = of(MapScale::Breaks(vec![2.0, 50.0]));
    // A border belongs to the class above it.
    assert_eq!(values.map(|v| breaks.class(v)), [0, 1, 1, 1, 2]);
    assert_eq!(breaks.limits(0), (None, Some(2.0)));
    let one = Classes::of(&MapScale::Even(5), [7.0, 7.0].into_iter());
    assert_eq!(one.class(7.0), 0);
    let huge = Classes::of(&MapScale::Even(5), [-f64::MAX, f64::MAX].into_iter());
    assert!(huge.class(f64::MAX) >= huge.class(-f64::MAX));
}

#[test]
fn a_connection_takes_the_shortest_way_also_over_the_edge() {
    let layout = Layout::new(&world()).unwrap();
    let over = layout.way([139.7, 35.7], [-122.4, 37.8]);
    assert_eq!(over.len(), 2, "cut at the edge of the map");
    // Berlin to Tokyo passes far north of both.
    let way = layout.way([13.4, 52.5], [139.7, 35.7]);
    let top = way.iter().flatten().map(|p| p[1]).fold(f32::MAX, f32::min);
    assert!(top < layout.place([13.4, 65.0]).unwrap()[1]);
    // From a place to the one opposite, and to itself.
    for to in [[-166.6, -52.5], [13.4, 52.5]] {
        let way = layout.way([13.4, 52.5], to);
        assert!(way.iter().flatten().flatten().all(|v| v.is_finite()));
    }
}

#[test]
fn zoom_and_pan_stay_on_the_map() {
    let mut frame = Layout::new(&world()).unwrap().frame();
    frame.resize([800.0, 400.0]);
    assert!(frame.is_home() && !frame.pan(50.0, 0.0));
    let under = frame.to_map([200.0, 150.0]);
    assert!(frame.zoom_at([200.0, 150.0], 4.0));
    let after = frame.to_map([200.0, 150.0]);
    assert!((under[0] - after[0]).abs() < 1e-3 && (under[1] - after[1]).abs() < 1e-3);
    assert!(frame.pan(1e9, 1e9));
    assert!(!frame.pan(1e9, 1e9));
    for factor in [f64::NAN, f64::INFINITY, 0.0, -1.0, 1e300] {
        frame.zoom_at([0.0, 0.0], factor);
        assert!(frame.scale().is_finite() && frame.scale() > 0.0);
    }
    frame.go_home();
    assert!(frame.is_home());
}

#[test]
fn geojson_gives_regions_and_refuses_what_is_broken() {
    let text = r#"{"type":"FeatureCollection","features":[
        {"properties":{"key":7,"name":"North"},"geometry":{"type":"Polygon",
         "coordinates":[[[0,0,12],[4,0],[4,4],[0,4],[0,0]],[[1,1],[2,1],[2,2],[1,1]]]}},
        {"id":"s","properties":null,"geometry":{"type":"MultiPolygon",
         "coordinates":[[[[0,-4],[4,-4],[4,-1],[0,-4]]]]}},
        {"id":"road","geometry":{"type":"LineString","coordinates":[[0,0],[1,1]]}},
        {"id":"none","geometry":null}]}"#;
    let shapes = MapShapes::from_geojson(text, "key", "name").unwrap();
    let said: Vec<(&str, &str)> = shapes
        .regions()
        .iter()
        .map(|r| (r.id.as_str(), r.title.as_str()))
        .collect();
    assert_eq!(said, [("7", "North"), ("s", "s")]);
    let deep = "[".repeat(100_000);
    let feature = |geometry: &str| {
        format!(
            r#"{{"features":[{{"id":"a","geometry":{{"type":"Polygon","coordinates":{geometry}}}}}]}}"#
        )
    };
    let broken = [
        String::new(),
        "{}".into(),
        deep.clone(),
        feature(&deep),
        feature("3"),
        feature("[[[0]]]"),
        feature(r#"[[["a","b"]]]"#),
        feature("[[[0,0],[500,0],[5,5],[0,0]]]"),
        feature("[[[0,0],[1,1]]]"),
        r#"{"features":[{"geometry":{"type":"Polygon","coordinates":[[[0,0],[1,0],[1,1],[0,0]]]}}]}"#.into(),
    ];
    for text in broken {
        let found = MapShapes::from_geojson(&text, "id", "name");
        assert!(found.is_err(), "{}", text.get(..80).unwrap_or(&text));
    }
}

#[test]
fn the_nearest_item_is_in_the_direction_of_the_key() {
    let places = [[10.0, 0.0], [-10.0, 0.0], [0.0, 10.0], [30.0, 1.0]];
    let from = |toward| nearest([0.0, 0.0], toward, &places);
    assert_eq!(from(Toward::Right), Some(0));
    assert_eq!(from(Toward::Left), Some(1));
    assert_eq!(from(Toward::Down), Some(2));
    assert_eq!(from(Toward::Up), None);
}
