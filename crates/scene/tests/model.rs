//! Reading figures with surfaces, joints and motions, also from broken and hostile files.

#![allow(clippy::unwrap_used)]

use std::fmt::Write as _;
use std::sync::Arc;

use rune_kit_extended::model::base::Id;
use rune_kit_extended_scene::SceneError;
use rune_kit_extended_scene::flat::Picture;
use rune_kit_extended_scene::solid::{Place3, Player, Scene3};
use rune_kit_extended_scene::tools::{FileLimits, Model, ModelLimits, load_model};

/// A file in one piece that grows part by part.
#[derive(Default)]
struct Maker {
    bytes: Vec<u8>,
    views: Vec<String>,
    accessors: Vec<String>,
}

impl Maker {
    fn view(&mut self, bytes: &[u8]) -> usize {
        while !self.bytes.len().is_multiple_of(4) {
            self.bytes.push(0);
        }
        self.views.push(format!(
            r#"{{"buffer": 0, "byteOffset": {}, "byteLength": {}}}"#,
            self.bytes.len(),
            bytes.len()
        ));
        self.bytes.extend(bytes);
        self.views.len() - 1
    }

    fn numbers(&mut self, kind: u32, width: &str, count: usize, bytes: &[u8]) -> usize {
        let view = self.view(bytes);
        self.accessors.push(format!(
            r#"{{"bufferView": {view}, "componentType": {kind}, "count": {count}, "type": "{width}"}}"#
        ));
        self.accessors.len() - 1
    }

    fn floats<const N: usize>(&mut self, all: &[[f32; N]]) -> usize {
        let width = match N {
            1 => "SCALAR",
            2 => "VEC2",
            3 => "VEC3",
            4 => "VEC4",
            _ => "MAT4",
        };
        let bytes: Vec<u8> = all
            .as_flattened()
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect();
        self.numbers(5126, width, all.len(), &bytes)
    }

    fn file(self, more: &str) -> Vec<u8> {
        let mut text = format!(
            r#"{{"asset": {{"version": "2.0"}}, "buffers": [{{"byteLength": {}}}],
            "bufferViews": [{}], "accessors": [{}], {more}}}"#,
            self.bytes.len(),
            self.views.join(","),
            self.accessors.join(","),
        );
        while !text.len().is_multiple_of(4) {
            text.push(' ');
        }
        let mut file = b"glTF\x02\0\0\0\0\0\0\0".to_vec();
        file.extend((text.len() as u32).to_le_bytes());
        file.extend(b"JSON");
        file.extend(text.as_bytes());
        file.extend((self.bytes.len() as u32).to_le_bytes());
        file.extend(b"BIN\0");
        file.extend(self.bytes);
        file
    }
}

/// An upright square whose upper edge follows the joint "tip", which turns by a quarter within two
/// seconds, and a second one on a fixed node. `more` adds entries of the root.
fn figure(material: &str, more: &str) -> Vec<u8> {
    let mut own = Maker::default();
    let at = own.floats(&[
        [-0.5, 0.0, 0.0],
        [0.5, 0.0, 0.0],
        [0.5, 2.0, 0.0],
        [-0.5, 2.0, 0.0],
    ]);
    let uv = own.floats(&[[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
    let color = own.numbers(
        5121,
        "VEC4",
        4,
        &[
            [255, 255, 255, 255],
            [255, 0, 0, 255],
            [0, 255, 0, 255],
            [0, 0, 255, 255],
        ]
        .concat(),
    );
    let joints = own.numbers(
        5121,
        "VEC4",
        4,
        &[[0, 0, 0, 0], [0, 0, 0, 0], [1, 0, 0, 0], [1, 0, 0, 0]].concat(),
    );
    let weights = own.floats(&[[1.0, 0.0, 0.0, 0.0]; 4]);
    let corners = own.numbers(5123, "SCALAR", 6, &[0, 0, 1, 0, 2, 0, 0, 0, 2, 0, 3, 0]);
    let upright = |y: f32| {
        [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -y, 0.0, 1.0,
        ]
    };
    let back = own.floats(&[upright(0.0), upright(1.0)]);
    let times = own.floats(&[[0.0], [2.0]]);
    let half = std::f32::consts::FRAC_PI_4;
    let turns = own.floats(&[[0.0, 0.0, 0.0, 1.0], [0.0, 0.0, half.sin(), half.cos()]]);
    let image = own.view(b"a picture");
    let mut root = format!(
        r#""scenes": [{{"nodes": [0, 3]}}],
        "nodes": [
            {{"name": "base", "children": [1, 2]}},
            {{"name": "tip", "translation": [0, 1, 0]}},
            {{"name": "figure", "mesh": 0, "skin": 0}},
            {{"name": "fixed", "mesh": 0, "translation": [5, 0, 0], "scale": [2, 2, 2]}}
        ],
        "meshes": [{{"primitives": [{{"material": 0, "indices": {corners}, "attributes":
            {{"POSITION": {at}, "TEXCOORD_0": {uv}, "COLOR_0": {color},
              "JOINTS_0": {joints}, "WEIGHTS_0": {weights}}}}}]}}],
        "skins": [{{"joints": [0, 1], "inverseBindMatrices": {back}}}],
        "animations": [{{"name": "bow",
            "samplers": [{{"input": {times}, "output": {turns}}}],
            "channels": [{{"sampler": 0, "target": {{"node": 1, "path": "rotation"}}}}]}}],
        "materials": [{material}],
        "textures": [{{"source": 0}}, {{"source": 1}}],
        "images": [{{"bufferView": {image}, "mimeType": "image/png"}}, {{"uri": "shade.png"}}]"#
    );
    write!(root, "{more}").unwrap();
    own.file(&root)
}

/// Stands in for a decoder: two pixels whose red says from where the bytes came.
fn decoded(bytes: &[u8]) -> Option<Picture> {
    let red = match bytes {
        b"a picture" => 10,
        b"shade" => 77,
        _ => return None,
    };
    Picture::new(2, 1, vec![red, 20, 30, 255, red, 20, 30, 0]).ok()
}

fn read(bytes: &[u8]) -> Result<Model, SceneError> {
    let file = |name: &str| (name == "shade.png").then(|| b"shade".to_vec());
    load_model(bytes, ModelLimits::default(), file, decoded)
}

const WOOD: &str = r#"{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}}}"#;

fn near(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-4)
}

#[test]
fn mvf030_a_figure_has_its_joints_its_skin_and_its_motion() {
    let model = read(&figure(WOOD, "")).unwrap();
    assert!(model.left_out.is_empty(), "{:?}", model.left_out);
    let names: Vec<&str> = model
        .rig
        .joints()
        .iter()
        .map(|joint| &*joint.name)
        .collect();
    assert_eq!(names, ["base", "tip", "figure", "fixed"]);
    let [figure, fixed] = &model.parts[..] else {
        panic!("{:?}", model.parts);
    };
    assert!(figure.skin.is_some() && fixed.skin.is_none());
    assert!(
        Arc::ptr_eq(&figure.mesh, &fixed.mesh) && Arc::ptr_eq(&figure.material, &fixed.material)
    );
    // At rest the figure looks like its mesh.
    let objects = model
        .objects("m", &model.rig.rest(), &Place3::at([0.0, 0.0, 1.0]))
        .unwrap();
    assert_eq!(objects[0].id, Id::new("m0"));
    let [low, high] = objects[0].bounds();
    assert!(
        near(low, [-0.5, 0.0, 1.0]) && near(high, [0.5, 2.0, 1.0]),
        "{low:?} {high:?}"
    );
    let [low, high] = objects[1].bounds();
    assert!(
        near(low, [4.0, 0.0, 1.0]) && near(high, [6.0, 4.0, 1.0]),
        "{low:?} {high:?}"
    );
    // At the end of the motion the upper edge, one above the joint, lies beside it.
    let mut player = Player::new(Arc::clone(&model.rig));
    player.play(Arc::clone(model.clip("bow").unwrap()), false, 0.0);
    player.advance(5.0);
    let objects = model
        .objects("m", &player.pose(), &Place3::default())
        .unwrap();
    let [low, high] = objects[0].bounds();
    assert!(
        near(low, [-1.0, 0.0, 0.0]) && near(high, [0.5, 1.5, 0.0]),
        "{low:?} {high:?}"
    );
    let [low, high] = model.bounds(&player.pose()).unwrap();
    assert!(
        near(low, [-1.0, 0.0, 0.0]) && near(high, [6.0, 4.0, 0.0]),
        "{low:?} {high:?}"
    );
    Scene3::new(objects).unwrap();
}

#[test]
fn mvf031_the_host_gives_pictures_and_what_is_missing_is_named() {
    let both = r#"{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0},
        "metallicRoughnessTexture": {"index": 0}},
        "occlusionTexture": {"index": 1}, "emissiveFactor": [1, 1, 1]}"#;
    let model = read(&figure(both, "")).unwrap();
    assert!(model.left_out.is_empty(), "{:?}", model.left_out);
    let shown = format!("{:?}", model.parts[0].material);
    assert_eq!(shown.matches("Picture(2 x 1)").count(), 2, "{shown}");
    let without = load_model(
        &figure(both, ""),
        ModelLimits::default(),
        |_| None,
        |_| None,
    );
    let without = without.unwrap();
    assert_eq!(without.left_out, ["pictures"]);
    assert!(!format!("{:?}", without.parts[0].material).contains("Picture("));
}

#[test]
fn mvf030_materials_keep_their_numbers() {
    let all = r#"{"alphaMode": "MASK", "alphaCutoff": 0.3, "emissiveFactor": [0, 1, 0],
        "extensions": {"KHR_materials_emissive_strength": {"emissiveStrength": 4}},
        "pbrMetallicRoughness": {"baseColorFactor": [1, 0.2140411, 0, 0.5],
            "roughnessFactor": 0.25, "metallicFactor": 0.75, "baseColorTexture": {"index": 0,
            "extensions": {"KHR_texture_transform": {"scale": [3, 2]}}}}}"#;
    let required = r#", "extensionsRequired":
        ["KHR_texture_transform", "KHR_materials_emissive_strength"]"#;
    let model = read(&figure(all, required)).unwrap();
    let shown = format!("{:?}", model.parts[0].material);
    for part in [
        "color: [0.99999994, 0.49999994, 0.0, 0.5]",
        "rough: 0.25",
        "metal: 0.75",
        "cut: 0.3",
        "tiles: [3.0, 2.0]",
        "glow: [0.0, 1.8",
    ] {
        assert!(shown.contains(part), "{part} in {shown}");
    }
    assert_eq!(model.parts[0].opacity, 1.0);
    let glass = r#"{"alphaMode": "BLEND",
        "pbrMetallicRoughness": {"baseColorFactor": [1, 1, 1, 0.25]}}"#;
    assert_eq!(read(&figure(glass, "")).unwrap().parts[0].opacity, 0.25);
}

/// Replaces a part of the text by one of the same length, filled up with spaces.
fn changed(file: &[u8], from: &str, to: &str) -> Vec<u8> {
    let at = file
        .windows(from.len())
        .position(|own| own == from.as_bytes())
        .unwrap();
    let mut file = file.to_vec();
    let to = format!("{to:<width$}", width = from.len());
    assert_eq!(to.len(), from.len());
    file[at..at + from.len()].copy_from_slice(to.as_bytes());
    file
}

#[test]
fn mvf032_what_is_left_out_is_named_and_limits_hold() {
    let lights = r#", "extensions": {"KHR_lights_punctual": {"lights": []}}"#;
    assert_eq!(read(&figure(WOOD, lights)).unwrap().left_out, ["lights"]);
    let file = figure(WOOD, "");
    let morph = changed(&file, r#""path": "rotation""#, r#""path": "weights""#);
    let morph = read(&morph).unwrap();
    assert_eq!(morph.left_out, ["morph targets"]);
    let limited = |limits: ModelLimits| {
        let read = load_model(&file, limits, |_| None, decoded);
        read.map(|_| ()).map_err(|error| error.to_string())
    };
    let all = ModelLimits::default();
    assert_eq!(limited(all), Ok(()));
    let limit = |name: &str, limits| {
        let error = limited(limits).unwrap_err();
        assert!(error.contains(name), "{error}");
    };
    limit("keys", ModelLimits { keys: 3, ..all });
    limit("pixels", ModelLimits { pixels: 1, ..all });
    let own = |file| ModelLimits { file, ..all };
    let most = FileLimits::default();
    limit("nodes", own(FileLimits { nodes: 3, ..most }));
    limit(
        "triangles",
        own(FileLimits {
            triangles: 3,
            ..most
        }),
    );
    limit("bytes", own(FileLimits { bytes: 900, ..most }));
}

#[test]
fn mvf033_what_does_not_fit_is_refused() {
    let file = figure(WOOD, "");
    for (from, to) in [
        // A joint that is not in the scene, and too few joints.
        (r#""joints": [0, 1]"#, r#""joints": [0, 9]"#),
        (r#""joints": [0, 1]"#, r#""joints": [0]"#),
        // A node below two others, and one below itself.
        (r#""nodes": [0, 3]"#, r#""nodes": [0, 1]"#),
        (r#""children": [1, 2]"#, r#""children": [1, 0]"#),
        (r#""skin": 0"#, r#""skin": 7"#),
        (r#""source": 0"#, r#""source": 9"#),
        (r#""sampler": 0"#, r#""sampler": 5"#),
        (r#""material": 0"#, r#""material": 4"#),
    ] {
        let error = read(&changed(&file, from, to)).unwrap_err();
        assert_eq!(error.code(), "bad_file", "{to}: {error}");
    }
}

#[test]
fn mvf033_cut_and_changed_files_end_with_an_error_or_a_result() {
    let file = figure(WOOD, "");
    for end in (0..file.len()).step_by(3) {
        let _ = read(&file[..end]);
    }
    let mut seed = 7_u64;
    let mut next = |below: usize| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (seed >> 33) as usize % below
    };
    let (mut whole, mut drawn) = (0, 0);
    for _ in 0..5000 {
        let mut broken = file.clone();
        for _ in 0..1 + next(3) {
            let at = next(broken.len());
            broken[at] = if next(2) == 0 {
                b"0123456789-e.[]{},\""[next(19)]
            } else {
                next(256) as u8
            };
        }
        let Ok(model) = read(&broken) else {
            continue;
        };
        whole += 1;
        for clip in &model.clips {
            let pose = clip.pose(&model.rig, 1.3);
            if let Ok(objects) = model.objects("m", &pose, &Place3::default()) {
                drawn += usize::from(Scene3::new(objects).is_ok());
            }
        }
    }
    assert!(whole > 500 && drawn > 400, "{whole} {drawn}");
}
