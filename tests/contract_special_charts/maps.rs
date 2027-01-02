//! `maps@v1`

use std::collections::BTreeSet;

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::map::{
    MOST_MAP_BYTES, MOST_MAP_LINKS, MOST_MAP_PLACES, MOST_MAP_POINTS, MOST_MAP_REGIONS,
    MOST_RING_POINTS, MapError, MapExtent, MapItem, MapLink, MapPlace, MapRegion, MapScale,
    MapShapes, MapSpec, MapViewport,
};
use rune_kit_extended::rune::{
    Color, Cx, El, Env, Key, Mods, Runtime, ScrollSpec, TouchPhase, WheelEvent, col,
};
use rune_kit_extended::rune_kit::{Kit, KitExt};
use rune_kit_extended::view::map::{MapEvent, MapState, MapView};
use rune_kit_extended::view::messages::MapMessages;
use rune_kit_extended::view::tokens::MapTokens;

use crate::harness::{
    Image, assert_counts, assert_says, click_at, close, drag, filled, focus, heard, hover_at, id,
    new_texts, paint, plain, said, says, snap,
};
use crate::support::{focused, nodes, press, press_with, settle, swipe};

const WINDOW: (f32, f32) = (600.0, 400.0);

struct Atlas {
    map: MapState,
    events: Vec<MapEvent>,
    kit: Kit,
    legend: bool,
    page: bool,
    scrolls: bool,
}

type Rt = Runtime<Atlas>;

fn view(app: &Atlas, _: &mut Cx<Atlas>) -> El {
    let map = MapView::new(|a: &Atlas| &a.map, |a: &mut Atlas| &mut a.map)
        .title(app.legend)
        .toolbar(false)
        .legend(app.legend)
        .labels(false)
        .scrolls_page(app.scrolls)
        .on_event(|a: &mut Atlas, event, _| a.events.push(event))
        .build(app, &app.kit);
    if app.page {
        let map = col().w_full().h(400.0).child(map);
        let rest = col().key("rest").w_full().h(900.0);
        col()
            .key("page")
            .w_full()
            .h_full()
            .scroll(ScrollSpec::default())
            .child(map)
            .child(rest)
    } else {
        col().w_full().h_full().child(map)
    }
}

/// Colors that no other part of the picture has, and no lines of the grid.
fn colored() -> Kit {
    let kit = Kit::neutral(false);
    let mut tokens = MapTokens::derive(&kit);
    tokens.sea = Color::srgb(0xff_ff_ff);
    tokens.grid_line = Color::srgb(0xff_ff_ff);
    tokens.land = Color::srgb(0xc0_c0_c0);
    tokens.value_low = Color::srgb(0xff_d0_40);
    tokens.value_high = Color::srgb(0x10_10_a0);
    tokens.place = Color::srgb(0x00_80_00);
    tokens.place_size = 20.0;
    tokens.link = Color::srgb(0xc0_00_c0);
    tokens.link_width = 16.0;
    kit.with_ext(tokens)
}

fn open(spec: MapSpec, change: impl FnOnce(&mut Atlas)) -> Rt {
    let mut app = Atlas {
        map: MapState::new("map", spec).unwrap(),
        events: Vec::new(),
        kit: colored(),
        legend: false,
        page: false,
        scrolls: true,
    };
    change(&mut app);
    let mut rt = Runtime::new(app, view, WINDOW, Env::new(false, 2.0));
    settle(&mut rt);
    rt
}

fn bare(spec: MapSpec) -> Rt {
    open(spec, |_| {})
}

fn with_legend(spec: MapSpec) -> Rt {
    open(spec, |app| app.legend = true)
}

fn region(key: &str) -> MapItem {
    MapItem::Region(id(key))
}

fn square(key: &str, [x, y]: [f64; 2], half: f64) -> MapRegion {
    MapRegion::new(key, key.to_uppercase()).polygon(vec![ring([x, y], half)])
}

fn ring([x, y]: [f64; 2], half: f64) -> Vec<[f64; 2]> {
    vec![
        [x - half, y - half],
        [x + half, y - half],
        [x + half, y + half],
        [x - half, y + half],
    ]
}

/// Four sales of Europe: Germany leads, Poland lies to its east, Norway has no value.
fn europe() -> MapSpec {
    let values = [
        ("FR", Some(310.0)),
        ("DE", Some(420.0)),
        ("PL", Some(120.0)),
        ("NO", None),
    ];
    MapSpec::new("Sales", MapShapes::world())
        .extent(MapExtent::EUROPE)
        .values("Sales", values)
}

fn near(view: &MapViewport, other: &MapViewport) -> bool {
    (view.zoom - other.zoom).abs() < 1e-3
        && (0..2).all(|at| (view.center[at] - other.center[at]).abs() < 1e-3)
}

/// Where a place of the earth is drawn, in pixels: the middle of its circle.
fn spot(spec: MapSpec, view: Option<MapViewport>, at: [f64; 2]) -> (f64, f64) {
    let image = |spec| {
        let mut rt = bare(spec);
        if let Some(view) = view {
            rt.state.map.set_viewport(view);
        }
        paint(&mut rt)
    };
    let with = spec
        .clone()
        .places("Spot", vec![MapPlace::new("spot", "Spot", at).value(1.0)]);
    let changed = image(with).changed(&image(spec));
    assert!(!changed.is_empty(), "{at:?} is not in view");
    let count = changed.len() as f64;
    (
        changed.iter().map(|p| p.0 as f64 + 0.5).sum::<f64>() / count,
        changed.iter().map(|p| p.1 as f64 + 0.5).sum::<f64>() / count,
    )
}

/// The same in points, for the pointer.
fn aim(spec: MapSpec, at: [f64; 2]) -> (f32, f32) {
    let (x, y) = spot(spec, None, at);
    ((x / 2.0) as f32, (y / 2.0) as f32)
}

/// The colors at places of the earth.
fn colors(spec: &MapSpec, all: &[[f64; 2]]) -> Vec<[u8; 4]> {
    let image = paint(&mut bare(spec.clone()));
    let color = |at: &[f64; 2]| {
        let (x, y) = spot(spec.clone(), None, *at);
        image.at((x as usize, y as usize))
    };
    all.iter().map(color).collect()
}

fn alike(a: [u8; 4], b: [u8; 4]) -> bool {
    (0..3).all(|part| a[part].abs_diff(b[part]) <= 3)
}

/// The error of a spec, wherever the library finds it.
fn refused(spec: MapSpec) -> MapError {
    let checked = spec.check();
    match (checked, MapState::new("map", spec)) {
        (_, Err(error)) | (Err(error), _) => error,
        _ => panic!("the data are taken"),
    }
}

fn limit(error: &MapError) -> &str {
    match error {
        MapError::Model(ModelError::LimitExceeded { limit }) => limit,
        _ => panic!("{error:?} is no limit"),
    }
}

/// `MAP-001`: 242 countries with codes and names.
#[test]
fn map001_the_countries_are_there_with_codes_and_names() {
    let world = MapShapes::world();
    assert_eq!(world.regions().len(), 242);
    for codes in [
        ["DE", "DEU", "276"],
        ["FR", "FRA", "250"],
        ["AF", "AFG", "004"],
        ["BR", "BRA", "076"],
    ] {
        for code in codes {
            assert_eq!(MapShapes::country(code), Some(id(codes[0])), "{code}");
        }
    }
    for code in ["", "QQ", "QQQ", "999", "Germany"] {
        assert_eq!(MapShapes::country(code), None, "{code}");
    }
    for (key, english, german) in [
        ("DE", "Germany", "Deutschland"),
        ("AT", "Austria", "Österreich"),
        ("JP", "Japan", "Japan"),
    ] {
        let at = world.find(&id(key)).unwrap();
        assert_eq!(world.regions()[at].title, english);
        assert_eq!(MapShapes::german_name(&id(key)).as_deref(), Some(german));
    }
    for country in world.regions() {
        assert!(!country.title.is_empty());
        assert!(
            MapShapes::german_name(&country.id).is_some_and(|name| !name.is_empty()),
            "{country:?}"
        );
    }
    assert_eq!(MapShapes::german_name(&id("nowhere")), None);
}

/// `MAP-002`: polygons and groups of polygons of a GeoJSON text, in order.
#[test]
fn map002_own_regions_come_from_geojson() {
    let text = r#"{"type":"FeatureCollection","features":[
      {"type":"Feature","properties":{"code":"n","name":"North"},"geometry":{"type":"Polygon",
        "coordinates":[[[-60,30],[-20,30],[-20,60],[-60,60],[-60,30]],[[-50,40],[-30,40],[-30,50],[-50,50],[-50,40]]]}},
      {"type":"Feature","properties":{"code":"p","name":"A point"},"geometry":{"type":"Point","coordinates":[1,2]}},
      {"type":"Feature","properties":{"code":"s","name":"South"},"geometry":{"type":"MultiPolygon",
        "coordinates":[[[[20,-20],[40,-20],[40,-40],[20,-40],[20,-20]]],[[[60,-20],[80,-20],[80,-40],[60,-40],[60,-20]]]]}},
      {"type":"Feature","properties":{"code":"l","name":"A line"},"geometry":{"type":"LineString","coordinates":[[1,2],[3,4]]}}
    ]}"#;
    let shapes = MapShapes::from_geojson(text, "code", "name").unwrap();
    let named: Vec<_> = shapes
        .regions()
        .iter()
        .map(|r| (r.id.as_str(), r.title.as_str()))
        .collect();
    assert_eq!(named, [("n", "North"), ("s", "South")]);
    let spec = MapSpec::new("Own", shapes).values("V", [("n", 1.0), ("s", 1.0)]);
    let found = colors(
        &spec,
        &[
            [-55.0, 45.0],
            [-40.0, 45.0],
            [30.0, -30.0],
            [70.0, -30.0],
            [50.0, -30.0],
        ],
    );
    assert!(
        !alike(found[0], found[1]),
        "the hole is no part of the region"
    );
    assert!(
        alike(found[0], found[2]) && alike(found[0], found[3]),
        "both polygons are filled"
    );
    assert!(alike(found[1], found[4]), "between them is nothing");
}

/// `MAP-002`: what is no GeoJSON or has no identity.
#[test]
fn map002_a_text_that_is_no_geojson_is_refused() {
    for text in ["", "{", "[]", "null", r#"{"type":"Topology"}"#, "<svg/>"] {
        let result = MapShapes::from_geojson(text, "code", "name");
        assert!(
            matches!(result, Err(MapError::NotGeoJson)),
            "{text:?}: {result:?}"
        );
    }
    let text = r#"{"type":"FeatureCollection","features":[{"type":"Feature","properties":{"name":"SECRET"},
      "geometry":{"type":"Polygon","coordinates":[[[0,0],[10,0],[10,10],[0,0]]]}}]}"#;
    let error = MapShapes::from_geojson(text, "code", "name").unwrap_err();
    assert!(
        matches!(error, MapError::MissingId { index: 0 }),
        "{error:?}"
    );
    let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
    assert!(MapShapes::from_geojson(&deep, "code", "name").is_err());
}

/// `MAP-003`: odd numbers of rings are inside, whichever polygon they belong to.
#[test]
fn map003_a_region_is_inside_an_odd_number_of_its_rings() {
    let middle = [7.0, 7.0];
    let target = MapRegion::new("a", "A")
        .polygon(vec![ring(middle, 50.0), ring(middle, 35.0)])
        .polygon(vec![ring(middle, 20.0)]);
    let spec = MapSpec::new("Own", MapShapes::new(vec![target]).unwrap()).values("V", [("a", 1.0)]);
    let found = colors(&spec, &[[50.0, 7.0], [35.0, 7.0], [7.0, 7.0], [77.0, 7.0]]);
    assert!(
        alike(found[0], found[2]),
        "the land and the island in the lake"
    );
    assert!(alike(found[1], found[3]), "the lake and the sea");
    assert!(!alike(found[0], found[1]));

    let two = MapRegion::new("a", "A")
        .polygon(vec![ring([-20.0, 7.0], 30.0)])
        .polygon(vec![ring([20.0, 7.0], 30.0)]);
    let spec = MapSpec::new("Own", MapShapes::new(vec![two]).unwrap()).values("V", [("a", 1.0)]);
    let found = colors(&spec, &[[-35.0, 7.0], [1.0, 7.0], [35.0, 7.0], [77.0, 7.0]]);
    assert!(
        alike(found[0], found[2]) && alike(found[1], found[3]),
        "two rings are an even number"
    );
}

/// `MAP-004`: shapes, `errors`.
#[test]
fn map004_wrong_shapes_are_refused() {
    let twice = MapShapes::new(vec![
        square("a", [0.0, 0.0], 5.0),
        square("a", [30.0, 0.0], 5.0),
    ]);
    assert!(
        matches!(twice, Err(MapError::Model(ModelError::DuplicateId { id: i })) if i == id("a"))
    );
    let with = |ring: Vec<[f64; 2]>| {
        MapShapes::new(vec![
            square("a", [0.0, 0.0], 5.0),
            MapRegion::new("b", "SECRET").polygon(vec![ring]),
        ])
    };
    for short in [vec![], vec![[0.0, 0.0]], vec![[0.0, 0.0], [1.0, 1.0]]] {
        let error = with(short).unwrap_err();
        assert!(
            matches!(error, MapError::InvalidRing { index: 1 }),
            "{error:?}"
        );
    }
    for odd in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let error = with(vec![[0.0, 0.0], [odd, 1.0], [1.0, 1.0]]).unwrap_err();
        assert!(
            !format!("{error:?} {error}").contains("SECRET"),
            "{error:?}"
        );
    }
    assert!(
        with(vec![[0.0, 0.0], [1.0, 90.5], [1.0, 1.0]]).is_err(),
        "above the pole"
    );
}

fn two() -> MapSpec {
    MapSpec::new(
        "SECRET",
        MapShapes::new(vec![
            square("a", [0.0, 0.0], 9.0),
            square("b", [40.0, 0.0], 9.0),
        ])
        .unwrap(),
    )
}

/// `MAP-004`: values, places and connections, `errors`.
#[test]
fn map004_wrong_values_places_and_links_are_refused() {
    let places = || {
        vec![
            MapPlace::new("p", "SECRET", [0.0, 0.0]),
            MapPlace::new("q", "SECRET", [9.0, 9.0]),
        ]
    };
    let named = |error: &MapError, wanted: &str| match error {
        MapError::Model(ModelError::DuplicateId { id: i } | ModelError::UnknownId { id: i }) => {
            i.as_str() == wanted
        }
        _ => false,
    };
    let error = refused(two().values("V", [("a", 1.0), ("zz", 2.0)]));
    assert!(matches!(error, MapError::Model(ModelError::UnknownId { .. })) && named(&error, "zz"));
    let error = refused(two().values("V", [("a", 1.0), ("a", 2.0)]));
    assert!(matches!(error, MapError::Model(ModelError::DuplicateId { .. })) && named(&error, "a"));
    for odd in [f64::NAN, f64::INFINITY] {
        refused(two().values("V", [("a", odd)]));
        refused(two().places("P", vec![MapPlace::new("p", "P", [0.0, 0.0]).value(odd)]));
        refused(two().places("P", vec![MapPlace::new("p", "P", [odd, 0.0])]));
        refused(
            two()
                .places("P", places())
                .links("L", vec![MapLink::new("l", "p", "q").value(odd)]),
        );
    }
    let twice = vec![
        MapPlace::new("p", "P", [0.0, 0.0]),
        MapPlace::new("p", "P", [1.0, 0.0]),
    ];
    assert!(named(&refused(two().places("P", twice)), "p"));
    for latitude in [90.5, -91.0] {
        let error = refused(two().places("P", vec![MapPlace::new("p", "SECRET", [0.0, latitude])]));
        assert!(
            matches!(error, MapError::InvalidPlace { index: 0 }),
            "{error:?}"
        );
        assert!(!format!("{error:?} {error}").contains("SECRET"));
    }
    let mut less = places();
    less[1] = MapPlace::new("q", "SECRET", [9.0, 9.0]).value(-1.0);
    assert!(matches!(
        refused(two().places("P", less)),
        MapError::NegativeValue { index: 1 }
    ));
    let link = |link: MapLink| refused(two().places("P", places()).links("L", vec![link]));
    assert!(named(&link(MapLink::new("l", "p", "zz")), "zz"));
    assert!(named(&link(MapLink::new("l", "zz", "q")), "zz"));
    assert!(matches!(
        link(MapLink::new("l", "p", "q").value(-0.5)),
        MapError::NegativeValue { index: 0 }
    ));
    let links = vec![MapLink::new("l", "p", "q"), MapLink::new("l", "q", "p")];
    assert!(named(
        &refused(two().places("P", places()).links("L", links)),
        "l"
    ));
    // A negative value of a region is a value like another one.
    assert!(two().values("V", [("a", -5.0)]).check().is_ok());
}

/// `MAP-004`: an extent and a scale that are none.
#[test]
fn map004_wrong_extents_and_scales_are_refused() {
    let bounds = |west, south, east, north| {
        two().extent(MapExtent::Bounds {
            west,
            south,
            east,
            north,
        })
    };
    assert!(bounds(-10.0, -10.0, 10.0, 10.0).check().is_ok());
    for wrong in [
        bounds(0.0, 10.0, 20.0, 10.0),
        bounds(0.0, 30.0, 20.0, 10.0),
        bounds(f64::NAN, 0.0, 20.0, 10.0),
        bounds(0.0, -95.0, 20.0, 10.0),
    ] {
        assert!(matches!(
            refused(wrong),
            MapError::InvalidExtent | MapError::Model(_)
        ));
    }
    let scale = |scale| two().values("V", [("a", 1.0), ("b", 2.0)]).scale(scale);
    for wrong in [
        MapScale::Even(0),
        MapScale::Quantiles(0),
        MapScale::Breaks(vec![3.0, 1.0]),
        MapScale::Breaks(vec![f64::NAN]),
        MapScale::Diverging {
            middle: f64::NAN,
            steps: 2,
        },
        MapScale::Diverging {
            middle: 0.0,
            steps: 0,
        },
    ] {
        let error = refused(scale(wrong));
        assert!(
            matches!(error, MapError::InvalidScale | MapError::Model(_)),
            "{error:?}"
        );
    }
}

fn round(points: usize, [x, y]: [f64; 2], size: f64) -> Vec<[f64; 2]> {
    (0..points)
        .map(|at| {
            let turn = std::f64::consts::TAU * at as f64 / points as f64;
            [x + size * turn.cos(), y + size * turn.sin()]
        })
        .collect()
}

/// `MAP-005`: `limits` of the shapes, at the limit and one over.
#[test]
fn map005_too_many_regions_and_points_are_refused() {
    assert_eq!(
        (MOST_MAP_REGIONS, MOST_MAP_POINTS, MOST_RING_POINTS),
        (5000, 200_000, 20_000)
    );
    let small = |count: usize| {
        let at = |i: usize| {
            [
                (i % 100) as f64 * 3.0 - 150.0,
                (i / 100) as f64 * 3.0 - 75.0,
            ]
        };
        MapShapes::new(
            (0..count)
                .map(|i| square(&format!("r{i}"), at(i), 1.0))
                .collect(),
        )
    };
    assert!(small(5000).is_ok());
    assert_eq!(limit(&small(5001).unwrap_err()), "map_regions");

    let one = |points| {
        MapShapes::new(vec![MapRegion::new("a", "A").polygon(vec![round(
            points,
            [0.0, 0.0],
            50.0,
        )])])
    };
    assert!(one(20_000).is_ok());
    assert_eq!(limit(&one(20_001).unwrap_err()), "map_ring_points");

    let ten = |more: bool| {
        let at = |i: usize| [i as f64 * 30.0 - 150.0, 0.0];
        let mut all: Vec<_> = (0..10)
            .map(|i| MapRegion::new(format!("r{i}"), "R").polygon(vec![round(20_000, at(i), 10.0)]))
            .collect();
        if more {
            all.push(square("more", [0.0, 50.0], 5.0));
        }
        MapShapes::new(all)
    };
    assert!(ten(false).is_ok());
    assert_eq!(limit(&ten(true).unwrap_err()), "map_points");
}

/// `MAP-005`: `limits` of text, places and connections.
#[test]
fn map005_too_long_texts_and_too_many_places_are_refused() {
    assert_eq!(
        (MOST_MAP_BYTES, MOST_MAP_PLACES, MOST_MAP_LINKS),
        (8_388_608, 5000, 5000)
    );
    let text = r#"{"type":"FeatureCollection","features":[{"type":"Feature","properties":{"c":"a","n":"A"},
      "geometry":{"type":"Polygon","coordinates":[[[0,0],[10,0],[10,10],[0,0]]]}}]}"#;
    let long = |bytes: usize| format!("{text}{}", " ".repeat(bytes - text.len()));
    assert!(MapShapes::from_geojson(&long(8_388_608), "c", "n").is_ok());
    assert_eq!(
        limit(&MapShapes::from_geojson(&long(8_388_609), "c", "n").unwrap_err()),
        "map_bytes"
    );

    let places = |count: usize| {
        let at = |i: usize| [(i % 300) as f64 - 150.0, (i / 300) as f64 * 4.0 - 40.0];
        two().places(
            "P",
            (0..count)
                .map(|i| MapPlace::new(format!("p{i}"), "P", at(i)))
                .collect(),
        )
    };
    assert!(places(5000).check().is_ok());
    assert_eq!(limit(&refused(places(5001))), "map_places");
    let links = |count: usize| {
        places(2).links(
            "L",
            (0..count)
                .map(|i| MapLink::new(format!("l{i}"), "p0", "p1"))
                .collect(),
        )
    };
    assert!(links(5000).check().is_ok());
    assert_eq!(limit(&refused(links(5001))), "map_links");
}

/// A region of bars from left to right over bars from south to north.
fn lattice(bars: usize) -> MapSpec {
    let bars_of = |upright: bool| {
        (0..bars).map(move |at| {
            let (from, to) = (at as f64 * 2.0 - 40.0, at as f64 * 2.0 - 39.0);
            let bar = vec![[-50.0, from], [50.0, from], [50.0, to], [-50.0, to]];
            if upright {
                bar.into_iter().map(|[x, y]| [y, x]).collect()
            } else {
                bar
            }
        })
    };
    let mut region = MapRegion::new("a", "A");
    for bar in bars_of(false).chain(bars_of(true)) {
        region = region.polygon(vec![bar]);
    }
    MapSpec::new("Own", MapShapes::new(vec![region]).unwrap()).values("V", [("a", 1.0)])
}

/// `MAP-005`: each pair of bars crosses 4 times: 11 by 11 are 484 crossings, 12 by 12 are 576.
#[test]
fn map005_more_than_500_crossings_of_a_region_are_refused() {
    settle(&mut bare(lattice(11)));
    assert_eq!(limit(&refused(lattice(12))), "map_crossings");
}

/// `MAP-005`, J4.2: crossing, folded and repeated points are drawn or refused.
#[test]
fn map005_hostile_shapes_do_not_stop_the_window() {
    let star = || round(20_000, [0.0, 0.0], 60.0).into_iter().enumerate();
    let far: Vec<_> = round(20_000, [0.0, 0.0], 60.0);
    let crossing = (0..20_000).map(|i| far[(i * 9_999) % 20_000]).collect();
    let folded = (0..20_000)
        .map(|i| {
            if i % 2 == 0 {
                [-50.0, 0.0]
            } else {
                [50.0, 0.0]
            }
        })
        .collect();
    let repeated = star()
        .map(|(i, _)| {
            if i < 19_998 {
                [0.0, 0.0]
            } else {
                [9.0, i as f64 - 19_998.0]
            }
        })
        .collect();
    let zigzag = star()
        .map(|(i, _)| {
            [
                i as f64 / 200.0 - 50.0,
                if i % 2 == 0 { -50.0 } else { 50.0 },
            ]
        })
        .collect();
    for ring in [crossing, folded, repeated, zigzag] {
        let region = MapRegion::new("a", "A").polygon(vec![ring]);
        let Ok(shapes) = MapShapes::new(vec![region]) else {
            continue;
        };
        let spec = MapSpec::new("Own", shapes).values("V", [("a", 1.0)]);
        if MapState::new("map", spec.clone()).is_ok() {
            let mut rt = bare(spec);
            click_at(&mut rt, (300.0, 200.0));
        }
    }
}

/// `MAP-006`, J4.1.
#[test]
fn map006_refused_data_leave_the_old_map() {
    let mut rt = bare(europe());
    let before = paint(&mut rt);
    let wrong =
        MapSpec::new("New", MapShapes::world()).values("V", [("DE", 1.0), ("nowhere", 2.0)]);
    assert!(rt.state.map.set_spec(wrong).is_err());
    assert_eq!(rt.state.map.spec().title(), "Sales");
    assert!(paint(&mut rt).changed(&before).is_empty());
}

/// The Equal Earth projection of Šavrič, Patterson and Jenny (2018), y upwards.
fn equal_earth([longitude, latitude]: [f64; 2]) -> [f64; 2] {
    let [a1, a2, a3, a4] = [1.340_264, -0.081_106, 0.000_893, 0.003_796];
    let t = (3.0_f64.sqrt() / 2.0 * latitude.to_radians().sin()).asin();
    let slope = 9.0 * a4 * t.powi(8) + 7.0 * a3 * t.powi(6) + 3.0 * a2 * t.powi(2) + a1;
    let x = 2.0 * 3.0_f64.sqrt() * longitude.to_radians() * t.cos() / (3.0 * slope);
    [x, a4 * t.powi(9) + a3 * t.powi(7) + a2 * t.powi(3) + a1 * t]
}

/// Lambert's azimuthal equal-area projection around a place, y upwards.
fn lambert([middle_x, middle_y]: [f64; 2], [x, y]: [f64; 2]) -> [f64; 2] {
    let (aside, from, up) = (
        (x - middle_x).to_radians(),
        middle_y.to_radians(),
        y.to_radians(),
    );
    let k = (2.0 / (1.0 + from.sin() * up.sin() + from.cos() * up.cos() * aside.cos())).sqrt();
    [
        k * up.cos() * aside.sin(),
        k * (from.cos() * up.sin() - from.sin() * up.cos() * aside.cos()),
    ]
}

/// Takes place and size of a projection from two places and checks it at the others.
fn check_projection(
    spec: &MapSpec,
    plane: impl Fn([f64; 2]) -> [f64; 2],
    two: [[f64; 2]; 2],
    rest: &[[f64; 2]],
) {
    let [(x0, y0), (x1, y1)] = two.map(|at| spot(spec.clone(), None, at));
    let [[u0, v0], [u1, v1]] = two.map(&plane);
    let scale = (x1 - x0).hypot(y1 - y0) / (u1 - u0).hypot(v1 - v0);
    for at in rest {
        let [u, v] = plane(*at);
        let (x, y) = spot(spec.clone(), None, *at);
        let wanted = (x0 + (u - u0) * scale, y0 - (v - v0) * scale);
        assert!(
            (x - wanted.0).hypot(y - wanted.1) < 4.0,
            "{at:?} at {x}, {y} instead of {wanted:?}"
        );
    }
}

/// `MAP-010`: the whole earth.
#[test]
fn map010_the_world_is_drawn_in_equal_earth() {
    let all = [
        [0.0, 60.0],
        [90.0, 60.0],
        [-150.0, -40.0],
        [120.0, 75.0],
        [-60.0, 20.0],
    ];
    check_projection(&two(), equal_earth, [[0.0, 0.0], [90.0, 0.0]], &all);
}

/// `MAP-010`: a part, around its middle at 20 degrees east and 50 degrees north.
#[test]
fn map010_a_part_is_drawn_in_lamberts_projection() {
    let part = two().extent(MapExtent::Bounds {
        west: -10.0,
        south: 30.0,
        east: 50.0,
        north: 70.0,
    });
    let all = [[42.0, 65.0], [-5.0, 60.0], [40.0, 35.0], [0.0, 35.0]];
    check_projection(
        &part,
        |at| lambert([20.0, 50.0], at),
        [[20.0, 50.0], [20.0, 65.0]],
        &all,
    );
}

/// `MAP-010`: the east side of a region from the equator to 80 degrees follows its meridian, 150
/// degrees. At 40 degrees north the meridian is at 0.764 · 150, a straight line would be at 0.663 ·
/// 150, which is the place of 130 degrees there. So 140 degrees lies inside.
#[test]
fn map010_borders_follow_longitude_and_latitude() {
    let corners = vec![[7.0, 0.0], [150.0, 0.0], [150.0, 80.0], [7.0, 80.0]];
    let region = MapRegion::new("a", "A").polygon(vec![corners]);
    let spec = MapSpec::new("Own", MapShapes::new(vec![region]).unwrap()).values("V", [("a", 1.0)]);
    let found = colors(&spec, &[[70.0, 40.0], [140.0, 40.0], [160.0, 40.0]]);
    assert!(alike(found[0], found[1]), "inside of the meridian");
    assert!(!alike(found[0], found[2]), "outside of it");
}

/// Ten regions side by side, one for each value, and their colors.
fn classed(values: &[f64], scale: MapScale) -> Vec<[u8; 4]> {
    let values: Vec<_> = values.iter().copied().map(Some).collect();
    classed_or_not(&values, scale)
}

fn classed_or_not(values: &[Option<f64>], scale: MapScale) -> Vec<[u8; 4]> {
    let at = |i: usize| {
        [
            (i % 5) as f64 * 50.0 - 97.0,
            if i < 5 { 33.0 } else { -33.0 },
        ]
    };
    let shapes = (0..values.len())
        .map(|i| square(&format!("r{i}"), at(i), 15.0))
        .collect();
    let keyed = values
        .iter()
        .enumerate()
        .map(|(i, value)| (format!("r{i}"), *value));
    let spec = MapSpec::new("Own", MapShapes::new(shapes).unwrap())
        .values("V", keyed)
        .scale(scale);
    colors(&spec, &(0..values.len()).map(at).collect::<Vec<_>>())
}

/// `MAP-011`: a value on a limit is in the class above.
#[test]
fn map011_a_value_on_a_limit_is_in_the_class_above() {
    let found = classed(
        &[0.0, 9.99, 10.0, 19.99, 20.0, 50.0],
        MapScale::Breaks(vec![10.0, 20.0]),
    );
    assert!(
        alike(found[0], found[1]) && alike(found[2], found[3]) && alike(found[4], found[5]),
        "{found:?}"
    );
    assert!(
        !alike(found[1], found[2]) && !alike(found[3], found[4]),
        "{found:?}"
    );
}

/// `MAP-011`: two classes of the same width are 1 to 50 and 51 to 100; two of the same number of
/// values are the lower and the upper two.
#[test]
fn map011_classes_have_the_same_width_or_the_same_number() {
    let values = [0.0, 10.0, 20.0, 100.0];
    let even = classed(&values, MapScale::Even(2));
    assert!(
        alike(even[0], even[1]) && alike(even[1], even[2]) && !alike(even[2], even[3]),
        "{even:?}"
    );
    let parts = classed(&values, MapScale::Quantiles(2));
    assert!(
        alike(parts[0], parts[1]) && alike(parts[2], parts[3]) && !alike(parts[1], parts[2]),
        "{parts:?}"
    );
}

/// `MAP-011`: nine classes at most, colored from low to high.
#[test]
fn map011_nine_classes_go_from_low_to_high() {
    let values: Vec<f64> = (0..9).map(f64::from).collect();
    let found = classed(&values, MapScale::Even(9));
    for pair in found.windows(2) {
        assert!(!alike(pair[0], pair[1]), "{found:?}");
        // The color for low values has more red than the one for high values.
        assert!(pair[0][0] >= pair[1][0], "{found:?}");
    }
    let values: Vec<f64> = (0..10).map(f64::from).collect();
    for scale in [
        MapScale::Even(10),
        MapScale::Quantiles(10),
        MapScale::Breaks((1..10).map(f64::from).collect()),
        MapScale::Diverging {
            middle: 5.0,
            steps: 5,
        },
    ] {
        let spec = two()
            .values("V", [("a", 1.0), ("b", 9.0)])
            .scale(scale.clone());
        if MapState::new("map", spec).is_ok() {
            let mut all = classed(&values, scale);
            all.sort_unstable();
            all.dedup();
            assert!(all.len() <= 9, "{all:?}");
        }
    }
}

/// `MAP-011`: from the middle to both sides.
#[test]
fn map011_a_diverging_scale_has_two_sides() {
    let values = [-100.0, -10.0, 10.0, 100.0];
    let found = classed(
        &values,
        MapScale::Diverging {
            middle: 0.0,
            steps: 2,
        },
    );
    for (at, a) in found.iter().enumerate() {
        for b in &found[at + 1..] {
            assert!(!alike(*a, *b), "{found:?}");
        }
    }
    let far = |a: [u8; 4], b: [u8; 4]| (0..3).map(|i| i32::from(a[i].abs_diff(b[i]))).sum::<i32>();
    assert!(
        far(found[0], found[3]) > far(found[1], found[2]),
        "the ends differ most: {found:?}"
    );
}

/// `MAP-012`.
#[test]
fn map012_a_region_without_a_value_has_a_color_of_its_own() {
    let mut values: Vec<_> = (0..9).map(|v| Some(f64::from(v))).collect();
    values.push(None);
    for scale in [
        MapScale::Even(9),
        MapScale::Quantiles(3),
        MapScale::Diverging {
            middle: 4.0,
            steps: 4,
        },
    ] {
        let found = classed_or_not(&values, scale);
        for class in &found[..9] {
            assert!(!alike(*class, found[9]), "{found:?}");
        }
    }
}

/// `MAP-014`: a region of a tenth of a degree is 0.2 points wide in this view; as a dot it can be
/// seen, and next to it a region of 20 degrees keeps its shape.
#[test]
fn map014_a_tiny_region_is_a_dot() {
    let image = |tiny: bool| {
        let mut all = vec![square("a", [-60.0, 7.0], 10.0)];
        if tiny {
            all.push(square("t", [60.0, 7.0], 0.05));
        }
        let spec = MapSpec::new("Own", MapShapes::new(all).unwrap());
        paint(&mut bare(spec.values(
            "V",
            if tiny {
                vec![("a", 1.0), ("t", 1.0)]
            } else {
                vec![("a", 1.0)]
            },
        )))
    };
    let changed = image(true).changed(&image(false));
    assert!(changed.len() >= 4, "{} pixels", changed.len());
    let (x, y) = spot(two(), None, [60.0, 7.0]);
    for at in changed {
        assert!(
            (at.0 as f64 - x).hypot(at.1 as f64 - y) < 14.0,
            "{at:?} is not at the region"
        );
    }
}

/// The pixels that places and connections change, left and right of the middle.
fn halves(spec: &MapSpec, places: Vec<MapPlace>, links: Vec<MapLink>) -> [Vec<(usize, usize)>; 2] {
    let with = spec.clone().places("P", places).links("L", links);
    let image = paint(&mut bare(with));
    let changed = image.changed(&paint(&mut bare(spec.clone())));
    let (left, right) = changed.into_iter().partition(|at| at.0 < image.width / 2);
    [left, right]
}

/// `MAP-013`: four times the value is four times the area.
#[test]
fn map013_the_area_of_a_circle_follows_its_value() {
    let places = vec![
        MapPlace::new("a", "A", [-90.0, 50.0]).value(100.0),
        MapPlace::new("b", "B", [90.0, 50.0]).value(25.0),
    ];
    let [large, small] = halves(&two(), places, vec![]);
    close(large.len() as f64 / small.len() as f64, 4.0, 0.7);
    let places = vec![
        MapPlace::new("a", "A", [-90.0, 50.0]).value(1e9),
        MapPlace::new("b", "B", [90.0, 50.0]).value(1e-9),
    ];
    assert!(
        !halves(&two(), places, vec![])[1].is_empty(),
        "the smallest can be seen"
    );
}

/// `MAP-013`: twice the value is twice the width, measured in the middle of each line.
#[test]
fn map013_the_width_of_a_line_follows_its_value() {
    let ends = || {
        [("a", -120.0), ("b", -40.0), ("c", 40.0), ("d", 120.0)]
            .map(|(key, x)| MapPlace::new(key, key, [x, 0.0]))
            .to_vec()
    };
    let empty = MapSpec::new(
        "Own",
        MapShapes::new(vec![square("z", [7.0, 70.0], 3.0)]).unwrap(),
    );
    let widths = |one: f64, other: f64| {
        let links = vec![
            MapLink::new("l", "a", "b").value(one),
            MapLink::new("m", "c", "d").value(other),
        ];
        halves(&empty, ends(), links).map(|all| {
            let (from, to) = all
                .iter()
                .fold((usize::MAX, 0), |(a, b), at| (a.min(at.0), b.max(at.0)));
            all.iter()
                .filter(|at| at.0 == usize::midpoint(from, to))
                .count()
        })
    };
    let [wide, narrow] = widths(100.0, 50.0);
    close(wide as f64 / narrow as f64, 2.0, 0.35);
    assert!(widths(1e9, 1e-9)[1] > 0, "the smallest can be seen");
}

/// `MAP-013`: from 60 degrees west to 60 degrees east along 50 degrees north the shortest way has
/// its middle at atan(tan 50° / cos 60°) = 67.2 degrees north.
#[test]
fn map013_a_line_takes_the_shortest_way() {
    let empty = MapSpec::new(
        "Own",
        MapShapes::new(vec![square("z", [7.0, -60.0], 3.0)]).unwrap(),
    );
    let drawn = |from: [f64; 2], to: [f64; 2], at: [f64; 2]| {
        let places = vec![MapPlace::new("a", "A", from), MapPlace::new("b", "B", to)];
        let with = empty
            .clone()
            .places("P", places)
            .links("L", vec![MapLink::new("l", "a", "b").value(1.0)]);
        let (x, y) = spot(empty.clone(), None, at);
        let at = (x as usize, y as usize);
        !alike(
            paint(&mut bare(with)).at(at),
            paint(&mut bare(empty.clone())).at(at),
        )
    };
    let (west, east) = ([-60.0, 50.0], [60.0, 50.0]);
    assert!(drawn(west, east, [0.0, 67.2]));
    assert!(!drawn(west, east, [0.0, 50.0]));
    // Over the edge of the map, not once around the earth.
    assert!(!drawn([160.0, 0.0], [-160.0, 0.0], [0.0, 0.0]));
    assert!(drawn([160.0, 0.0], [-160.0, 0.0], [172.0, 0.0]));
}

/// `MAP-016`: the legend names the limits of the classes and what lines mean.
#[test]
fn map016_the_legend_names_classes_and_lines() {
    let places = vec![
        MapPlace::new("p", "P", [0.0, 50.0]).value(64.0),
        MapPlace::new("q", "Q", [50.0, 50.0]),
    ];
    let spec = two()
        .values("Sales", [("a", 5.0), ("b", 35.0)])
        .scale(MapScale::Breaks(vec![11.0, 22.0]))
        .places("Branches", places)
        .links("Deliveries", vec![MapLink::new("l", "p", "q").value(3.0)]);
    assert_says(
        &said(&mut with_legend(spec)),
        &["11", "22", "Branches", "Deliveries"],
    );
}

fn with_far_place() -> MapSpec {
    let places = vec![
        MapPlace::new("syd", "Sydney", [151.0, -34.0]).value(7.0),
        MapPlace::new("ber", "Berlin", [13.4, 52.5]).value(33.0),
        MapPlace::new("par", "Paris", [2.3, 48.9]).value(55.0),
    ];
    let links = vec![
        MapLink::new("l", "ber", "par").value(2.0),
        MapLink::new("m", "par", "ber").value(6.0),
    ];
    europe()
        .places("Branches", places)
        .links("Deliveries", links)
}

/// Opens the table and gives its texts with their distance from the top.
fn rows(rt: &mut Rt) -> Vec<(String, f32)> {
    enter(rt);
    press(rt, Key::Text("t".into()));
    assert!(rt.state.map.shows_table());
    let elements = rt.elements().into_iter();
    elements
        .filter_map(|e| Some((e.text?, e.rect[1])))
        .collect()
}

fn height_of(rows: &[(String, f32)], name: &str) -> f32 {
    let found = rows.iter().find(|(text, _)| text.contains(name));
    found
        .unwrap_or_else(|| panic!("{name} is not in {rows:#?}"))
        .1
}

/// `MAP-017`, J2.1: Sydney lies outside of Europe: counted in a note and in the table.
#[test]
fn map017_what_is_not_on_the_map_is_counted_and_in_the_table() {
    let mut rt = with_legend(with_far_place());
    assert_counts(&said(&mut rt), &MapMessages::default().off_map, 1);
    assert!(
        filled(
            &said(&mut with_legend(europe())),
            &MapMessages::default().off_map
        )
        .is_empty()
    );
    let rows = rows(&mut rt);
    height_of(&rows, "Sydney");
}

/// `MAP-017`: a region and a connection outside of Europe are counted as well. Whether each kind
/// has a number of its own is not said, so the sum counts.
#[test]
fn map017_regions_and_connections_off_the_map_are_counted() {
    let counted = |spec: MapSpec| -> usize {
        let notes = filled(
            &said(&mut with_legend(spec)),
            &MapMessages::default().off_map,
        );
        let notes: BTreeSet<String> = notes.into_iter().collect();
        let numbers = notes
            .iter()
            .flat_map(|note| note.split(|c: char| !c.is_ascii_digit()));
        numbers.filter_map(|n| n.parse::<usize>().ok()).sum()
    };
    let far = || {
        vec![
            MapPlace::new("syd", "Sydney", [151.0, -34.0]).value(7.0),
            MapPlace::new("mel", "Melbourne", [145.0, -38.0]).value(5.0),
        ]
    };
    let places = || europe().places("Branches", far());
    assert_eq!(counted(places()), 2, "two places");
    let links = vec![MapLink::new("l", "syd", "mel").value(2.0)];
    assert_eq!(
        counted(places().links("Deliveries", links)),
        3,
        "two places and their connection"
    );
    let values = || europe().values("Sales", [("DE", 420.0), ("AU", 8.0)]);
    assert_eq!(counted(values()), 1, "a region");
    height_of(&rows(&mut with_legend(values())), "Australia");
}

/// `MAP-036`, J2.1: countries, places, connections, each from the highest to the lowest.
#[test]
fn map036_the_table_has_every_item_in_order() {
    let mut rt = bare(with_far_place());
    let rows = rows(&mut rt);
    let wanted = ["420", "310", "120", "55", "33", "7", "6", "2"];
    let places: Vec<f32> = wanted
        .iter()
        .map(|value| {
            let found = rows.iter().find(|(text, _)| plain(text) == *value);
            found
                .unwrap_or_else(|| panic!("{value} is not in {rows:#?}"))
                .1
        })
        .collect();
    assert!(places.is_sorted_by(|a, b| a < b), "{places:?}");
    let order: Vec<f32> = ["Germany", "France", "Poland", "Paris", "Berlin", "Sydney"]
        .iter()
        .map(|name| height_of(&rows, name))
        .collect();
    assert!(order.is_sorted_by(|a, b| a < b), "{order:?}");
    // Norway has no value and is marked so.
    let norway = height_of(&rows, "Norway");
    let none = MapMessages::default().no_value;
    assert!(
        rows.iter()
            .any(|(text, y)| text.contains(&none) && (y - norway).abs() < 8.0),
        "{rows:#?}"
    );
    assert!(matches!(
        rt.state.events[..],
        [MapEvent::TableToggled(true)]
    ));
    press(&mut rt, Key::Text("t".into()));
    assert!(!rt.state.map.shows_table());
    assert!(matches!(
        rt.state.events[1..],
        [MapEvent::TableToggled(false)]
    ));
}

/// `MAP-030`, `MAP-036`: a long table scrolls by keyboard.
#[test]
fn map030_the_keys_scroll_a_long_table() {
    let world = MapShapes::world();
    let values: Vec<_> = world
        .regions()
        .iter()
        .enumerate()
        .map(|(i, r)| (r.id.as_str().to_owned(), 1e6 - i as f64))
        .collect();
    let (first, last) = (
        world.regions()[0].title.clone(),
        world.regions()[241].title.clone(),
    );
    let mut rt = bare(MapSpec::new("All", world).values("V", values));
    let top = rows(&mut rt);
    let seen = |rows: &[(String, f32)], name: &str| {
        rows.iter()
            .any(|(text, y)| text == name && (0.0..400.0).contains(y))
    };
    assert!(seen(&top, &first) && !seen(&top, &last), "{top:?}");
    let shown = |rt: &mut Rt| -> Vec<(String, f32)> {
        rt.elements()
            .into_iter()
            .filter_map(|e| Some((e.text?, e.rect[1])))
            .collect()
    };
    press(&mut rt, Key::End);
    assert!(seen(&shown(&mut rt), &last));
    press(&mut rt, Key::Home);
    assert!(seen(&shown(&mut rt), &first));
    press(&mut rt, Key::PageDown);
    assert!(!seen(&shown(&mut rt), &first));
    press(&mut rt, Key::PageUp);
    assert!(seen(&shown(&mut rt), &first));
}

fn enter(rt: &mut Rt) {
    focus(rt, |a: &Atlas| a.map.selected().is_some());
    rt.state.events.clear();
}

/// What was reported since the last call.
fn events(rt: &mut Rt) -> Vec<MapEvent> {
    std::mem::take(&mut rt.state.events)
}

/// `MAP-030`: one stop of the Tab key, however many items there are.
#[test]
fn map030_the_map_is_one_stop() {
    let mut rt = bare(with_far_place());
    let mut stops = BTreeSet::new();
    for _ in 0..6 {
        press(&mut rt, Key::Tab);
        stops.insert(focused(&rt));
    }
    stops.remove("");
    assert_eq!(stops.len(), 1, "{stops:?}");
}

/// `MAP-030`, `MAP-031`, `MAP-038`, J1.2 and J1.3: selecting, activating and clearing by key.
#[test]
fn map030_map031_map038_the_keys_select_activate_and_clear() {
    let mut rt = bare(europe());
    enter(&mut rt);
    let _ = heard(&mut rt);
    let chosen = |rt: &mut Rt, key: Key, wanted: &str| {
        press(rt, key.clone());
        assert_eq!(rt.state.map.selected(), Some(region(wanted)), "{key:?}");
        let all = events(rt);
        assert!(
            matches!(&all[..], [MapEvent::Selected(Some(item))] if *item == region(wanted)),
            "{key:?}: {all:?}"
        );
    };
    let fresh = new_texts(&mut rt, |rt| press(rt, Key::Home));
    assert_eq!(rt.state.map.selected(), Some(region("DE")));
    assert_says(&fresh, &["Germany", "420"]);
    assert_says(&heard(&mut rt), &["Germany", "420"]);
    let first = events(&mut rt);
    assert!(
        matches!(&first[..], [MapEvent::Selected(Some(item))] if *item == region("DE")),
        "{first:?}"
    );

    chosen(&mut rt, Key::Text("n".into()), "FR");
    assert_says(&heard(&mut rt), &["France", "310"]);
    chosen(&mut rt, Key::Text("p".into()), "DE");
    chosen(&mut rt, Key::PageDown, "FR");
    chosen(&mut rt, Key::PageUp, "DE");
    chosen(&mut rt, Key::Right, "PL");
    chosen(&mut rt, Key::Left, "DE");
    chosen(&mut rt, Key::Left, "FR");
    chosen(&mut rt, Key::End, "PL");
    press(&mut rt, Key::Enter);
    let all = events(&mut rt);
    assert!(
        matches!(&all[..], [MapEvent::Activated(item)] if *item == region("PL")),
        "{all:?}"
    );
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.map.selected(), None);
    let all = events(&mut rt);
    assert!(matches!(all[..], [MapEvent::Selected(None)]), "{all:?}");
}

/// `MAP-030`, `MAP-035`, J1.4: the keys for zoom and place, and nothing at the edge.
#[test]
fn map030_map035_the_keys_zoom_and_move_within_the_edge() {
    let mut rt = bare(europe());
    enter(&mut rt);
    let whole = rt.state.map.viewport();
    close(whole.zoom, 1.0, 1e-9);
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    // At the whole extent there is nothing farther away.
    press(&mut rt, Key::Text("-".into()));
    assert!(near(&rt.state.map.viewport(), &whole));
    assert!(events(&mut rt).is_empty());

    press(&mut rt, Key::Text("+".into()));
    let closer = rt.state.map.viewport();
    assert!(closer.zoom > 1.0);
    let all = events(&mut rt);
    assert!(
        matches!(&all[..], [MapEvent::ViewChanged(view)] if near(view, &closer)),
        "{all:?}"
    );
    press_with(&mut rt, Key::Right, shift);
    let east = rt.state.map.viewport();
    assert!(east.center[0] > closer.center[0]);
    assert!(matches!(events(&mut rt)[..], [MapEvent::ViewChanged(_)]));
    press_with(&mut rt, Key::Up, shift);
    assert!(rt.state.map.viewport().center[1] > east.center[1]);

    for _ in 0..60 {
        press_with(&mut rt, Key::Right, shift);
    }
    events(&mut rt);
    let edge = rt.state.map.viewport();
    press_with(&mut rt, Key::Right, shift);
    assert!(near(&rt.state.map.viewport(), &edge));
    assert!(events(&mut rt).is_empty(), "at the edge nothing happens");

    for _ in 0..40 {
        press(&mut rt, Key::Text("+".into()));
    }
    close(rt.state.map.viewport().zoom, 32.0, 1e-6);
    events(&mut rt);
    press(&mut rt, Key::Text("+".into()));
    close(rt.state.map.viewport().zoom, 32.0, 1e-6);
    assert!(events(&mut rt).is_empty());
    press(&mut rt, Key::Text("0".into()));
    assert!(near(&rt.state.map.viewport(), &whole));
    assert!(matches!(events(&mut rt)[..], [MapEvent::ViewChanged(_)]));
}

/// `MAP-035`: what the host sets stays within the bounds too.
#[test]
fn map035_the_host_cannot_leave_the_bounds() {
    let mut rt = bare(two());
    for (center, zoom) in [
        ([0.0, 0.0], 1000.0),
        ([0.0, 0.0], 0.01),
        ([179.0, 89.0], 2.0),
        ([-500.0, -500.0], 4.0),
        ([f64::NAN, 0.0], 2.0),
        ([0.0, 0.0], f64::NAN),
    ] {
        rt.state.map.set_viewport(MapViewport { center, zoom });
        settle(&mut rt);
        let view = rt.state.map.viewport();
        assert!((1.0..=32.0).contains(&view.zoom), "{view:?}");
        assert!(
            view.center[0].abs() <= 180.0 && view.center[1].abs() <= 90.0,
            "{view:?}"
        );
    }
    rt.state.map.show_all();
    settle(&mut rt);
    close(rt.state.map.viewport().zoom, 1.0, 1e-9);
}

/// `MAP-035`: the host gets no farther than the keys do: both stop at the edge.
#[test]
fn map035_the_host_gets_as_far_as_the_keys() {
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    let start = || {
        let mut rt = bare(two());
        enter(&mut rt);
        rt.state.map.set_viewport(MapViewport {
            center: [0.0, 0.0],
            zoom: 2.0,
        });
        settle(&mut rt);
        rt
    };
    // Along the equator and along the meridian of 0 degrees one direction does not touch the other.
    for (key, axis, beyond) in [
        (Key::Right, 0, [179.0, 0.0]),
        (Key::Left, 0, [-179.0, 0.0]),
        (Key::Up, 1, [0.0, 89.0]),
        (Key::Down, 1, [0.0, -89.0]),
    ] {
        let mut rt = start();
        for _ in 0..60 {
            press_with(&mut rt, key.clone(), shift);
        }
        let edge = rt.state.map.viewport().center[axis].abs();
        assert!(edge > 1.0, "{key:?} moves the map");
        let mut rt = start();
        rt.state.map.set_viewport(MapViewport {
            center: beyond,
            zoom: 2.0,
        });
        settle(&mut rt);
        let found = rt.state.map.viewport().center[axis].abs();
        assert!(
            found <= edge + 0.5,
            "{beyond:?}: {found} instead of {edge} degrees"
        );
    }
}

/// `MAP-031`: at a zoom of 8 the window has about 45 by 25 degrees of the world.
#[test]
fn map031_a_selected_item_is_brought_into_view() {
    let values = [("DE", 9.0), ("NZ", 1.0)];
    let mut rt = bare(MapSpec::new("Far", MapShapes::world()).values("V", values));
    enter(&mut rt);
    rt.state.map.set_viewport(MapViewport {
        center: [-60.0, 0.0],
        zoom: 8.0,
    });
    settle(&mut rt);
    for (key, [x, y]) in [(Key::Home, [10.4, 51.1]), (Key::End, [173.0, -41.5])] {
        press(&mut rt, key);
        let view = rt.state.map.viewport();
        close(view.zoom, 8.0, 1e-6);
        assert!(
            (view.center[0] - x).abs() < 30.0 && (view.center[1] - y).abs() < 20.0,
            "{view:?}"
        );
    }
}

/// `MAP-032`, J3.1, J3.2: country, country again, circle, and a country without a value.
#[test]
fn map032_a_press_selects_and_a_second_one_activates() {
    let mut rt = bare(europe());
    let france = aim(europe(), [2.5, 47.0]);
    click_at(&mut rt, france);
    assert_eq!(rt.state.map.selected(), Some(region("FR")));
    let all = events(&mut rt);
    assert!(
        matches!(&all[..], [MapEvent::Selected(Some(item))] if *item == region("FR")),
        "{all:?}"
    );
    click_at(&mut rt, france);
    let all = events(&mut rt);
    assert!(
        matches!(&all[..], [MapEvent::Activated(item)] if *item == region("FR")),
        "{all:?}"
    );
    assert_eq!(rt.state.map.selected(), Some(region("FR")));

    let mut rt = bare(europe());
    click_at(&mut rt, aim(europe(), [-3.7, 40.4]));
    assert_eq!(rt.state.map.selected(), None, "Spain has no value");
    assert!(events(&mut rt).is_empty());

    let place = MapPlace::new("p", "P", [2.5, 47.0]).value(1.0);
    let mut rt = bare(europe().places("Branches", vec![place]));
    click_at(&mut rt, france);
    assert_eq!(rt.state.map.selected(), Some(MapItem::Place(id("p"))));
}

/// `MAP-032`: 11 points from the middle count for a small circle, 15 points do not.
#[test]
fn map032_a_press_beside_a_small_circle_counts() {
    let small = [-90.0, 7.0];
    let spec = two().places(
        "P",
        vec![
            MapPlace::new("p", "P", small).value(0.001),
            MapPlace::new("q", "Q", [120.0, 7.0]).value(1e6),
        ],
    );
    let (x, y) = aim(two(), small);
    for (dx, dy) in [(11.0, 0.0), (0.0, -11.0), (-7.5, 7.5)] {
        let mut rt = bare(spec.clone());
        click_at(&mut rt, (x + dx, y + dy));
        assert_eq!(
            rt.state.map.selected(),
            Some(MapItem::Place(id("p"))),
            "{dx}, {dy}"
        );
    }
    let mut rt = bare(spec);
    click_at(&mut rt, (x + 15.0, y));
    assert_eq!(rt.state.map.selected(), None);
}

fn closer(spec: MapSpec, zoom: f64) -> Rt {
    let mut rt = bare(spec);
    rt.state.map.set_viewport(MapViewport {
        center: [7.0, 7.0],
        zoom,
    });
    settle(&mut rt);
    events(&mut rt);
    rt
}

/// `MAP-033`, J3.2: the place under the pointer goes with it, and one event comes at the end.
#[test]
fn map033_a_drag_moves_the_map_and_is_reported_once() {
    let mut rt = closer(two(), 4.0);
    let before = rt.state.map.viewport();
    let at = spot(two(), Some(before), [3.0, 3.0]);
    let (x, y) = ((at.0 / 2.0) as f32, (at.1 / 2.0) as f32);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    for step in 1..=10_u8 {
        rt.pointer_move(x + f32::from(step) * 6.0, y + f32::from(step) * 4.0);
        rt.frame(1.0 / 60.0);
    }
    assert!(events(&mut rt).is_empty(), "nothing is reported on the way");
    rt.pointer_up(x + 60.0, y + 40.0);
    settle(&mut rt);
    let after = rt.state.map.viewport();
    let all = events(&mut rt);
    assert!(
        matches!(&all[..], [MapEvent::ViewChanged(view)] if near(view, &after)),
        "{all:?}"
    );
    assert_eq!(rt.state.map.selected(), None, "a drag selects nothing");
    let moved = spot(two(), Some(after), [3.0, 3.0]);
    close(moved.0 - at.0, 120.0, 4.0);
    close(moved.1 - at.1, 80.0, 4.0);
}

/// `MAP-033`: the system takes the touch away.
#[test]
fn map033_a_cancelled_drag_leaves_no_change() {
    let mut rt = closer(two(), 4.0);
    let before = rt.state.map.viewport();
    rt.touch(1, TouchPhase::Started, 300.0, 200.0, 1.0);
    for step in 1..=10_u8 {
        rt.touch(
            1,
            TouchPhase::Moved,
            300.0 - f32::from(step) * 8.0,
            200.0,
            1.0 + f64::from(step) / 60.0,
        );
        rt.frame(1.0 / 60.0);
    }
    assert!(
        !near(&rt.state.map.viewport(), &before),
        "the map follows the finger"
    );
    rt.touch(1, TouchPhase::Cancelled, 220.0, 200.0, 1.3);
    settle(&mut rt);
    assert!(near(&rt.state.map.viewport(), &before));
    assert!(events(&mut rt).is_empty());
}

/// `MAP-034`: without the focus the wheel leaves the map; after a press or with a modifier it zooms,
/// and the place under the pointer stays.
#[test]
fn map034_the_wheel_zooms_at_the_pointer() {
    let turn = || WheelEvent::new(0.0, 40.0);
    let mut rt = closer(two(), 4.0);
    let before = rt.state.map.viewport();
    let at = spot(two(), Some(before), [14.0, 10.0]);
    let point = ((at.0 / 2.0) as f32, (at.1 / 2.0) as f32);
    rt.pointer_move(point.0, point.1);
    rt.wheel_event(turn().at(point.0, point.1));
    settle(&mut rt);
    assert!(near(&rt.state.map.viewport(), &before));

    let held = Mods {
        cmd: true,
        ctrl: true,
        ..Mods::default()
    };
    rt.wheel_event(turn().at(point.0, point.1).mods(held));
    settle(&mut rt);
    let after = rt.state.map.viewport();
    assert!((after.zoom - before.zoom).abs() > 0.01, "{after:?}");
    let now = spot(two(), Some(after), [14.0, 10.0]);
    close(now.0, at.0, 4.0);
    close(now.1, at.1, 4.0);

    enter(&mut rt);
    rt.wheel_event(turn().at(point.0, point.1));
    settle(&mut rt);
    assert!((rt.state.map.viewport().zoom - after.zoom).abs() > 0.01);
}

/// `MAP-037`, J1.1: the description has the number of countries with a value, the highest and the
/// lowest value, and how many have none.
#[test]
fn map037_the_description_sums_the_map_up() {
    let mut rt = bare(europe());
    let told: Vec<String> = nodes(&mut rt)
        .into_iter()
        .flat_map(|node| {
            ["name", "description", "value"].map(|part| node[part].as_str().map(str::to_owned))
        })
        .flatten()
        .collect();
    let whole = told.iter().find(|text| {
        ["Germany", "420", "120"]
            .iter()
            .all(|word| text.contains(word))
    });
    let whole = whole.unwrap_or_else(|| panic!("no description in {told:#?}"));
    let numbers: Vec<&str> = whole.split(|c: char| !c.is_ascii_digit()).collect();
    assert!(numbers.contains(&"3") && numbers.contains(&"1"), "{whole}");
}

/// `MAP-038`: what the host does is no event.
#[test]
fn map038_the_host_can_select_without_an_event() {
    let mut rt = bare(europe());
    assert!(rt.state.map.select(Some(&region("FR"))));
    settle(&mut rt);
    assert_eq!(rt.state.map.selected(), Some(region("FR")));
    assert!(!rt.state.map.select(Some(&region("nowhere"))));
    assert!(rt.state.map.select(None));
    rt.state.map.set_table(true);
    settle(&mut rt);
    assert!(rt.state.map.shows_table());
    assert!(events(&mut rt).is_empty());
}

/// `MAP-039`, J4.1.
#[test]
fn map039_new_values_and_names_keep_view_and_selection() {
    let mut rt = bare(europe());
    rt.state.map.select(Some(&region("FR")));
    rt.state.map.set_viewport(MapViewport {
        center: [5.0, 48.0],
        zoom: 4.0,
    });
    settle(&mut rt);
    let before = rt.state.map.viewport();
    let german = MapShapes::world().renamed(MapShapes::german_name);
    let spec = MapSpec::new("Umsatz", german)
        .extent(MapExtent::EUROPE)
        .values("Umsatz", [("FR", 7.0), ("DE", 9.0)]);
    rt.state.map.set_spec(spec).unwrap();
    settle(&mut rt);
    assert!(near(&rt.state.map.viewport(), &before));
    assert_eq!(rt.state.map.selected(), Some(region("FR")));
    enter(&mut rt);
    let fresh = new_texts(&mut rt, |rt| press(rt, Key::Home));
    assert_says(&fresh, &["Deutschland", "9"]);
}

/// Two fingers go from `from` to `to` in ten steps.
fn two_fingers(rt: &mut Rt, from: [(f32, f32); 2], to: [(f32, f32); 2]) {
    let mut time = 1.0;
    for (finger, at) in from.iter().enumerate() {
        rt.touch(finger as u64 + 1, TouchPhase::Started, at.0, at.1, time);
    }
    rt.frame(1.0 / 60.0);
    for step in 1..=10_u8 {
        time += 1.0 / 60.0;
        let part = f32::from(step) / 10.0;
        for finger in 0..2 {
            let (a, b) = (from[finger], to[finger]);
            let at = (a.0 + (b.0 - a.0) * part, a.1 + (b.1 - a.1) * part);
            rt.touch(finger as u64 + 1, TouchPhase::Moved, at.0, at.1, time);
        }
        rt.frame(1.0 / 60.0);
    }
    for (finger, at) in to.iter().enumerate() {
        rt.touch(finger as u64 + 1, TouchPhase::Ended, at.0, at.1, time + 0.2);
    }
    settle(rt);
}

/// The top of what stands below the map in the page.
fn below(rt: &Rt) -> f32 {
    crate::support::rect(rt, "rest")[1]
}

/// `MAP-040`, J3.3: two fingers apart zoom around the place between them, and the page stays.
#[test]
fn map040_two_fingers_zoom_around_the_place_between_them() {
    let mut rt = open(two(), |app| app.page = true);
    rt.state.map.set_viewport(MapViewport {
        center: [7.0, 7.0],
        zoom: 2.0,
    });
    settle(&mut rt);
    events(&mut rt);
    let before = rt.state.map.viewport();
    let at = spot(two(), Some(before), [20.0, 12.0]);
    let (x, y) = ((at.0 / 2.0) as f32, (at.1 / 2.0) as f32);
    let page = below(&rt);
    two_fingers(
        &mut rt,
        [(x - 40.0, y), (x + 40.0, y)],
        [(x - 80.0, y), (x + 80.0, y)],
    );
    let after = rt.state.map.viewport();
    // Twice as far apart is twice as large; the first steps may count for the start of the gesture.
    close(after.zoom / before.zoom, 2.0, 0.3);
    let now = spot(two(), Some(after), [20.0, 12.0]);
    close(now.0, at.0, 8.0);
    close(now.1, at.1, 8.0);
    close(f64::from(below(&rt)), f64::from(page), 0.5);
    assert!(matches!(events(&mut rt)[..], [MapEvent::ViewChanged(_)]));
    assert_eq!(rt.state.map.selected(), None);
}

/// `MAP-040`: two fingers in one direction, upwards and aside.
#[test]
fn map040_two_fingers_move_the_map_in_every_direction() {
    for (dx, dy) in [(0.0, -60.0), (0.0, 60.0), (60.0, 0.0), (-60.0, 30.0)] {
        let mut rt = open(two(), |app| app.page = true);
        rt.state.map.set_viewport(MapViewport {
            center: [7.0, 7.0],
            zoom: 4.0,
        });
        settle(&mut rt);
        let before = rt.state.map.viewport();
        let page = below(&rt);
        let from = [(260.0, 200.0), (340.0, 200.0)];
        two_fingers(&mut rt, from, from.map(|(x, y)| (x + dx, y + dy)));
        let after = rt.state.map.viewport();
        close(after.zoom, before.zoom, 0.05);
        let moved = [
            after.center[0] - before.center[0],
            after.center[1] - before.center[1],
        ];
        // The map goes with the fingers, so its middle goes the other way; north is up.
        assert!(
            dx == 0.0 || moved[0] * f64::from(dx) < 0.0,
            "{dx}, {dy}: {moved:?}"
        );
        assert!(
            dy == 0.0 || moved[1] * f64::from(dy) > 0.0,
            "{dx}, {dy}: {moved:?}"
        );
        close(f64::from(below(&rt)), f64::from(page), 0.5);
    }
}

/// `MAP-040`, J3.3: a finger that rests reads, and selects nothing.
#[test]
fn map040_a_resting_finger_shows_name_and_value() {
    let mut rt = bare(europe());
    let (x, y) = aim(europe(), [2.5, 47.0]);
    let fresh = new_texts(&mut rt, |rt| {
        for step in 0..90_u8 {
            let phase = if step == 0 {
                TouchPhase::Started
            } else {
                TouchPhase::Moved
            };
            rt.touch(1, phase, x, y, 1.0 + f64::from(step) / 60.0);
            rt.frame(1.0 / 60.0);
        }
    });
    assert_says(&fresh, &["France", "310"]);
    rt.touch(1, TouchPhase::Ended, x, y, 2.6);
    settle(&mut rt);
    assert_eq!(rt.state.map.selected(), None);
    assert!(events(&mut rt).is_empty());
}

/// `MAP-041`, J3.3: one finger up scrolls the page, one aside moves the map.
#[test]
fn map041_one_finger_scrolls_the_page_or_moves_the_map() {
    let start = |scrolls: bool| {
        let mut rt = open(two(), |app| {
            app.page = true;
            app.scrolls = scrolls;
        });
        rt.state.map.set_viewport(MapViewport {
            center: [7.0, 7.0],
            zoom: 4.0,
        });
        settle(&mut rt);
        let (view, page) = (rt.state.map.viewport(), below(&rt));
        (rt, view, page)
    };
    let (mut rt, view, page) = start(true);
    swipe(&mut rt, (300.0, 300.0), (300.0, 180.0), 1.0);
    assert!(below(&rt) < page - 50.0, "the page scrolls");
    assert!(near(&rt.state.map.viewport(), &view), "the map stays");

    let (mut rt, view, page) = start(true);
    swipe(&mut rt, (300.0, 200.0), (200.0, 200.0), 1.0);
    close(f64::from(below(&rt)), f64::from(page), 0.5);
    assert!(
        rt.state.map.viewport().center[0] > view.center[0] + 1.0,
        "the map moves"
    );

    let (mut rt, view, page) = start(false);
    swipe(&mut rt, (300.0, 300.0), (300.0, 200.0), 1.0);
    close(f64::from(below(&rt)), f64::from(page), 0.5);
    assert!(
        rt.state.map.viewport().center[1] < view.center[1] - 1.0,
        "the map moves upwards"
    );
}

/// `MAP-042`: shapes of a frame of the world, and how often their boxes cover it.
#[test]
fn map042_a_frame_of_the_world_is_bounded() {
    let world = MapShapes::world();
    let values: Vec<_> = world
        .regions()
        .iter()
        .enumerate()
        .map(|(i, r)| (r.id.as_str().to_owned(), i as f64))
        .collect();
    let app = Atlas {
        map: MapState::new("map", MapSpec::new("All", world).values("V", values)).unwrap(),
        events: Vec::new(),
        kit: Kit::neutral(false),
        legend: false,
        page: false,
        scrolls: true,
    };
    // At a scale of 1 a pixel is a point.
    let mut rt = Runtime::new(app, view, (900.0, 640.0), Env::new(false, 1.0));
    settle(&mut rt);
    assert!(
        rt.instances.len() <= 20_000,
        "{} shapes",
        rt.instances.len()
    );
    let covered: f64 = rt
        .instances
        .iter()
        .map(|shape| {
            let [x, y, width, height] = shape.rect;
            let wide = (x + width).min(900.0) - x.max(0.0);
            let high = (y + height).min(640.0) - y.max(0.0);
            f64::from(wide.max(0.0)) * f64::from(high.max(0.0))
        })
        .sum();
    assert!(
        covered <= 8.0 * 900.0 * 640.0,
        "covers the view {} times",
        covered / (900.0 * 640.0)
    );
}

/// A strip whose north side goes up and down by 2 degrees every degree.
fn teeth() -> MapSpec {
    let mut ring = vec![[20.0, -10.0], [-20.0, -10.0]];
    for at in 0..20 {
        let x = f64::from(at) * 2.0 - 20.0;
        ring.extend([[x, 6.0], [x + 1.0, 6.0], [x + 1.0, 3.0], [x + 2.0, 3.0]]);
    }
    let region = MapRegion::new("a", "A").polygon(vec![ring]);
    MapSpec::new("Own", MapShapes::new(vec![region]).unwrap()).values("V", [("a", 1.0)])
}

/// The teeth, seen in this picture, stand where the data have them: each middle of a tooth is land
/// and each middle of a gap is sea.
fn check_teeth(image: &Image, view: &MapViewport) {
    let [left, right] = [-17.5, 18.5].map(|x| spot(teeth(), Some(*view), [x, 4.5]));
    let (land, sea) = {
        let under = spot(teeth(), Some(*view), [0.5, -3.0]);
        let over = spot(teeth(), Some(*view), [0.5, 12.0]);
        (
            image.at((under.0 as usize, under.1 as usize)),
            image.at((over.0 as usize, over.1 as usize)),
        )
    };
    assert!(!alike(land, sea));
    for at in 0..=36_u8 {
        // Along a parallel the plane is even.
        let x = left.0 + (right.0 - left.0) * f64::from(at) / 36.0;
        let found = image.at((x as usize, left.1 as usize));
        // A tooth goes from -18 to -17, the gap after it to -16. Its border may share the pixel.
        let far = |other: [u8; 4]| {
            (0..3)
                .map(|part| u32::from(found[part].abs_diff(other[part])))
                .sum::<u32>()
        };
        let tooth = at % 2 == 0;
        assert_eq!(far(land) < far(sea), tooth, "step {at}: {found:?}");
    }
}

/// `MAP-042`: a tooth of one degree is 2.3 points wide at this zoom. Its middle is 1.16 points from
/// both sides: the 0.8 that are allowed and the quarter of a point that a pixel is wide.
#[test]
fn map042_a_border_at_rest_is_true() {
    let mut rt = bare(teeth());
    rt.state.map.set_viewport(MapViewport {
        center: [0.0, 0.0],
        zoom: 1.6,
    });
    let image = paint(&mut rt);
    check_teeth(&image, &rt.state.map.viewport());
}

/// `MAP-042`: while the map is dragged at 3.2 times the size the middle is 2.3 points away: the 2
/// that are allowed and a quarter for the pixel.
#[test]
fn map042_a_dragged_border_is_nearly_true() {
    let mut rt = bare(teeth());
    rt.state.map.set_viewport(MapViewport {
        center: [0.0, 0.0],
        zoom: 3.2,
    });
    settle(&mut rt);
    rt.pointer_move(300.0, 200.0);
    rt.pointer_down(300.0, 200.0);
    for step in 1..=5_u8 {
        rt.pointer_move(300.0 + f32::from(step) * 6.0, 200.0);
        rt.frame(1.0 / 60.0);
    }
    let image = snap(&mut rt);
    let view = rt.state.map.viewport();
    rt.pointer_up(330.0, 200.0);
    check_teeth(&image, &view);
}

/// Security and data: titles are words, and no address is opened.
#[test]
fn map004_titles_are_shown_as_text() {
    let title = "<b>Loud</b> [x](https://example.org)";
    let mut rt = with_legend(MapSpec::new(title, MapShapes::world()).values("V", [("DE", 1.0)]));
    assert!(said(&mut rt).iter().any(|text| text.contains(title)));
    hover_at(&mut rt, (300.0, 200.0));
    drag(&mut rt, (300.0, 200.0), (350.0, 200.0));
    assert!(rt.take_url_requests().is_empty());
    assert!(says(&said(&mut rt), title));
}
