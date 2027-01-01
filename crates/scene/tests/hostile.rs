//! Input that is broken or made to hurt: it ends as an error, never as a panic or an endless wait.

#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended_scene::flat::{Camera2, Figure, Object2, Picture, Polygon, Scene2};
use rune_kit_extended_scene::solid::{Camera3, Mesh, Object3, Points, Ray, Scene3};
use rune_kit_extended_scene::tools::{FileLimits, load};

const BROKEN: [f32; 5] = [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, f32::MAX, -1e7];

/// A triangle as a text file; `more` adds parts of the root and `nodes` its nodes.
fn file(nodes: &str, more: &str) -> String {
    // Three corners of three numbers: (0, 0, 0), (1, 0, 0), (0, 1, 0).
    let bytes = "AAAAAAAAAAAAAAAAAACAPwAAAAAAAAAAAAAAAAAAgD8AAAAA";
    format!(
        r#"{{"asset": {{"version": "2.0"}},
        "buffers": [{{"byteLength": 36, "uri": "data:application/octet-stream;base64,{bytes}"}}],
        "bufferViews": [{{"buffer": 0, "byteLength": 36}}],
        "accessors": [{{"bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3"}}],
        "meshes": [{{"primitives": [{{"attributes": {{"POSITION": 0}}}}]}}],
        "scenes": [{{"nodes": [0]}}], "nodes": [{nodes}]{more}}}"#
    )
}

fn code(text: &str) -> Result<usize, &'static str> {
    let read = load(text.as_bytes(), FileLimits::default(), |_| None);
    read.map(|b| b.bodies.len()).map_err(|e| e.code())
}

#[test]
fn scl030_a_file_gives_its_bodies() {
    let text = file(
        r#"{"mesh": 0, "name": "roof", "translation": [1, 2, 3]}"#,
        "",
    );
    let bodies = load(text.as_bytes(), FileLimits::default(), |_| None).unwrap();
    let [body] = &bodies.bodies[..] else {
        panic!("{bodies:?}");
    };
    assert_eq!((&*body.name, body.at), ("roof", [1.0, 2.0, 3.0]));
    assert_eq!(body.mesh.bounds(), [[0.0; 3], [1.0, 1.0, 0.0]]);
}

#[test]
fn scl031_every_cut_of_a_file_is_refused() {
    let text = file(r#"{"mesh": 0}"#, "");
    assert_eq!(code(&text), Ok(1));
    for end in 0..text.len() {
        let read = load(&text.as_bytes()[..end], FileLimits::default(), |_| None);
        assert!(read.is_err(), "{end}");
    }
    // The same in one piece, with wrong lengths.
    let mut whole = b"glTF\x02\0\0\0\xff\xff\xff\xff".to_vec();
    whole.extend((text.len() as u32).to_le_bytes());
    whole.extend(b"JSON");
    whole.extend(text.as_bytes());
    let read = |bytes: &[u8]| load(bytes, FileLimits::default(), |_| None);
    assert_eq!(read(&whole).unwrap().bodies.len(), 1);
    for (at, byte) in [(4, 1), (12, 0xff), (15, 0xff), (16, b'X')] {
        let mut broken = whole.clone();
        broken[at] = byte;
        assert_eq!(read(&broken).unwrap_err().code(), "bad_file", "{at}");
    }
}

#[test]
fn scl031_changed_numbers_of_a_file_never_panic() {
    let text = file(r#"{"mesh": 0, "scale": [1, 1, 1]}"#, "");
    let digits = text.char_indices().filter(|(_, c)| c.is_ascii_digit());
    for (at, _) in digits {
        for other in [
            "-1",
            "4294967295",
            "18446744073709551615",
            "1e39",
            "null",
            "\"\"",
        ] {
            let changed = [&text[..at], other, &text[at + 1..]].concat();
            let _ = code(&changed);
        }
    }
}

#[test]
#[allow(clippy::disallowed_methods)]
fn scl032_a_small_file_cannot_grow_without_end() {
    // A node in itself, once and many times.
    assert_eq!(
        code(&file(r#"{"children": [0]}"#, "")),
        Err("limit_exceeded")
    );
    let many = vec!["0"; 1000].join(",");
    let node = format!(r#"{{"mesh": 0, "children": [{many}]}}"#);
    assert_eq!(code(&file(&node, "")), Err("limit_exceeded"));
    // Ten nodes that each name the next ten times: ten billion in the end.
    let nodes: Vec<String> = (1..=10)
        .map(|next| {
            format!(
                r#"{{"mesh": 0, "children": [{}]}}"#,
                vec![next.to_string(); 10].join(",")
            )
        })
        .collect();
    let nodes = format!("{}, {{}}", nodes.join(","));
    assert_eq!(code(&file(&nodes, "")), Err("limit_exceeded"));
    // Long lists that many nodes use are not read again and again.
    let uses = vec!["1"; 19_000].join(",");
    let long = vec!["0"; 1_000_000].join(",");
    let begin = std::time::Instant::now();
    let turned = format!(r#"{{"children": [{uses}]}}, {{"translation": [{long}]}}"#);
    assert_eq!(code(&file(&turned, "")), Ok(0));
    let words = vec!["\"\""; 15_000].join(",");
    let named = format!(r#"{{"children": [{words}]}}"#);
    assert_eq!(code(&file(&named, "")), Err("bad_file"));
    assert!(begin.elapsed().as_secs() < 20, "{:?}", begin.elapsed());
    // Few nodes with a mesh of many parts.
    let parts = vec![r#"{"attributes": {"POSITION": 0}}"#; 200].join(",");
    let uses = vec!["1"; 2_000].join(",");
    let nodes = format!(r#"{{"children": [{uses}]}}, {{"mesh": 0}}"#);
    let text = file(&nodes, "").replace(r#"{"attributes": {"POSITION": 0}}"#, &parts);
    assert_eq!(code(&text), Err("limit_exceeded"));
    // The error names an extension, but not a whole book.
    let name = "x".repeat(100_000);
    let text = file("{}", &format!(r#", "extensionsRequired": ["{name}"]"#));
    let error = load(text.as_bytes(), FileLimits::default(), |_| None).unwrap_err();
    assert!(error.to_string().len() < 300);
    let limits = FileLimits {
        bytes: 100,
        ..FileLimits::default()
    };
    let text = file("{}", "");
    let read = load(text.as_bytes(), limits, |_| None);
    assert_eq!(read.unwrap_err().code(), "limit_exceeded");
    // A name that all share is cut.
    let long = "x".repeat(100_000);
    let node = format!(r#"{{"mesh": 0, "name": "{long}"}}"#);
    let text = file(&node, "");
    let read = load(text.as_bytes(), FileLimits::default(), |_| None).unwrap();
    assert_eq!(read.bodies[0].name.len(), 200);
}

#[test]
fn scl033_what_is_not_supported_is_named() {
    let more = r#", "extensionsRequired": ["KHR_draco_mesh_compression"]"#;
    let text = file("{}", more);
    let error = load(text.as_bytes(), FileLimits::default(), |_| None).unwrap_err();
    assert_eq!(error.code(), "unsupported");
    assert!(error.to_string().contains("draco"));
    let text = file("{}", r#", "extensionsRequired": ["a secret of the file"]"#);
    let error = load(text.as_bytes(), FileLimits::default(), |_| None).unwrap_err();
    assert!(!error.to_string().contains("secret"));
    for (length, named) in [(64, true), (65, false)] {
        let name = "x".repeat(length);
        let text = file("{}", &format!(r#", "extensionsRequired": ["{name}"]"#));
        let error = load(text.as_bytes(), FileLimits::default(), |_| None).unwrap_err();
        assert_eq!(error.to_string().contains(&name), named);
    }
}

#[test]
fn scv004_broken_numbers_are_refused() {
    let mesh = Arc::new(Mesh::cuboid([1.0; 3]).unwrap());
    for broken in BROKEN {
        let place = [0.0, broken, 0.0];
        let own = |object: Object3| Scene3::new(vec![object]).is_err();
        let object = || Object3::new(Id::new("a"), "a", Arc::clone(&mesh));
        assert!(
            own(object().at(place)) && own(object().scale(place)),
            "{broken}"
        );
        assert!(own(object().turn([broken; 4])) && own(object().opacity(f32::NAN)));
        assert!(Mesh::cuboid(place).is_err() && Mesh::ball(broken).is_err());
        assert!(Mesh::new(vec![place; 3], None, None, vec![[0, 1, 2]]).is_err());
        assert!(Points::new(vec![place], None, 0.1).is_err());
        assert!(Points::new(vec![[0.0; 3]], None, broken).is_err());
        let circle = Object2::new(Id::new("a"), "a", Figure::Circle { radius: broken });
        assert!(Scene2::new(vec![circle]).is_err());
        assert!(Polygon::new(vec![[0.0, 0.0], [1.0, 0.0], [0.0, broken]]).is_err());
        // Cameras take every number and stay usable.
        let mut camera = Camera3::default();
        camera.zoom(broken);
        camera.orbit(broken, broken);
        camera.pan([broken, broken], [100.0, 100.0]);
        camera.fit([[0.0; 3], [1.0; 3]], [0.0, broken], broken);
        assert!(
            camera.place().iter().all(|n| n.is_finite()),
            "{broken}: {camera:?}"
        );
        let fitted = Camera2::fit([0.0, 0.0, 1.0, 1.0], [0.0, broken], broken);
        assert!(fitted.zoom.is_finite() && fitted.zoom > 0.0);
        let scene = Scene3::new(vec![object()]).unwrap();
        let ray = Ray {
            from: [broken; 3],
            along: [broken; 3],
        };
        assert!(scene.pick(ray, None).is_none(), "{broken}");
    }
}

#[test]
fn scv004_shapes_that_do_not_fit_are_refused() {
    let corners = vec![[0.0; 3]; 3];
    let mesh = |triangle| Mesh::new(corners.clone(), None, None, vec![triangle]).map(|_| ());
    assert_eq!(mesh([0, 1, 3]).unwrap_err().code(), "bad_shape");
    assert!(mesh([0, 0, 0]).is_ok(), "nothing to see, but no error");
    let short = Mesh::new(corners.clone(), None, Some(vec![0.0]), vec![[0, 1, 2]]);
    assert_eq!(short.unwrap_err().code(), "bad_shape");
    assert!(Picture::new(2, 2, vec![0; 15]).is_err());
    assert!(Picture::new(u32::MAX, u32::MAX, Vec::new()).is_err());
    assert!(Polygon::new(vec![[0.0, 0.0], [1.0, 0.0]]).is_err());
    // A polygon that crosses itself draws something or is refused; it does not hang.
    let cross = vec![[0.0, 0.0], [1.0, 1.0], [1.0, 0.0], [0.0, 1.0]];
    let _ = Polygon::new(cross);
    let same = Polygon::new(vec![[1.0, 1.0]; 512]);
    let _ = same;
    let object = |id: &str| Object2::new(Id::new(id), id, Figure::Circle { radius: 1.0 });
    let twice = Scene2::new(vec![object("a"), object("a")]);
    assert_eq!(twice.unwrap_err().code(), "duplicate_id");
    let mut scene = Scene2::new(vec![object("a")]).unwrap();
    let before = scene.revision();
    let changed = scene.change(&Id::new("a"), |o| o.at = [f32::NAN, 0.0]);
    assert_eq!(changed.unwrap_err().code(), "bad_number");
    assert_eq!(scene.get(&Id::new("a")).unwrap().at, [0.0, 0.0]);
    assert_eq!(scene.revision(), before);
    assert_eq!(
        scene.change(&Id::new("b"), |_| {}).unwrap_err().code(),
        "unknown_object"
    );
}
