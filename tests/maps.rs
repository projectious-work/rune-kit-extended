//! Offline maps (`maps@v1`) without a window: journeys J1 to J4, foreign data and the cost of a
//! frame. It also writes pictures to `target/gallery/maps/`.

// Helpers of a test are test code too. A test may write its pictures and measure time.
#![allow(clippy::unwrap_used, clippy::disallowed_methods)]
#![cfg(feature = "maps")]

use std::path::Path;

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::map::{
    MapExtent, MapItem, MapLink, MapPlace, MapRegion, MapScale, MapShapes, MapSpec, MapViewport,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::time::Instant;
use rune_kit_extended::rune::{
    Cx, El, Env, Key, KeyEvent, Mods, Runtime, ScrollSpec, TouchPhase, col, el, row,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::map::{MapEvent, MapState, MapView};

struct App {
    map: MapState,
    events: Vec<MapEvent>,
    dark: bool,
    data: Loadable<()>,
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let kit = Kit::neutral(app.dark);
    let map = MapView::new(|a: &App| &a.map, |a: &mut App| &mut a.map)
        .format_value(|v| format!("{v} EUR"))
        .data(app.data.clone())
        .on_event(|a: &mut App, event, _| a.events.push(event))
        .build(app, &kit);
    col()
        .key("page")
        .w_full()
        .h_full()
        .fill(kit.c.bg_base)
        .padding(12.0)
        .child(row().grow(1.0).self_stretch().child(map).child(el().w(1.0)))
}

fn settle(rt: &mut Runtime<App>) {
    rt.invalidate();
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
}

fn run_in(map: MapState, dark: bool, size: (u32, u32)) -> Runtime<App> {
    let app = App {
        map,
        events: Vec::new(),
        dark,
        data: Loadable::Ready(()),
    };
    let size = (size.0 as f32, size.1 as f32);
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    // The sizes of the map are known after a layout and a second build.
    settle(&mut rt);
    settle(&mut rt);
    rt
}

const SIZE: (u32, u32) = (900, 640);

fn run(spec: MapSpec) -> Runtime<App> {
    run_in(MapState::new("map", spec).unwrap(), false, SIZE)
}

fn europe() -> MapSpec {
    let values = [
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
    let place = MapPlace::new;
    let link = MapLink::new;
    MapSpec::new("Sales by country", MapShapes::world())
        .extent(MapExtent::EUROPE)
        .values("Sales", values)
        .places(
            "Staff",
            vec![
                place("berlin", "Berlin", [13.4, 52.5]).value(120.0),
                place("madrid", "Madrid", [-3.7, 40.4]).value(30.0),
                place("oslo", "Oslo", [10.75, 59.9]).value(8.0),
                place("kiosk", "Kiosk", [2.35, 48.86]),
                place("sydney", "Sydney", [151.2, -33.9]).value(4.0),
            ],
        )
        .links(
            "Shipments",
            vec![
                link("south", "berlin", "madrid").value(80.0),
                link("north", "berlin", "oslo").value(20.0),
            ],
        )
}

fn world() -> MapSpec {
    let mut values = Vec::new();
    for (i, region) in MapShapes::world().regions().iter().enumerate() {
        if i % 9 != 0 {
            values.push((region.id.as_str().to_owned(), (i * 37 % 101) as f64));
        }
    }
    MapSpec::new("Customers", MapShapes::world())
        .scale(MapScale::Quantiles(5))
        .values("Customers", values)
}

fn change() -> MapSpec {
    let values = [
        ("US", 12.0),
        ("CA", 4.5),
        ("BR", -9.0),
        ("AR", -2.0),
        ("MX", 0.5),
        ("CO", 7.0),
    ];
    let scale = MapScale::Diverging {
        steps: 2,
        middle: 0.0,
    };
    MapSpec::new("Change in percent", MapShapes::world())
        .scale(scale)
        .values("Change", values)
}

fn key_with(rt: &mut Runtime<App>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key) {
    key_with(rt, key, Mods::default());
}

fn text(c: &str) -> Key {
    Key::Text(c.into())
}

fn click_at(rt: &mut Runtime<App>, at: [f32; 2]) {
    rt.pointer_move(at[0], at[1]);
    rt.pointer_down(at[0], at[1]);
    rt.pointer_up(at[0], at[1]);
    settle(rt);
}

fn focus(rt: &mut Runtime<App>) {
    press(rt, Key::Tab);
    for _ in 0..9 {
        if rt
            .elements()
            .iter()
            .any(|e| e.focused && e.key.as_deref() == Some("map/plot"))
        {
            break;
        }
        press(rt, Key::Tab);
    }
    rt.state.events.clear();
}

fn tree(rt: &mut Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

fn region(id: &str) -> MapItem {
    MapItem::Region(Id::new(id))
}

fn place(id: &str) -> MapItem {
    MapItem::Place(Id::new(id))
}

#[test]
fn j1_the_map_is_read_by_keyboard() {
    let mut rt = run(europe());
    let first = tree(&mut rt);
    for said in ["Sales by country", "application", "420 EUR", "Germany"] {
        assert!(first.contains(said), "{said}\n{first}");
    }
    focus(&mut rt);
    press(&mut rt, Key::Home);
    assert_eq!(rt.state.events, [MapEvent::Selected(Some(region("DE")))]);
    press(&mut rt, text("n"));
    assert_eq!(rt.state.map.selected(), Some(region("FR")));
    press(&mut rt, text("p"));
    press(&mut rt, Key::Enter);
    assert_eq!(
        rt.state.events.last(),
        Some(&MapEvent::Activated(region("DE")))
    );
    // Poland is east of Germany, Berlin lies between their middles.
    rt.state.events.clear();
    for _ in 0..3 {
        press(&mut rt, Key::Right);
    }
    assert!(
        rt.state
            .events
            .contains(&MapEvent::Selected(Some(region("PL")))),
        "{:?}",
        rt.state.events
    );
    press(&mut rt, Key::Escape);
    assert_eq!(rt.state.events.last(), Some(&MapEvent::Selected(None)));
    assert_eq!(rt.state.map.selected(), None);
}

#[test]
fn j1_zoom_and_pan_by_keyboard_and_buttons() {
    let mut rt = run(europe());
    focus(&mut rt);
    let shift = Mods {
        shift: true,
        ..Mods::default()
    };
    // The whole extent is shown, so there is nowhere to go.
    key_with(&mut rt, Key::Right, shift);
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    press(&mut rt, text("+"));
    let near = rt.state.map.viewport();
    assert_eq!(rt.state.events, [MapEvent::ViewChanged(near)]);
    assert!(near.zoom > 1.0);
    key_with(&mut rt, Key::Right, shift);
    assert!(rt.state.map.viewport().center[0] > near.center[0]);
    press(&mut rt, text("0"));
    assert_eq!(rt.state.map.viewport().zoom, 1.0);
    rt.click("map/toolbar/zoom-in");
    settle(&mut rt);
    assert!(rt.state.map.viewport().zoom > 1.0);
    // A selected item is brought into view.
    let far = MapViewport {
        center: [25.0, 62.0],
        zoom: 8.0,
    };
    assert!(rt.state.map.set_viewport(far));
    settle(&mut rt);
    focus(&mut rt);
    press(&mut rt, Key::Home);
    let [lon, lat] = rt.state.map.viewport().center;
    assert!(
        (lon - 10.0).abs() < 9.0 && (lat - 51.0).abs() < 7.0,
        "{lon} {lat}"
    );
}

#[test]
fn j2_the_table_has_every_value() {
    let mut rt = run(europe());
    focus(&mut rt);
    press(&mut rt, text("t"));
    assert_eq!(rt.state.events, [MapEvent::TableToggled(true)]);
    let table = tree(&mut rt);
    for said in [
        "column-header",
        "Germany",
        "420 EUR",
        "Greece",
        "No value",
        "Sydney",
        "Berlin – Madrid",
        "Shipments",
    ] {
        assert!(table.contains(said), "{said}\n{table}");
    }
    press(&mut rt, text("t"));
    assert!(tree(&mut rt).contains("application"));
}

/// The middle of the drawing.
fn surface(rt: &Runtime<App>) -> [f32; 4] {
    rt.presented("map/surface").unwrap().0
}

/// Where a place of the earth is, found by asking the map: it is brought to the middle.
fn center_on(rt: &mut Runtime<App>, center: [f64; 2], zoom: f64) -> [f32; 2] {
    rt.state.map.set_viewport(MapViewport { center, zoom });
    settle(rt);
    let [x, y, width, height] = surface(rt);
    [x + width / 2.0, y + height / 2.0]
}

#[test]
fn j3_a_click_selects_and_a_second_one_activates() {
    let mut rt = run(europe());
    let at = center_on(&mut rt, [3.0, 46.8], 4.0);
    click_at(&mut rt, at);
    assert_eq!(rt.state.events, [MapEvent::Selected(Some(region("FR")))]);
    click_at(&mut rt, at);
    assert_eq!(
        rt.state.events.last(),
        Some(&MapEvent::Activated(region("FR")))
    );
    let at = center_on(&mut rt, [13.4, 52.5], 4.0);
    click_at(&mut rt, at);
    assert_eq!(rt.state.map.selected(), Some(place("berlin")));
    // Halfway along the connection.
    let at = center_on(&mut rt, [6.55, 47.1], 6.0);
    click_at(&mut rt, at);
    assert!(rt.state.map.selected().is_some());
    // A country without a value is not part of what the map tells.
    let at = center_on(&mut rt, [33.0, 49.0], 4.0);
    click_at(&mut rt, at);
    assert_eq!(rt.state.map.selected(), None);
}

#[test]
fn j3_a_drag_moves_the_map_and_reports_once() {
    let mut rt = run(europe());
    let [x, y] = center_on(&mut rt, [10.0, 50.0], 4.0);
    let before = rt.state.map.viewport();
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    for step in 1..=10 {
        rt.pointer_move(x - 8.0 * step as f32, y);
        rt.frame(1.0 / 60.0);
    }
    assert!(rt.state.events.is_empty(), "{:?}", rt.state.events);
    rt.pointer_up(x - 80.0, y);
    settle(&mut rt);
    let after = rt.state.map.viewport();
    assert_eq!(rt.state.events, [MapEvent::ViewChanged(after)]);
    assert!(after.center[0] > before.center[0] + 1.0);
}

#[test]
fn j4_new_values_keep_view_and_selection() {
    let mut state = MapState::new("map", europe()).unwrap();
    assert!(state.select(Some(&region("IT"))));
    assert!(!state.select(Some(&region("UA"))));
    let near = MapViewport {
        center: [12.0, 43.0],
        zoom: 5.0,
    };
    assert!(state.set_viewport(near));
    let shown = state.viewport();
    state
        .set_spec(europe().values("Sales", [("IT", 5.0)]))
        .unwrap();
    assert_eq!(state.viewport(), shown);
    assert_eq!(state.selected(), Some(region("IT")));
    let refused = europe().values("Sales", [("Atlantis", 5.0)]);
    assert!(state.set_spec(refused).is_err());
    assert_eq!(state.selected(), Some(region("IT")));
    state.set_spec(world()).unwrap();
    assert_eq!(state.viewport().zoom, 1.0);
}

/// Shapes that a triangulation finds hard.
fn hostile() -> Vec<(&'static str, Vec<[f64; 2]>)> {
    let turn = std::f64::consts::TAU;
    let circle = |i: usize, of: usize, far: f64| {
        let angle = turn * i as f64 / of as f64;
        [far * angle.cos(), far * angle.sin()]
    };
    let comb = (0..9_999).flat_map(|i| {
        let x = -80.0 + i as f64 * 0.016;
        [[x, -40.0], [x + 0.008, 40.0]]
    });
    let noise = |i: u64| {
        let mixed = i.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let part = |shift: u32| f64::from((mixed >> shift) as u16) / 65_535.0;
        [part(0) * 170.0 - 85.0, part(24) * 80.0 - 40.0]
    };
    vec![
        // Each line crosses nearly every other one.
        (
            "star",
            (0..19_999)
                .map(|i| circle(i * 9_999, 19_999, 60.0))
                .collect(),
        ),
        ("comb", comb.chain([[80.0, 45.0], [-80.0, 45.0]]).collect()),
        ("noise", (0..20_000).map(noise).collect()),
        (
            "spiral",
            (0..20_000)
                .map(|i| circle(i, 200, 0.003 * i as f64))
                .collect(),
        ),
        ("point", vec![[5.0, 5.0]; 20_000]),
        (
            "line",
            (0..20_000).map(|i| [f64::from(i % 90), 0.0]).collect(),
        ),
    ]
}

#[test]
fn hostile_shapes_do_not_stop_the_window() {
    for (name, ring) in hostile() {
        let start = Instant::now();
        let shape = MapRegion::new("a", "A").polygon(vec![ring]);
        let shapes = MapShapes::new(vec![shape]);
        if let Ok(shapes) = shapes {
            let spec = MapSpec::new("Odd", shapes).values("V", [("a", 1.0)]);
            if let Ok(state) = MapState::new("map", spec) {
                let mut rt = run_in(state, false, SIZE);
                rt.state.map.select(Some(&region("a")));
                rt.invalidate();
                rt.frame(1.0 / 60.0);
            }
        }
        let took = start.elapsed();
        println!("{name}: {took:?}");
        // A debug build on a busy machine; what is refused or drawn takes a small part of it.
        assert!(took.as_secs() < 20, "{name}: {took:?}");
    }
}

#[test]
fn odd_titles_and_empty_maps_are_harmless() {
    let ring = vec![[0.0, 0.0], [9.0, 0.0], [9.0, 9.0], [0.0, 9.0]];
    let shape = MapRegion::new("a/../b", "x".repeat(10_000)).polygon(vec![ring]);
    let odd = MapSpec::new("Odd", MapShapes::new(vec![shape]).unwrap());
    let none = MapSpec::new("", MapShapes::new(Vec::new()).unwrap());
    for spec in [odd, none] {
        let mut rt = run(spec);
        focus(&mut rt);
        for key in [
            Key::Right,
            Key::End,
            Key::Enter,
            text("+"),
            text("t"),
            Key::End,
        ] {
            press(&mut rt, key);
        }
        let _ = tree(&mut rt);
    }
}

#[test]
fn moving_the_world_costs_little() {
    let mut rt = run(world());
    let near = |lon: f64| MapViewport {
        center: [lon, 20.0],
        zoom: 2.0,
    };
    let start = Instant::now();
    for step in 0..60 {
        rt.state.map.set_viewport(near(f64::from(step) / 4.0));
        rt.invalidate();
        rt.frame(1.0 / 60.0);
    }
    let frame = start.elapsed() / 60;
    println!("a frame of a moved world: {frame:?}");
    // Not optimized; the measured time of a release build is in the notes.
    assert!(frame.as_millis() < 400, "{frame:?}");
}

/// How many shapes a frame has, and how often their boxes cover the map. A renderer looks at every
/// point of each box, so both together say what a frame costs, on any computer.
fn work(rt: &Runtime<App>) -> (usize, f32) {
    let [width, height] = [SIZE.0 as f32, SIZE.1 as f32];
    let seen = |at: f32, long: f32, most: f32| (at + long).min(most) - at.max(0.0);
    let boxes = rt.instances.iter().map(|shape| {
        let [x, y, wide, high] = shape.rect;
        seen(x, wide, width).max(0.0) * seen(y, high, height).max(0.0)
    });
    (rt.instances.len(), boxes.sum::<f32>() / (width * height))
}

#[test]
fn map042_a_frame_of_the_world_has_few_shapes_that_cover_little() {
    let mut rt = run(world());
    // Before MAP-042 there were up to 44,600 shapes, which covered the map up to 37 times.
    for zoom in [1.0, 2.0, 4.0, 16.0] {
        let view = MapViewport {
            center: [10.0, 45.0],
            zoom,
        };
        rt.state.map.set_viewport(view);
        settle(&mut rt);
        let (shapes, covered) = work(&rt);
        println!("zoom {zoom}: {shapes} shapes cover the map {covered:.1} times");
        assert!(shapes <= 20_000, "{zoom}: {shapes}");
        assert!(covered <= 8.0, "{zoom}: {covered}");
    }
    let still = work(&rt).0;
    rt.state.map.set_viewport(MapViewport {
        center: [10.0, 45.0],
        zoom: 2.0,
    });
    settle(&mut rt);
    let (rested, _) = work(&rt);
    assert!(rested > still);
    // While it is dragged it is drawn with fewer points, and with all of them again after that.
    rt.pointer_move(400.0, 300.0);
    rt.pointer_down(400.0, 300.0);
    rt.pointer_move(430.0, 310.0);
    settle(&mut rt);
    let (dragged, _) = work(&rt);
    println!("rested {rested}, dragged {dragged}");
    assert!(dragged < rested * 3 / 4, "{dragged} {rested}");
    rt.pointer_up(430.0, 310.0);
    settle(&mut rt);
    assert!(work(&rt).0 > dragged * 5 / 4);
}

fn picture(rt: &mut Runtime<App>, size: (u32, u32)) -> Vec<u8> {
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        size,
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    pixels
}

fn save(rt: &mut Runtime<App>, size: (u32, u32), name: &str) {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/maps");
    std::fs::create_dir_all(&folder).unwrap();
    let pixels = picture(rt, size);
    let png = rune_kit_extended::rune::image::encode_png_rgba8(size.0, size.1, &pixels);
    std::fs::write(folder.join(format!("{name}.png")), png.unwrap()).unwrap();
}

#[test]
fn pictures_in_light_dark_and_narrow() {
    for dark in [false, true] {
        let shade = if dark { "dark" } else { "light" };
        for (name, spec) in [
            ("world", world()),
            ("europe", europe()),
            ("change", change()),
        ] {
            let state = MapState::new("map", spec).unwrap();
            let mut rt = run_in(state.clone(), dark, SIZE);
            save(&mut rt, SIZE, &format!("{name}-{shade}"));
            focus(&mut rt);
            press(&mut rt, Key::Home);
            press(&mut rt, text("+"));
            save(&mut rt, SIZE, &format!("{name}-selected-{shade}"));
            let narrow = (390, 520);
            let mut rt = run_in(state, dark, narrow);
            save(&mut rt, narrow, &format!("{name}-narrow-{shade}"));
        }
    }
    let mut rt = run(europe());
    rt.state.map.set_table(true);
    settle(&mut rt);
    save(&mut rt, SIZE, "table-light");
}

#[test]
fn a_map_without_its_data_says_so() {
    let mut rt = run(europe());
    rt.state.data = Loadable::Empty;
    settle(&mut rt);
    assert!(!tree(&mut rt).contains("application"));
}

fn square(id: &str, west: f64, east: f64) -> MapRegion {
    let ring = vec![[west, 2.0], [east, 2.0], [east, 6.0], [west, 6.0]];
    MapRegion::new(id, id).polygon(vec![ring])
}

#[test]
fn map006_other_regions_in_the_same_extent_are_drawn_anew() {
    let extent = MapExtent::Bounds {
        west: 0.0,
        south: 0.0,
        east: 10.0,
        north: 10.0,
    };
    let spec = |west: f64| {
        let shapes = MapShapes::new(vec![square("a", west, west + 3.0)]).unwrap();
        MapSpec::new("Squares", shapes).extent(extent)
    };
    let mut rt = run(spec(0.0));
    let old = picture(&mut rt, SIZE);
    rt.state.map.set_spec(spec(6.0)).unwrap();
    settle(&mut rt);
    let new = picture(&mut rt, SIZE);
    assert!(old != new);
    // Letters may stand a little differently in a window that has drawn others before.
    let fresh = picture(&mut run(spec(6.0)), SIZE);
    let near = |(a, b): (&u8, &u8)| a.abs_diff(*b) < 16;
    assert!(new.iter().zip(&fresh).all(near));
}

#[test]
fn map010_regions_on_both_sides_of_the_date_line_are_shown_together() {
    let shapes = |regions| MapSpec::new("Islands", MapShapes::new(regions).unwrap());
    let islands = vec![square("a", 177.0, 180.0), square("b", -180.0, -178.0)];
    let state = MapState::new("map", shapes(islands)).unwrap();
    let [lon, _] = state.viewport().center;
    assert!((lon.abs() - 179.5).abs() < 0.1, "{lon}");
    // A wide region is not taken for a gap between its corners.
    let wide = vec![square("a", -170.0, 0.0), square("b", -10.0, 170.0)];
    let state = MapState::new("map", shapes(wide)).unwrap();
    assert!(state.viewport().center[0].abs() < 0.1);
}

#[test]
fn map039_other_names_keep_the_view() {
    let spec = |shapes: MapShapes| MapSpec::new("Names", shapes).values("Value", [("DE", 1.0)]);
    let mut rt = run(spec(MapShapes::world()));
    center_on(&mut rt, [10.0, 50.0], 8.0);
    let shown = rt.state.map.viewport();
    let german = MapShapes::world().renamed(MapShapes::german_name);
    rt.state.map.set_spec(spec(german)).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.map.viewport(), shown);
    assert!(tree(&mut rt).contains("Deutschland"));
}

#[test]
fn map015_no_name_covers_a_connection_however_many_there_are() {
    let mut places = vec![MapPlace::new("a", "A quite long name", [0.0, 0.0]).value(100.0)];
    let mut links = Vec::new();
    for i in 0..60 {
        let (from, to, lat) = (
            format!("f{i}"),
            format!("t{i}"),
            -40.0 - f64::from(i) / 10.0,
        );
        places.push(MapPlace::new(from.clone(), "", [-100.0, lat]));
        places.push(MapPlace::new(to.clone(), "", [-98.0, lat]));
        links.push(MapLink::new(format!("l{i}"), from, to));
    }
    places.push(MapPlace::new("b", "", [60.0, 0.0]));
    let label = |links: Vec<MapLink>| {
        let spec = MapSpec::new("Links", MapShapes::world()).places("Size", places.clone());
        let rt = run(spec.links("Amount", links));
        rt.presented("map/label/place-0").unwrap().0
    };
    let free = label(links.clone());
    links.push(MapLink::new("last", "a", "b").value(5.0));
    let last = label(links.clone());
    links.rotate_right(1);
    assert_eq!(last, label(links));
    assert!(last[0] + last[2] <= free[0], "{last:?} {free:?}");
}

#[test]
fn map015_a_name_stays_at_its_place_during_a_zoom() {
    let places = vec![
        MapPlace::new("a", "Accra", [-0.2, 5.6]),
        MapPlace::new("b", "Quito", [-78.5, -0.2]),
    ];
    let mut rt = run(MapSpec::new("Places", MapShapes::world()).places("Size", places));
    let there = |rt: &Runtime<App>| {
        ["map/label/place-0", "map/label/place-1"].map(|key| rt.presented(key).unwrap().0)
    };
    let before = there(&rt);
    rt.click("map/toolbar/zoom-in");
    // The next picture, before anything has had time to glide.
    rt.frame(1.0 / 60.0);
    let at_once = there(&rt);
    settle(&mut rt);
    assert_ne!(before, at_once);
    assert_eq!(at_once, there(&rt));
}

// --- J3 on a phone: the map in a page that scrolls ---

struct Phone {
    map: MapState,
    events: Vec<MapEvent>,
    scrolls: bool,
}

const PHONE: (f32, f32) = (390.0, 700.0);

fn phone_view(app: &Phone, _: &mut Cx<Phone>) -> El {
    let kit = Kit::neutral(false).with_touch_controls(true);
    let map = MapView::new(|a: &Phone| &a.map, |a: &mut Phone| &mut a.map)
        .scrolls_page(app.scrolls)
        .on_event(|a: &mut Phone, event, _| a.events.push(event))
        .build(app, &kit);
    col()
        .key("page")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .child(col().w_full().h(500.0).child(map))
        .child(el().h(900.0))
}

fn calm(rt: &mut Runtime<Phone>) {
    rt.invalidate();
    for _ in 0..12 {
        rt.frame(1.0 / 60.0);
    }
}

/// A phone whose map is zoomed in, so that it can be moved in every direction, and its middle.
fn on_phone(scrolls: bool) -> (Runtime<Phone>, [f32; 2]) {
    let app = Phone {
        map: MapState::new("map", europe()).unwrap(),
        events: Vec::new(),
        scrolls,
    };
    let mut rt = Runtime::new(app, phone_view, PHONE, Env::new(false, 1.0));
    rt.set_touch_controls(true);
    calm(&mut rt);
    calm(&mut rt);
    rt.state.map.set_viewport(MapViewport {
        center: [10.0, 50.0],
        zoom: 4.0,
    });
    calm(&mut rt);
    let [x, y, width, height] = rt.presented("map/surface").unwrap().0;
    (rt, [x + width / 2.0, y + height / 2.0])
}

/// Fingers that go together from their first place to their last one.
fn touch(rt: &mut Runtime<Phone>, fingers: &[[[f32; 2]; 2]]) {
    let mut all = |phase, part: f32, time| {
        for (id, [from, to]) in (1..).zip(fingers) {
            let [x, y] = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
            rt.touch(id, phase, x, y, time);
        }
        rt.frame(1.0 / 60.0);
    };
    all(TouchPhase::Started, 0.0, 0.0);
    for step in 1..=10_u8 {
        let part = f32::from(step) / 10.0;
        all(TouchPhase::Moved, part, 0.02 * f64::from(step));
    }
    // At rest before they lift, so that nothing flies on.
    all(TouchPhase::Moved, 1.0, 0.6);
    all(TouchPhase::Ended, 1.0, 0.8);
    calm(rt);
}

fn page_top(rt: &Runtime<Phone>) -> f64 {
    rt.scroll_offset_f64("page").unwrap().1
}

#[test]
fn map040_two_fingers_zoom_and_move_the_map_and_the_page_stays() {
    let (mut rt, [x, y]) = on_phone(true);
    let before = rt.state.map.viewport();
    let apart = |side: f32| [[x + side * 40.0, y], [x + side * 80.0, y]];
    touch(&mut rt, &[apart(-1.0), apart(1.0)]);
    let near = rt.state.map.viewport();
    assert!((1.5..2.5).contains(&(near.zoom / before.zoom)), "{near:?}");
    assert!((near.center[0] - before.center[0]).abs() < 1.0, "{near:?}");
    assert!((near.center[1] - before.center[1]).abs() < 1.0, "{near:?}");

    let up = |side: f32| [[x + side * 40.0, y + 60.0], [x + side * 40.0, y - 60.0]];
    touch(&mut rt, &[up(-1.0), up(1.0)]);
    let moved = rt.state.map.viewport();
    assert!(moved.center[1] < near.center[1] - 0.5, "{moved:?}");
    assert!((moved.zoom / near.zoom - 1.0).abs() < 0.02, "{moved:?}");
    assert_eq!(page_top(&rt), 0.0);
    assert_eq!(rt.state.events.last(), Some(&MapEvent::ViewChanged(moved)));
    assert_eq!(rt.state.map.selected(), None);
}

#[test]
fn map041_one_finger_up_scrolls_the_page_and_one_aside_moves_the_map() {
    let (mut rt, [x, y]) = on_phone(true);
    let before = rt.state.map.viewport();
    touch(&mut rt, &[[[x, y], [x, y - 120.0]]]);
    assert!(page_top(&rt) > 60.0, "{}", page_top(&rt));
    assert_eq!(rt.state.map.viewport(), before);
    assert_eq!(rt.state.events, []);

    let (mut rt, [x, y]) = on_phone(true);
    touch(&mut rt, &[[[x, y], [x - 80.0, y]]]);
    let after = rt.state.map.viewport();
    assert!(after.center[0] > before.center[0] + 0.5, "{after:?}");
    assert_eq!(page_top(&rt), 0.0);
    assert_eq!(rt.state.events, [MapEvent::ViewChanged(after)]);
}

#[test]
fn map041_one_finger_moves_a_map_that_fills_its_window_in_every_direction() {
    let (mut rt, [x, y]) = on_phone(false);
    let before = rt.state.map.viewport();
    touch(&mut rt, &[[[x, y], [x, y - 120.0]]]);
    let after = rt.state.map.viewport();
    assert!(after.center[1] < before.center[1] - 0.5, "{after:?}");
    assert_eq!(page_top(&rt), 0.0);
}

#[test]
fn map040_a_finger_that_rests_shows_the_value_and_selects_nothing() {
    let (mut rt, [x, y]) = on_phone(true);
    rt.touch(1, TouchPhase::Started, x, y, 0.0);
    for _ in 0..45 {
        rt.frame(1.0 / 60.0);
    }
    calm(&mut rt);
    let told = |rt: &Runtime<Phone>| {
        let texts = rt.elements().into_iter().filter_map(|e| {
            let details = rt.element_details(&e.path)?;
            details.displayed_text().map(str::to_owned)
        });
        texts.filter(|t| t.contains("420")).count()
    };
    assert!(told(&rt) > 0);
    rt.touch(1, TouchPhase::Ended, x, y, 1.0);
    calm(&mut rt);
    assert!(told(&rt) > 0);
    assert_eq!(rt.state.events, []);
}
