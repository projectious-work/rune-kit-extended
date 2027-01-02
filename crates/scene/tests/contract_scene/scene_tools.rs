//! `scene-tools@v1`: moving, cutting and measuring, and models from glTF files.

use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended_scene::solid::{Camera3, Lens, Mesh, Object3, Ray, Scene3};
use rune_kit_extended_scene::tools::{
    Axis, Bodies, FileLimits, Measurement, Measuring, Section, load,
};
use rune_kit_extended_scene::{SceneError, SceneEvent, Tool};
use serde_json::{Value, json};

use crate::host::{
    Host, canvas, chosen3, drag, focus, id, in_window, list, open, press_at, shows, size_of, spot3,
    texts, view3,
};
use crate::scene_views::in_hall;
use crate::support::{press, rect, settle};

const SIZE: (f32, f32) = (900.0, 600.0);

fn with_tool(tool: Tool, accepts: bool) -> Runtime<Host> {
    let mut host = in_hall();
    host.tools = true;
    host.accepts = accepts;
    host.solid_state.set_tool(tool);
    open(host, view3, SIZE)
}

fn moves(rt: &Runtime<Host>) -> Vec<(String, [f32; 3], [f32; 3])> {
    let all = rt
        .state
        .solid_events
        .iter()
        .filter_map(|event| match event {
            SceneEvent::Moved { id, from, to } => Some((id.as_str().to_owned(), *from, *to)),
            _ => None,
        });
    all.collect()
}

/// Looks for the arrow of a direction: drags from points beside the desk, farther and farther along
/// the direction, until the desk moves. The drag goes along the direction too.
fn pull(rt: &mut Runtime<Host>, axis: usize, across: bool) -> Option<([f32; 3], [f32; 3])> {
    let start = rt.state.solid.get(&id("desk")).unwrap().at;
    let along = |by: f32| {
        let mut place = start;
        place[axis] += by;
        place
    };
    for step in 1..=16_u8 {
        rt.update(|host, _| {
            host.solid_events.clear();
            host.solid_state.select([id("desk")]);
        });
        settle(rt);
        let camera = rt.state.solid_state.camera();
        let out = f32::from(step) * 0.25 + 1.0;
        let (from, to) = (spot3(rt, along(out)), spot3(rt, along(out + 2.0)));
        // Beside the direction: the same way turned by a right angle in the picture.
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let to = if across {
            (from.0 + dx - dy, from.1 + dy + dx)
        } else {
            to
        };
        drag(rt, from, to);
        let found = moves(rt).into_iter().next_back();
        rt.update(move |host, _| host.solid_state.set_camera(camera));
        settle(rt);
        if let Some((name, from, to)) = found {
            assert_eq!(name, "desk");
            return Some((from, to));
        }
    }
    None
}

/// `SCL-001`, J1.1: each of the three arrows moves the chosen desk along its own direction only, and
/// as far as the pointer went.
#[test]
fn scl001_an_arrow_moves_along_its_direction() {
    for axis in 0..3 {
        let mut rt = with_tool(Tool::Move, false);
        let (from, to) = pull(&mut rt, axis, false).expect("an arrow of this direction");
        assert_eq!(from, [-3.0, 1.0, 0.0]);
        for other in 0..3 {
            let went = to[other] - from[other];
            if other == axis {
                // The pointer went two units along the direction.
                assert!((went - 2.0).abs() < 0.3, "axis {axis}: {went}");
            } else {
                assert!(went.abs() < 1e-4, "axis {axis}: {to:?}");
            }
        }
    }
}

/// `SCL-001`: also a pointer that leaves the direction moves the desk only along it.
#[test]
fn scl001_a_pointer_beside_the_arrow_still_moves_along_it() {
    let mut rt = with_tool(Tool::Move, false);
    let (from, to) = pull(&mut rt, 0, true).expect("an arrow");
    assert!((to[0] - from[0]).abs() > 0.1);
    assert!((to[1] - from[1]).abs() < 1e-4 && (to[2] - from[2]).abs() < 1e-4);
}

/// `SCL-001` with `SCV-033`, J1.1: the move is a proposal. Refused, the desk stays; accepted, it
/// stands at the place that was proposed.
#[test]
fn scl001_the_host_decides_about_the_move() {
    let mut rt = with_tool(Tool::Move, false);
    pull(&mut rt, 0, false).expect("an arrow");
    assert_eq!(
        rt.state.solid.get(&id("desk")).unwrap().at,
        [-3.0, 1.0, 0.0]
    );
    let old = spot3(&rt, [-3.0, 1.0, 0.0]);
    rt.update(|host, _| {
        host.solid_state.select([]);
        host.solid_state.set_tool(Tool::Turn);
    });
    settle(&mut rt);
    press_at(&mut rt, old);
    assert_eq!(chosen3(&rt), ["desk"], "it is found where it was");

    let mut rt = with_tool(Tool::Move, true);
    let (_, to) = pull(&mut rt, 0, false).expect("an arrow");
    assert_eq!(rt.state.solid.get(&id("desk")).unwrap().at, to);
}

/// `SCL-001`: the lamp is not movable: no arrow moves it.
#[test]
fn scl001_an_object_that_is_not_movable_has_no_arrows() {
    let mut rt = with_tool(Tool::Move, true);
    rt.update(|host, _| host.solid_state.select([id("lamp")]));
    settle(&mut rt);
    for step in 1..=12_u8 {
        let camera = rt.state.solid_state.camera();
        let out = 4.0 + f32::from(step) * 0.25;
        let (from, to) = (
            spot3(&rt, [out, 1.0, 0.0]),
            spot3(&rt, [out + 2.0, 1.0, 0.0]),
        );
        drag(&mut rt, from, to);
        rt.update(move |host, _| {
            host.solid_state.set_camera(camera);
            host.solid_state.select([id("lamp")]);
        });
        settle(&mut rt);
    }
    assert!(moves(&rt).is_empty());
}

/// `SCL-001`: seen from above, the upward arrow points at the viewer and does not move the desk.
#[test]
fn scl001_an_arrow_that_points_at_the_viewer_does_nothing() {
    let mut rt = with_tool(Tool::Move, false);
    // A parallel look from above: the upward direction is a point in the picture.
    rt.update(|host, _| {
        let mut camera = Camera3 {
            lens: Lens::Parallel,
            target: [-3.0, 1.0, 0.0],
            ..host.solid_state.camera()
        };
        camera.look(rune_kit_extended_scene::solid::Direction::Top);
        host.solid_state.set_camera(camera);
        host.solid_state.select([id("desk")]);
    });
    settle(&mut rt);
    let camera = rt.state.solid_state.camera();
    let middle = spot3(&rt, [-3.0, 1.0, 0.0]);
    // The look from above may lean a little; only an exact one makes the arrow a point.
    let size = size_of(&rt, &canvas());
    let top = camera.to_view([-3.0, 4.0, 0.0], size).unwrap();
    let low = camera.to_view([-3.0, 1.0, 0.0], size).unwrap();
    assert!((top[0] - low[0]).abs() < 3.0 && (top[1] - low[1]).abs() < 3.0);
    for (x, y) in [(50.0, 0.0), (0.0, 50.0), (-50.0, 0.0), (0.0, -50.0)] {
        drag(&mut rt, middle, (middle.0 + x, middle.1 + y));
        rt.update(move |host, _| {
            host.solid_state.set_camera(camera);
            host.solid_state.select([id("desk")]);
        });
        settle(&mut rt);
    }
    for (_, from, to) in moves(&rt) {
        assert!((from[1] - to[1]).abs() < 1e-4, "{from:?} {to:?}");
    }
}

/// `SCL-010`: a section keeps one side; turned, it keeps the other.
#[test]
fn scl010_a_section_keeps_one_side() {
    for (number, axis) in Axis::ALL.into_iter().enumerate() {
        assert_eq!(axis.index(), number);
        let section = Section::new(axis, 2.0);
        assert_eq!(
            (section.axis, section.at, section.turned),
            (axis, 2.0, false)
        );
        let turned = Section {
            turned: true,
            ..section
        };
        let (mut low, mut high) = ([9.0; 3], [-9.0; 3]);
        low[number] = 1.0;
        high[number] = 3.0;
        assert_ne!(section.keeps(low), section.keeps(high));
        assert_ne!(section.keeps(low), turned.keeps(low));
        assert_ne!(section.keeps(high), turned.keeps(high));
    }
}

/// `SCL-010`: what the section cuts away is not found; the ray meets what stands behind it.
#[test]
fn scl010_a_ray_passes_what_is_cut_away() {
    let cube = |name: &str, x| {
        let mesh = Mesh::cuboid([2.0, 2.0, 2.0]).unwrap();
        Object3::new(id(name), name, mesh).at([x, 0.0, 0.0])
    };
    let scene = Scene3::new(vec![cube("near", 5.0), cube("far", -5.0)]).unwrap();
    let ray = Ray {
        from: [20.0, 0.1, 0.2],
        along: [-1.0, 0.0, 0.0],
    };
    let hit = |section| {
        scene
            .pick(ray, section)
            .map(|hit| (hit.object.id.as_str(), hit.at[0]))
    };
    let found = hit(None).unwrap();
    assert_eq!(found.0, "near");
    assert!((found.1 - 6.0).abs() < 1e-3);

    let cut = |at| {
        let section = Section::new(Axis::X, at);
        let turned = !section.keeps([at - 1.0, 0.0, 0.0]);
        Section { turned, ..section }
    };
    // Cut between the two: only the far one is left, with its front at -4.
    let found = hit(Some(cut(0.0))).unwrap();
    assert_eq!(found.0, "far");
    assert!((found.1 + 4.0).abs() < 1e-3);
    // Cut in front of both, and behind both.
    assert_eq!(hit(Some(cut(7.0))).unwrap().0, "near");
    assert_eq!(hit(Some(cut(-7.0))), None);
}

/// `SCL-010`, J1.2: in the view a press on what the section cut away chooses nothing.
#[test]
fn scl010_the_user_cannot_press_what_is_cut_away() {
    let mut rt = with_tool(Tool::Turn, false);
    let desk = spot3(&rt, [-3.0, 1.0, 0.0]);
    let mut section = Section::new(Axis::X, 0.0);
    section.turned = section.keeps([-3.0, 1.0, 0.0]);
    rt.update(move |host, _| host.solid_state.set_section(Some(section)));
    settle(&mut rt);
    press_at(&mut rt, desk);
    assert!(!chosen3(&rt).contains(&"desk".to_owned()));
    let lamp = spot3(&rt, [3.0, 1.0, 0.0]);
    press_at(&mut rt, lamp);
    assert_eq!(chosen3(&rt), ["lamp"]);
    rt.update(|host, _| host.solid_state.set_section(None));
    settle(&mut rt);
    press_at(&mut rt, desk);
    assert_eq!(chosen3(&rt), ["desk"]);
}

/// `SCL-020`: distance and parts of a measurement: (1, 2, 3) to (3, 5, 9) is (2, 3, 6), and the
/// root of 4 + 9 + 36 is 7. A third place starts again.
#[test]
fn scl020_two_places_give_a_measurement() {
    let mut measuring = Measuring::Empty;
    assert_eq!(measuring.take([1.0, 2.0, 3.0]), None);
    assert!(matches!(measuring, Measuring::Started([1.0, 2.0, 3.0])));
    assert!(measuring.done().is_none());
    let done = measuring.take([3.0, 5.0, 9.0]).expect("a measurement");
    assert_eq!((done.from, done.to), ([1.0, 2.0, 3.0], [3.0, 5.0, 9.0]));
    assert!((done.distance() - 7.0).abs() < 1e-5);
    assert_eq!(done.along().map(f32::abs), [2.0, 3.0, 6.0]);
    assert!(measuring.done().is_some());
    assert_eq!(measuring.take([5.0, 5.0, 5.0]), None);
    assert!(matches!(measuring, Measuring::Started([5.0, 5.0, 5.0])));
}

fn measured(rt: &Runtime<Host>) -> Vec<Measurement> {
    let all = rt
        .state
        .solid_events
        .iter()
        .filter_map(|event| match event {
            SceneEvent::Measured(measurement) => Some(*measurement),
            _ => None,
        });
    all.collect()
}

/// `SCL-020`, J1.2: two presses on surfaces measure between the places that the rays meet. The host
/// writes the length. A third press starts again.
#[test]
fn scl020_two_presses_measure() {
    let mut rt = with_tool(Tool::Measure, false);
    let size = size_of(&rt, &canvas());
    let corner = rect(&rt, &canvas());
    let mut places = Vec::new();
    for place in [[-3.0, 1.0, 0.0], [3.0, 1.0, 0.0]] {
        let (x, y) = spot3(&rt, place);
        let point = [x.round() - corner[0], y.round() - corner[1]];
        let ray = rt.state.solid_state.camera().ray(point, size);
        places.push(rt.state.solid.pick(ray, None).unwrap().at);
        let at = in_window(&rt, &canvas(), point);
        press_at(&mut rt, at);
    }
    let all = measured(&rt);
    assert_eq!(all.len(), 1);
    for (found, wanted) in [all[0].from, all[0].to].iter().zip(&places) {
        assert!(found.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 0.05));
    }
    assert!(rt.state.solid_state.measurement().is_some());
    let length = format!("{:.2} ells", all[0].distance());
    assert!(shows(&rt, &length), "{length} in {:?}", texts(&rt));

    let lamp = spot3(&rt, [3.0, 1.0, 0.0]);
    press_at(&mut rt, lamp);
    assert_eq!(rt.state.solid_state.measurement(), None);
    assert!(!shows(&rt, &length));
    assert_eq!(measured(&rt).len(), 1);
}

fn measure_by_keys(rt: &mut Runtime<Host>, place: &str) -> Vec<Measurement> {
    for name in ["desk", "lamp"] {
        rt.update(move |host, _| host.solid_state.select([id(name)]));
        settle(rt);
        focus(rt, place);
        press(rt, Key::Enter);
    }
    measured(rt)
}

/// `SCL-021`, J1.2: Enter on a chosen object takes its middle, in the scene and in the list. Both
/// middles stand 6 apart.
#[test]
fn scl021_enter_takes_the_middle_of_an_object() {
    for place in [canvas(), list()] {
        let mut rt = with_tool(Tool::Measure, false);
        rt.update(|host, _| host.solid_state.open_list(true));
        settle(&mut rt);
        let all = measure_by_keys(&mut rt, &place);
        assert_eq!(all.len(), 1, "{place}");
        for axis in 0..3 {
            assert!((all[0].from[axis] - [-3.0, 1.0, 0.0][axis]).abs() < 1e-3);
            assert!((all[0].to[axis] - [3.0, 1.0, 0.0][axis]).abs() < 1e-3);
        }
        assert!((all[0].distance() - 6.0).abs() < 1e-3);
        assert!(shows(&rt, "6.00 ells"));
    }
}

/// `SCL-021`: the middle of the desk is cut away, so Enter on it gives no place: nothing is measured
/// after the lamp.
#[test]
fn scl021_a_middle_that_is_cut_away_gives_no_place() {
    for place in [canvas(), list()] {
        let mut rt = with_tool(Tool::Measure, false);
        rt.update(|host, _| {
            let mut section = Section::new(Axis::X, 0.0);
            section.turned = section.keeps([-3.0, 1.0, 0.0]);
            host.solid_state.set_section(Some(section));
            host.solid_state.open_list(true);
        });
        settle(&mut rt);
        assert!(measure_by_keys(&mut rt, &place).is_empty(), "{place}");
        assert_eq!(rt.state.solid_state.measurement(), None);
    }
}

// ---- glTF ----

fn floats(numbers: &[f32]) -> Vec<u8> {
    numbers.iter().flat_map(|n| n.to_le_bytes()).collect()
}

/// Three corners and the list 0, 1, 2: 36 bytes of places and 6 of numbers.
fn triangle() -> Vec<u8> {
    let mut all = floats(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
    for number in [0_u16, 1, 2] {
        all.extend(number.to_le_bytes());
    }
    all.extend([0, 0]);
    all
}

/// A file with one triangle that is used by the given nodes. Its buffer has the name `part.bin`.
fn document(nodes: &Value) -> Value {
    let roots: Vec<usize> = (0..nodes.as_array().unwrap().len()).collect();
    json!({
        "asset": { "version": "2.0" },
        "scene": 0,
        "scenes": [{ "nodes": roots }],
        "nodes": nodes,
        "meshes": [{ "name": "Plate", "primitives": [{
            "attributes": { "POSITION": 0 }, "indices": 1, "material": 0
        }] }],
        "materials": [{ "pbrMetallicRoughness": { "baseColorFactor": [0.25, 0.5, 0.75, 1.0] } }],
        "buffers": [{ "uri": "part.bin", "byteLength": 44 }],
        "bufferViews": [
            { "buffer": 0, "byteOffset": 0, "byteLength": 36 },
            { "buffer": 0, "byteOffset": 36, "byteLength": 6 }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3",
              "min": [0.0, 0.0, 0.0], "max": [1.0, 1.0, 0.0] },
            { "bufferView": 1, "componentType": 5123, "count": 3, "type": "SCALAR" }
        ]
    })
}

fn plain() -> Value {
    document(&json!([{
        "name": "Gate", "mesh": 0,
        "translation": [1.0, 2.0, 3.0],
        "rotation": [0.0, 1.0, 0.0, 0.0],
        "scale": [2.0, 3.0, 4.0]
    }]))
}

fn read(file: &Value, limits: FileLimits) -> Result<Bodies, SceneError> {
    load(file.to_string().as_bytes(), limits, |name| {
        (name == "part.bin").then(triangle)
    })
}

/// The same file in one piece: a head of 12 bytes, a part with the text and one with the bytes.
fn in_one_piece(file: &Value) -> Vec<u8> {
    let mut file = file.clone();
    file["buffers"][0].as_object_mut().unwrap().remove("uri");
    let mut text = file.to_string().into_bytes();
    while !text.len().is_multiple_of(4) {
        text.push(b' ');
    }
    let bytes = triangle();
    let number = |n: usize| u32::try_from(n).unwrap().to_le_bytes();
    let mut all = b"glTF".to_vec();
    all.extend(number(2));
    all.extend(number(12 + 8 + text.len() + 8 + bytes.len()));
    all.extend(number(text.len()));
    all.extend(b"JSON");
    all.extend(text);
    all.extend(number(bytes.len()));
    all.extend(b"BIN\0");
    all.extend(bytes);
    all
}

/// `SCL-030`, J2.1: a file as text and the same in one piece give one body with its name, place,
/// turn, size and plain color.
#[test]
fn scl030_text_and_one_piece_are_read() {
    let mut asked = Vec::new();
    let from_text = load(
        plain().to_string().as_bytes(),
        FileLimits::default(),
        |name| {
            asked.push(name.to_owned());
            Some(triangle())
        },
    )
    .unwrap();
    assert_eq!(asked, ["part.bin"], "the host is asked for the buffer");
    let whole = load(&in_one_piece(&plain()), FileLimits::default(), |name| {
        panic!("nothing to ask for: {name}")
    })
    .unwrap();
    for model in [from_text, whole] {
        assert!(model.left_out.is_empty(), "{:?}", model.left_out);
        assert_eq!(model.bodies.len(), 1);
        let body = &model.bodies[0];
        assert!(body.name.contains("Gate"), "{}", body.name);
        assert_eq!(body.mesh.triangle_count(), 1);
        assert_eq!(body.mesh.bounds(), [[0.0; 3], [1.0, 1.0, 0.0]]);
        let near = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4);
        assert!(near(&body.at, &[1.0, 2.0, 3.0]));
        assert!(near(&body.scale, &[2.0, 3.0, 4.0]));
        // Half a turn about the upward direction; both signs are the same turn.
        assert!(near(&body.turn.map(f32::abs), &[0.0, 1.0, 0.0, 0.0]));
        assert!(near(&body.color, &[0.25, 0.5, 0.75, 1.0]));

        let objects = model.objects("gate");
        assert_eq!(objects.len(), 1);
        assert!(objects[0].id.as_str().starts_with("gate"));
        // The corners (0..1, 0..1, 0) times the size, turned half about y, moved:
        // x 1 - 2..1, y 2..5, z 3.
        let [low, high] = Scene3::new(objects).unwrap().bounds().unwrap();
        assert!(near(&low, &[-1.0, 2.0, 3.0]) && near(&high, &[1.0, 5.0, 3.0]));
    }
}

/// `SCL-030`: a node inside another one stands where both together put it. A buffer that lies in the
/// text is read without asking.
#[test]
fn scl030_nested_nodes_and_buffers_in_the_text() {
    let mut file = document(&json!([
        { "name": "Hall", "translation": [10.0, 0.0, 0.0], "scale": [2.0, 2.0, 2.0],
          "children": [1] },
        { "name": "Gate", "mesh": 0, "translation": [1.0, 0.0, 0.0] }
    ]));
    file["scenes"][0]["nodes"] = json!([0]);
    file["buffers"][0]["uri"] = json!(format!(
        "data:application/octet-stream;base64,{}",
        base64(&triangle())
    ));
    let model = load(file.to_string().as_bytes(), FileLimits::default(), |name| {
        panic!("nothing to ask for: {name}")
    })
    .unwrap();
    assert_eq!(model.bodies.len(), 1);
    // 10 + 2 x 1 = 12.
    assert!((model.bodies[0].at[0] - 12.0).abs() < 1e-4);
    assert!(model.bodies[0].scale.iter().all(|s| (s - 2.0).abs() < 1e-4));
}

fn base64(bytes: &[u8]) -> String {
    let signs = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for part in bytes.chunks(3) {
        let all = [
            part[0],
            *part.get(1).unwrap_or(&0),
            *part.get(2).unwrap_or(&0),
        ];
        let number = all.iter().fold(0_u32, |sum, b| sum << 8 | u32::from(*b));
        for at in 0..4 {
            if at > part.len() {
                out.push('=');
            } else {
                let sign = number >> (18 - 6 * at) & 63;
                out.push(char::from(signs[sign as usize]));
            }
        }
    }
    out
}

/// `SCL-030`: a buffer that the host does not give, or one that is too short, is an error, also for
/// a name that looks like an address. The library asks with the name as it stands in the file.
#[test]
fn scl030_the_host_decides_about_named_buffers() {
    for name in [
        "part.bin",
        "../secret.bin",
        "https://example.invalid/part.bin",
    ] {
        let mut file = plain();
        file["buffers"][0]["uri"] = json!(name);
        let mut asked = Vec::new();
        let answer = load(file.to_string().as_bytes(), FileLimits::default(), |name| {
            asked.push(name.to_owned());
            None
        });
        assert!(answer.is_err(), "{name}");
        assert!(asked.iter().all(|asked| asked == name), "{asked:?}");
    }
    let short = load(
        plain().to_string().as_bytes(),
        FileLimits::default(),
        |_| Some(triangle()[..30].to_vec()),
    );
    assert!(short.is_err());
}

/// `SCL-031`, J2.1: every cut of both files ends with an error or a result. Thousands of files with
/// one changed byte do so too.
#[test]
fn scl031_cut_and_changed_files_never_panic() {
    let whole = in_one_piece(&plain());
    let text = plain().to_string().into_bytes();
    for file in [&whole, &text] {
        assert!(load(&[], FileLimits::default(), |_| None).is_err());
        // Without its second half a file holds no body at all.
        let half = load(&file[..file.len() / 2], FileLimits::default(), |_| {
            Some(triangle())
        });
        assert!(half.is_err());
        for end in 0..file.len() {
            // Either is right; a panic ends the test.
            let _ = load(&file[..end], FileLimits::default(), |_| Some(triangle()));
        }
    }
    let limits = FileLimits {
        bytes: 100_000,
        nodes: 100,
        triangles: 1_000,
    };
    for file in [&whole, &text] {
        for at in 0..file.len() {
            for change in [1_u8, 0x20, 0x80, 0xff] {
                let mut file = file.clone();
                file[at] ^= change;
                // Either is right; a panic ends the test.
                let _ = load(&file, limits, |_| Some(triangle()));
            }
        }
    }
}

fn limits() -> FileLimits {
    FileLimits::default()
}

/// `SCL-032`: nodes and triangles are counted as often as they are used: three nodes with one mesh
/// are three triangles. At the limit the file is read, below it is refused.
#[test]
fn scl032_nodes_and_triangles_are_bounded_as_used() {
    let defaults = limits();
    assert_eq!(
        (defaults.bytes, defaults.nodes, defaults.triangles),
        (268_435_456, 20_000, 4_000_000)
    );
    let file = document(&json!([{ "mesh": 0 }, { "mesh": 0 }, { "mesh": 0 }]));
    let with = |nodes, triangles| {
        let limits = FileLimits {
            nodes,
            triangles,
            ..limits()
        };
        read(&file, limits).map(|model| model.bodies.len())
    };
    assert_eq!(with(3, 3).unwrap(), 3);
    assert_eq!(with(2, 3).unwrap_err().code(), "limit_exceeded");
    assert_eq!(with(3, 2).unwrap_err().code(), "limit_exceeded");

    // One node that stands below two parents counts for each of them, or the file is refused.
    let mut twice = document(&json!([
        { "children": [2] }, { "children": [2] }, { "mesh": 0 }
    ]));
    twice["scenes"][0]["nodes"] = json!([0, 1]);
    let few = FileLimits {
        triangles: 1,
        ..limits()
    };
    assert!(read(&twice, few).is_err());
}

/// `SCL-032`: the bytes of a buffer that the host gives count, as often as a part of the file uses
/// them.
#[test]
fn scl032_bytes_are_bounded() {
    let file = plain();
    let text = file.to_string().len();
    let with = |bytes| read(&file, FileLimits { bytes, ..limits() });
    assert!(with(text + 10_000).is_ok());
    assert_eq!(with(10).unwrap_err().code(), "limit_exceeded");

    // 1,000 meshes name the same 42 bytes: far more than 20,000 bytes beside the text.
    let mut many = plain();
    let mesh = many["meshes"][0].clone();
    many["meshes"] = json!(vec![mesh; 1_000]);
    let nodes: Vec<Value> = (0..1_000).map(|at| json!({ "mesh": at })).collect();
    many["nodes"] = json!(nodes);
    many["scenes"][0]["nodes"] = json!((0..1_000).collect::<Vec<usize>>());
    let text = many.to_string().len();
    let limits = FileLimits {
        bytes: text + 20_000,
        ..limits()
    };
    assert_eq!(read(&many, limits).unwrap_err().code(), "limit_exceeded");
}

/// `SCL-032`: a list that claims more than its bytes hold is refused before it is read, also with
/// numbers that overflow.
#[test]
fn scl032_a_list_is_measured_before_it_is_read() {
    for count in [4_u64, 1_000_000_000, u64::MAX / 2, u64::MAX] {
        for list in 0..2 {
            let mut file = plain();
            file["accessors"][list]["count"] = json!(count);
            assert!(read(&file, limits()).is_err(), "{list}: {count}");
        }
    }
    for (key, value) in [
        ("byteOffset", json!(u64::MAX)),
        ("byteOffset", json!(40)),
        ("byteLength", json!(u64::MAX)),
    ] {
        let mut file = plain();
        file["bufferViews"][0][key] = value;
        assert!(read(&file, limits()).is_err(), "{key}");
    }
    // A triangle that names a corner that is not there.
    let mut bytes = triangle();
    bytes[36] = 7;
    let answer = load(plain().to_string().as_bytes(), limits(), |_| {
        Some(bytes.clone())
    });
    assert!(answer.is_err());
}

/// `SCL-032`: nodes nest at most 64 deep, and a circle of nodes ends.
#[test]
fn scl032_nesting_is_bounded() {
    let chain = |depth: usize| {
        let nodes: Vec<Value> = (0..depth)
            .map(|at| {
                if at + 1 == depth {
                    json!({ "mesh": 0 })
                } else {
                    json!({ "children": [at + 1] })
                }
            })
            .collect();
        let mut file = document(&json!(nodes));
        file["scenes"][0]["nodes"] = json!([0]);
        read(&file, limits())
    };
    assert_eq!(chain(64).unwrap().bodies.len(), 1);
    assert!(chain(66).is_err());
    let mut circle = document(&json!([{ "children": [1] }, { "children": [0], "mesh": 0 }]));
    circle["scenes"][0]["nodes"] = json!([0]);
    assert!(read(&circle, limits()).is_err());
}

/// `SCL-032`, `[limits]`: 100,000 bodies are read, one more is refused. The host allows more nodes.
#[test]
fn scl032_bodies_are_bounded() {
    let with = |count: usize| {
        let file = document(&json!(vec![json!({ "mesh": 0 }); count]));
        let nodes = 200_000;
        read(&file, FileLimits { nodes, ..limits() }).map(|model| model.bodies.len())
    };
    assert_eq!(with(100_000).unwrap(), 100_000);
    assert_eq!(with(100_001).unwrap_err().code(), "limit_exceeded");
}

/// `SCL-032`, `[limits]`: 64 MiB of text are read, one more byte is refused. Spaces fill the file.
#[test]
fn scl032_text_is_bounded() {
    let with = |length: usize| {
        let mut text = plain().to_string().into_bytes();
        text.resize(length, b' ');
        load(&text, limits(), |_| Some(triangle())).map(|model| model.bodies.len())
    };
    assert_eq!(with(64 << 20).unwrap(), 1);
    assert_eq!(with((64 << 20) + 1).unwrap_err().code(), "limit_exceeded");
}

/// `SCL-032`: names have a fixed limit of 200 characters, and no file is refused as a whole by a
/// longer one without an error.
#[test]
fn scl032_names_are_bounded() {
    for length in [200_usize, 201, 5_000] {
        let mut file = plain();
        file["nodes"][0]["name"] = json!("ä".repeat(length));
        match read(&file, limits()) {
            Ok(model) => assert!(model.bodies[0].name.chars().count() <= 200, "{length}"),
            Err(error) => assert!(length > 200 && error.code() == "limit_exceeded"),
        }
    }
}

/// `SCL-033`, J2.1: a required extension is refused by its name; a strange or long name stays out of
/// the error.
#[test]
fn scl033_a_required_extension_is_refused_by_name() {
    let with = |name: &str| {
        let mut file = plain();
        file["extensionsUsed"] = json!([name]);
        file["extensionsRequired"] = json!([name]);
        read(&file, limits()).unwrap_err()
    };
    let error = with("KHR_draco_mesh_compression");
    assert_eq!(error.code(), "unsupported");
    assert!(matches!(&error, SceneError::Unsupported { what }
        if what.contains("KHR_draco_mesh_compression")));
    let longest = "A".repeat(64);
    assert!(format!("{:?}", with(&longest)).contains(&longest));
    for strange in [
        "A".repeat(65),
        "<b>run me</b>".to_owned(),
        "KHR_ä".to_owned(),
    ] {
        let error = with(&strange);
        assert_eq!(error.code(), "unsupported");
        let words = format!("{error} {error:?}");
        assert!(!words.contains(&strange), "{words}");
    }
}

/// `SCL-033`: an unknown kind of numbers is refused; points, pictures, bones and animations are left
/// out and named.
#[test]
fn scl033_what_is_left_out_is_named() {
    for list in 0..2 {
        let mut file = plain();
        file["accessors"][list]["componentType"] = json!(5_124);
        assert!(read(&file, limits()).is_err());
    }
    let changes: [fn(&mut Value); 3] = [
        |file| {
            file["animations"] = json!([{ "channels": [], "samplers": [] }]);
        },
        |file| {
            file["skins"] = json!([{ "joints": [0] }]);
            file["nodes"][0]["skin"] = json!(0);
        },
        |file| {
            file["images"] = json!([{ "uri": "wood.png" }]);
            file["textures"] = json!([{ "source": 0 }]);
            file["materials"][0]["pbrMetallicRoughness"]["baseColorTexture"] =
                json!({ "index": 0 });
        },
    ];
    let mut seen = Vec::new();
    for change in changes {
        let mut file = plain();
        change(&mut file);
        let model = read(&file, limits()).unwrap();
        assert_eq!(model.bodies.len(), 1);
        assert!(!model.left_out.is_empty());
        seen.push(model.left_out);
    }
    assert!(seen[0] != seen[1] && seen[1] != seen[2] && seen[0] != seen[2]);

    // A part of lines beside the triangle.
    let mut file = plain();
    let mut lines = file["meshes"][0]["primitives"][0].clone();
    lines["mode"] = json!(1);
    file["meshes"][0]["primitives"]
        .as_array_mut()
        .unwrap()
        .push(lines);
    let model = read(&file, limits()).unwrap();
    assert_eq!((model.bodies.len(), model.left_out.len()), (1, 1));
}
