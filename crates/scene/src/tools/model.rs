//! Reading glTF 2.0 files with their surfaces, joints and motions.
//!
//! [`super::load`] reads bodies in plain colors. [`load_model`] also reads materials with their
//! pictures, colors at corners, skins and animations. The host opens files and decodes pictures.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::{Affine3A, Mat4};
use rune_kit_extended::model::base::Id;
use serde_json::Value;

use super::gltf::{
    File, FileLimits, MAX_DEPTH, MAX_NAME, bad, base64, below, floats, list, note, number,
    placement, shown, unsupported,
};
use crate::error::SceneError;
use crate::flat::{MAX_OBJECTS, Picture};
use crate::solid::{
    Clip, Joint, Keys, MAX_KEYS, MAX_RIG, Material, Mesh, Object3, Place3, Pose, Rig, Skin, Track,
    Way, around, moved_box,
};

/// How much of a file [`load_model`] reads at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelLimits {
    /// Bytes, nodes and triangles.
    pub file: FileLimits,
    /// Pixels of all pictures together.
    pub pixels: usize,
    /// Keys of all motions together, each counted as often as it is used.
    pub keys: usize,
}

impl Default for ModelLimits {
    fn default() -> ModelLimits {
        ModelLimits {
            file: FileLimits::default(),
            pixels: 256 << 20,
            keys: MAX_KEYS,
        }
    }
}

/// One mesh of a model.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelPart {
    /// The name of its node, or what stands in for it.
    pub name: String,
    /// The triangles. Parts that use the same mesh share them.
    pub mesh: Arc<Mesh>,
    /// The surface. Parts that use the same material share it.
    pub material: Arc<Material>,
    /// Below 1 for a surface that is see-through.
    pub opacity: f32,
    /// The joint of [`Model::rig`] to which it is fixed, if it has no skin.
    pub joint: usize,
    /// The joints that its corners follow.
    pub skin: Option<Arc<Skin>>,
}

/// What a file holds: meshes on joints, and motions. Every node of the file is a joint.
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    /// The nodes of the file.
    pub rig: Arc<Rig>,
    /// The meshes in the order of the nodes.
    pub parts: Vec<ModelPart>,
    /// The motions.
    pub clips: Vec<Arc<Clip>>,
    /// What the file has and this package leaves out, such as "morph targets".
    pub left_out: Vec<&'static str>,
}

impl Model {
    /// The motion with a name.
    pub fn clip(&self, name: &str) -> Option<&Arc<Clip>> {
        self.clips.iter().find(|clip| clip.name() == name)
    }

    /// Objects for a scene that show the model in a pose at a place, with ids that start with
    /// `prefix`. Ask again for each new pose; the meshes and surfaces stay the same.
    pub fn objects(
        &self,
        prefix: &str,
        pose: &Pose,
        place: &Place3,
    ) -> Result<Vec<Object3>, SceneError> {
        place.check()?;
        let joints = self.rig.matrices(pose);
        let whole = place.matrix();
        let mut postures = BTreeMap::new();
        let parts = self.parts.iter().enumerate();
        let objects = parts.map(|(at, part)| {
            let id = Id::new(format!("{prefix}{at}"));
            let object = Object3::new(id, part.name.clone(), Arc::clone(&part.mesh))
                .white()
                .material(Arc::clone(&part.material))
                .opacity(part.opacity);
            let Some(skin) = &part.skin else {
                let joint = joints.get(part.joint).copied().unwrap_or_default();
                let (scale, turn, at) = (whole * joint).to_scale_rotation_translation();
                let object = object.at(at.to_array()).turn(turn.to_array());
                return Ok(object.scale(scale.to_array()));
            };
            // The parts of a figure share one posture.
            let key = Arc::as_ptr(skin);
            let posture = match postures.get(&key) {
                Some(posture) => Arc::clone(posture),
                None => {
                    let posture = skin.follow(&joints, |place| *place)?;
                    postures.insert(key, Arc::clone(&posture));
                    posture
                }
            };
            let object = object.at(place.at).turn(place.turn).scale(place.scale);
            Ok(object.posture(posture))
        });
        objects.collect()
    }

    /// The smallest box around it in a pose.
    pub fn bounds(&self, pose: &Pose) -> Option<[[f32; 3]; 2]> {
        let joints = self.rig.matrices(pose);
        let boxes = self.parts.iter().filter_map(|part| match &part.skin {
            Some(skin) => skin
                .follow(&joints, |place| *place)
                .ok()?
                .bounds(&part.mesh),
            None => Some(moved_box(joints.get(part.joint)?, part.mesh.bounds())),
        });
        boxes.reduce(around)
    }
}

/// What the reader knows of extensions that a file may require.
const TILES: &str = "KHR_texture_transform";
const STRENGTH: &str = "KHR_materials_emissive_strength";

/// Reads a file with its surfaces, joints and motions.
///
/// `file` gives the bytes of another file that this one names, such as `model.bin` or `wood.png`,
/// or nothing; the name comes from the file and is not checked, so the host must not use it as a
/// path without a check of its own. `picture` decodes the bytes of a PNG or JPEG file, or gives
/// nothing; it should refuse pictures that are too large before it decodes them.
pub fn load_model(
    bytes: &[u8],
    limits: ModelLimits,
    mut file: impl FnMut(&str) -> Option<Vec<u8>>,
    picture: impl FnMut(&[u8]) -> Option<Picture>,
) -> Result<Model, SceneError> {
    let read = File::open(bytes, limits.file, &mut file, &[TILES, STRENGTH])?;
    let left = read.left;
    let mut reader = Reader {
        file: &read,
        limits,
        files: file,
        decode: picture,
        left_out: Vec::new(),
        bytes: left,
        pixels: limits.pixels,
        pictures: BTreeMap::new(),
        mixed: BTreeMap::new(),
        materials: BTreeMap::new(),
    };
    reader.model()
}

/// A mesh with its surface and the opacity of it.
type Part = (Arc<Mesh>, Arc<Material>, f32);

struct Reader<'a, F, P> {
    file: &'a File,
    limits: ModelLimits,
    files: F,
    decode: P,
    left_out: Vec<&'static str>,
    /// Bytes and pixels that may still be read.
    bytes: usize,
    pixels: usize,
    /// Pictures by their number, or nothing for those that are not there.
    pictures: BTreeMap<usize, Option<Arc<Picture>>>,
    /// Pictures of surfaces by the numbers of the two that they come from.
    mixed: BTreeMap<(usize, Option<usize>), Option<Arc<Picture>>>,
    materials: BTreeMap<Option<usize>, (Arc<Material>, f32)>,
}

/// Where the joints of the nodes are, and the nodes with a mesh.
struct Nodes {
    joints: BTreeMap<usize, usize>,
    /// The joint, the mesh and the skin.
    meshes: Vec<(usize, usize, Option<usize>)>,
}

impl<F, P> Reader<'_, F, P>
where
    F: FnMut(&str) -> Option<Vec<u8>>,
    P: FnMut(&[u8]) -> Option<Picture>,
{
    fn model(&mut self) -> Result<Model, SceneError> {
        let root = &self.file.root;
        if root
            .get("extensions")
            .and_then(|own| own.get("KHR_lights_punctual"))
            .is_some()
        {
            note(&mut self.left_out, "lights");
        }
        let (rig, nodes) = self.nodes()?;
        let mut skins = Vec::new();
        for skin in list(root, "skins") {
            skins.push(Arc::new(self.skin(skin, &nodes.joints)?));
        }
        let mut read = 0;
        let mut meshes: Vec<Vec<Part>> = Vec::new();
        for mesh in list(root, "meshes") {
            let mut parts = Vec::new();
            for entry in list(mesh, "primitives") {
                parts.extend(self.part(entry, &mut read)?);
            }
            meshes.push(parts);
        }
        let parts = self.parts(&rig, &nodes, &meshes, &skins)?;
        let clips = self.clips(&nodes.joints)?;
        Ok(Model {
            rig: Arc::new(rig),
            parts,
            clips,
            left_out: std::mem::take(&mut self.left_out),
        })
    }

    /// The nodes of the scene as joints, each after the one above it.
    fn nodes(&self) -> Result<(Rig, Nodes), SceneError> {
        let root = &self.file.root;
        let limit = self.limits.file.nodes.min(MAX_RIG);
        let scene = list(root, "scenes").get(number(root, "scene").unwrap_or(0));
        let mut joints: Vec<Joint> = Vec::new();
        let mut nodes = Nodes {
            joints: BTreeMap::new(),
            meshes: Vec::new(),
        };
        // The nodes to be read, each with the joint above it and how deep it lies.
        let mut open: Vec<(usize, Option<usize>, usize)> = Vec::new();
        if let Some(scene) = scene {
            below(&mut open, list(scene, "nodes"), None, 0, limit)?;
        }
        while let Some((at, parent, depth)) = open.pop() {
            if joints.len() >= limit || depth > MAX_DEPTH {
                let what = "nodes";
                return Err(SceneError::TooMany { what, limit });
            }
            let node = self.file.entry("nodes", at)?;
            let own = joints.len();
            if nodes.joints.insert(at, own).is_some() {
                return bad("a node stands below two others");
            }
            below(
                &mut open,
                list(node, "children"),
                Some(own),
                depth + 1,
                limit,
            )?;
            let (scale, turn, place) = placement(node).to_scale_rotation_translation();
            let name = node.get("name").and_then(Value::as_str).unwrap_or_default();
            joints.push(Joint {
                name: name.chars().take(MAX_NAME).collect(),
                parent,
                rest: Place3 {
                    at: place.to_array(),
                    turn: turn.to_array(),
                    scale: scale.to_array(),
                },
            });
            if let Some(mesh) = number(node, "mesh") {
                nodes.meshes.push((own, mesh, number(node, "skin")));
            }
        }
        Ok((Rig::new(joints)?, nodes))
    }

    fn skin(&self, skin: &Value, joints: &BTreeMap<usize, usize>) -> Result<Skin, SceneError> {
        let own = list(skin, "joints").iter().map(|joint| {
            let node = usize::try_from(joint.as_u64()?).ok()?;
            joints.get(&node).copied()
        });
        let Some(own) = own.collect::<Option<Vec<usize>>>() else {
            return bad("a skin names a joint that is not in the scene");
        };
        let back = match number(skin, "inverseBindMatrices") {
            Some(at) => {
                let mut numbers = self.file.numbers(at, 16)?;
                if numbers.count < own.len() {
                    return bad("a skin needs one matrix for each joint");
                }
                // Many skins can name the same long list.
                numbers.count = own.len();
                let all = numbers.parts::<16>()?;
                all.iter()
                    .map(|own| Affine3A::from_mat4(Mat4::from_cols_array(own)))
                    .collect()
            }
            None => vec![Affine3A::IDENTITY; own.len()],
        };
        Skin::from_parts(own, back)
    }

    /// One part of a mesh with its surface.
    fn part(&mut self, entry: &Value, read: &mut usize) -> Result<Option<Part>, SceneError> {
        let limit = self.limits.file.triangles;
        let file = self.file;
        let Some(mut mesh) = file.triangles(entry, limit, read, &mut self.left_out)? else {
            return Ok(None);
        };
        let place = |name: &str| number(entry.get("attributes")?, name);
        let count = match place("POSITION") {
            Some(at) => file.numbers(at, 3)?.count,
            None => 0,
        };
        // The number is checked before the list is read.
        let of_corners = |at: usize, width: usize| {
            let numbers = file.numbers(at, width)?;
            if numbers.count != count {
                return bad("a mesh needs one entry for each of its corners");
            }
            Ok(numbers)
        };
        if !list(entry, "targets").is_empty() {
            note(&mut self.left_out, "morph targets");
        }
        if let Some(at) = place("TEXCOORD_0") {
            mesh = mesh.with_uvs(of_corners(at, 2)?.parts()?)?;
        }
        if let Some(at) = place("COLOR_0") {
            let numbers = of_corners(at, 4).or_else(|_| of_corners(at, 3))?;
            let colors = numbers.parts::<4>()?.into_iter().map(|[r, g, b, _]| {
                let [r, g, b] = shown([r, g, b]).map(|part| (part * 255.0).round() as u8);
                [r, g, b, 255]
            });
            mesh = mesh.with_colors(colors.collect())?;
        }
        if let (Some(joints), Some(weights)) = (place("JOINTS_0"), place("WEIGHTS_0")) {
            if place("JOINTS_1").is_some() {
                note(&mut self.left_out, "more than four joints at a corner");
            }
            let joints = of_corners(joints, 4)?;
            let all = (0..joints.count).map(|at| {
                let joint = |part: usize| u16::try_from(joints.word(at, part)).unwrap_or(u16::MAX);
                [joint(0), joint(1), joint(2), joint(3)]
            });
            mesh = mesh.with_skin(all.collect(), of_corners(weights, 4)?.parts()?)?;
        }
        let (material, opacity) = self.material(number(entry, "material"))?;
        Ok(Some((Arc::new(mesh), material, opacity)))
    }

    fn material(&mut self, at: Option<usize>) -> Result<(Arc<Material>, f32), SceneError> {
        if let Some(own) = self.materials.get(&at) {
            return Ok(own.clone());
        }
        let own = match at {
            Some(at) => self.read_material(self.file.entry("materials", at)?)?,
            // glTF calls it metal, but without anything around it that would be nearly black.
            None => (Material::new().rough(1.0), 1.0),
        };
        let own = (Arc::new(own.0), own.1);
        self.materials.insert(at, own.clone());
        Ok(own)
    }

    fn read_material(&mut self, entry: &Value) -> Result<(Material, f32), SceneError> {
        let nothing = Value::Null;
        let surface = entry.get("pbrMetallicRoughness").unwrap_or(&nothing);
        let part = |name: &str, other: f32| {
            let own = surface.get(name).and_then(Value::as_f64);
            own.map_or(other, |own| own as f32).clamp(0.0, 1.0)
        };
        let [r, g, b, a] = floats(surface, "baseColorFactor").unwrap_or([1.0; 4]);
        let [r, g, b] = shown([r, g, b]);
        let a = a.clamp(0.0, 1.0);
        let mut own = Material::new()
            .rough(part("roughnessFactor", 1.0))
            .metal(part("metallicFactor", 1.0));
        let color = surface.get("baseColorTexture");
        if let Some(picture) = self.picture_of(color)? {
            own = own.picture(picture);
        }
        if let Some(tiles) = self.tiles(color) {
            own = own.tiles(tiles);
        }
        let directions = entry.get("normalTexture");
        if let Some(picture) = self.picture_of(directions)? {
            let relief = directions.and_then(|own| own.get("scale")?.as_f64());
            own = own.directions(picture).relief(relief.unwrap_or(1.0) as f32);
        }
        let rough = surface.get("metallicRoughnessTexture");
        if let Some(picture) = self.rough_picture(rough, entry.get("occlusionTexture"))? {
            own = own.surface(picture);
        }
        let glow: [f32; 3] = floats(entry, "emissiveFactor").unwrap_or_default();
        let strength = entry.get("extensions").and_then(|own| own.get(STRENGTH));
        let strength = strength.and_then(|own| own.get("emissiveStrength")?.as_f64());
        let strength = strength.unwrap_or(1.0).clamp(0.0, 1000.0) as f32;
        own = own.glow(glow.map(|part| bright(part.clamp(0.0, 1.0) * strength)));
        if let Some(picture) = self.picture_of(entry.get("emissiveTexture"))? {
            own = own.glow_picture(picture);
        }
        let mut opacity = 1.0;
        let mut kept = 1.0;
        match entry.get("alphaMode").and_then(Value::as_str) {
            Some("BLEND") => {
                // A solid object would stay solid where its picture is see-through.
                opacity = if color.is_some() {
                    a.min(SEE_THROUGH)
                } else {
                    a
                };
            }
            Some("MASK") => {
                let below = entry.get("alphaCutoff").and_then(Value::as_f64);
                own = own.cut_out(below.unwrap_or(0.5).clamp(0.0, 1.0) as f32);
                kept = a;
            }
            _ => {}
        }
        Ok((own.color([r, g, b, kept]), opacity))
    }

    /// How often a picture repeats, if the file says so.
    fn tiles(&mut self, texture: Option<&Value>) -> Option<[f32; 2]> {
        let own = texture?.get("extensions")?.get(TILES)?;
        let moved = |name: &str| own.get(name).is_some();
        if moved("offset") || moved("rotation") || moved("texCoord") {
            note(&mut self.left_out, "moved pictures");
        }
        floats(own, "scale")
    }

    /// The picture that a texture of a material names.
    fn picture_of(&mut self, texture: Option<&Value>) -> Result<Option<Arc<Picture>>, SceneError> {
        match self.image_of(texture)? {
            Some(image) => self.picture(image),
            None => Ok(None),
        }
    }

    /// The number of the image that a texture of a material names.
    fn image_of(&mut self, texture: Option<&Value>) -> Result<Option<usize>, SceneError> {
        let Some(texture) = texture else {
            return Ok(None);
        };
        if number(texture, "texCoord").unwrap_or(0) != 0 {
            note(&mut self.left_out, "second places in pictures");
            return Ok(None);
        }
        let Some(at) = number(texture, "index") else {
            return bad("a material names no picture");
        };
        let image = number(self.file.entry("textures", at)?, "source");
        if image.is_none() {
            note(&mut self.left_out, "pictures");
        }
        Ok(image)
    }

    fn picture(&mut self, image: usize) -> Result<Option<Arc<Picture>>, SceneError> {
        if let Some(own) = self.pictures.get(&image) {
            return Ok(own.clone());
        }
        let entry = self.file.entry("images", image)?;
        let given = match entry.get("uri").and_then(Value::as_str) {
            Some(uri) if uri.starts_with("data:") => base64(uri),
            Some(uri) => (self.files)(uri),
            None => None,
        };
        if let Some(given) = &given {
            let left = self.bytes.checked_sub(given.len());
            let (what, limit) = ("bytes", self.limits.file.bytes);
            self.bytes = left.ok_or(SceneError::TooMany { what, limit })?;
        }
        let bytes = match (&given, number(entry, "bufferView")) {
            (Some(given), _) => Some(given.as_slice()),
            (None, Some(view)) => Some(self.file.view(view)?),
            (None, None) => None,
        };
        let own = bytes.and_then(|bytes| (self.decode)(bytes));
        match &own {
            Some(own) => self.count_pixels(own)?,
            None => note(&mut self.left_out, "pictures"),
        }
        let own = own.map(Arc::new);
        self.pictures.insert(image, own.clone());
        Ok(own)
    }

    fn count_pixels(&mut self, own: &Picture) -> Result<(), SceneError> {
        let [width, height] = own.size();
        let left = self.pixels.checked_sub(width as usize * height as usize);
        let (what, limit) = ("pixels", self.limits.pixels);
        self.pixels = left.ok_or(SceneError::TooMany { what, limit })?;
        Ok(())
    }

    /// The picture of how open, rough and metal a surface is. The file can have the first in a
    /// picture of its own; where it has none, the surface is open.
    fn rough_picture(
        &mut self,
        rough: Option<&Value>,
        open: Option<&Value>,
    ) -> Result<Option<Arc<Picture>>, SceneError> {
        let (rough, open) = (self.image_of(rough)?, self.image_of(open)?);
        let Some(rough) = rough else {
            if open.is_some() {
                note(&mut self.left_out, "pictures of shade");
            }
            return Ok(None);
        };
        if open == Some(rough) {
            return self.picture(rough);
        }
        if let Some(own) = self.mixed.get(&(rough, open)) {
            return Ok(own.clone());
        }
        let own = self.picture(rough)?;
        let shade = open.map(|open| self.picture(open)).transpose()?.flatten();
        let mut made = None;
        if let Some(own) = own {
            self.count_pixels(&own)?;
            let fits = shade.as_ref().filter(|shade| shade.size() == own.size());
            if shade.is_some() && fits.is_none() {
                note(&mut self.left_out, "pictures of shade");
            }
            let mut pixels = own.pixels().to_vec();
            let (all, _) = pixels.as_chunks_mut::<4>();
            for (at, pixel) in all.iter_mut().enumerate() {
                let shade = fits.and_then(|shade| shade.pixels().get(at * 4));
                pixel[0] = shade.copied().unwrap_or(255);
            }
            let [width, height] = own.size();
            made = Some(Arc::new(Picture::new(width, height, pixels)?));
        }
        self.mixed.insert((rough, open), made.clone());
        Ok(made)
    }

    fn parts(
        &self,
        rig: &Rig,
        nodes: &Nodes,
        meshes: &[Vec<Part>],
        skins: &[Arc<Skin>],
    ) -> Result<Vec<ModelPart>, SceneError> {
        let (mut all, mut triangles) = (Vec::new(), 0);
        for (joint, mesh, skin) in &nodes.meshes {
            let Some(parts) = meshes.get(*mesh) else {
                return bad("it names a part that is not there");
            };
            let skin = match skin.map(|skin| skins.get(skin)) {
                Some(None) => return bad("it names a part that is not there"),
                Some(own) => own,
                None => None,
            };
            for (mesh, material, opacity) in parts {
                triangles += mesh.triangle_count();
                let limit = self.limits.file.triangles;
                if triangles > limit {
                    let what = "triangles";
                    return Err(SceneError::TooMany { what, limit });
                }
                if all.len() == MAX_OBJECTS {
                    let (what, limit) = ("bodies", MAX_OBJECTS);
                    return Err(SceneError::TooMany { what, limit });
                }
                let skin = skin.filter(|_| mesh.has_skin()).cloned();
                let too_few = |skin: &Arc<Skin>| skin.joint_count() < mesh.joint_count();
                if skin.as_ref().is_some_and(too_few) {
                    return bad("a mesh follows a joint that its skin does not have");
                }
                let name = rig.joints().get(*joint).map(|own| own.name.clone());
                let name = name.filter(|name| !name.is_empty());
                all.push(ModelPart {
                    name: name.unwrap_or_else(|| (all.len() + 1).to_string()),
                    mesh: Arc::clone(mesh),
                    material: Arc::clone(material),
                    opacity: *opacity,
                    joint: *joint,
                    skin,
                });
            }
        }
        Ok(all)
    }

    fn clips(&mut self, joints: &BTreeMap<usize, usize>) -> Result<Vec<Arc<Clip>>, SceneError> {
        let (mut clips, mut keys) = (Vec::new(), 0);
        for (at, entry) in list(&self.file.root, "animations").iter().enumerate() {
            let mut tracks = Vec::new();
            for channel in list(entry, "channels") {
                tracks.extend(self.track(entry, channel, joints, &mut keys)?);
            }
            let name = entry.get("name").and_then(Value::as_str);
            let name = name.filter(|name| !name.is_empty());
            let name = name.map(|name| name.chars().take(MAX_NAME).collect());
            let name = name.unwrap_or_else(|| (at + 1).to_string());
            clips.push(Arc::new(Clip::new(name, tracks)?));
        }
        Ok(clips)
    }

    /// The keys of one joint, or nothing for what does not move a joint of the scene.
    fn track(
        &mut self,
        motion: &Value,
        channel: &Value,
        joints: &BTreeMap<usize, usize>,
        keys: &mut usize,
    ) -> Result<Option<Track>, SceneError> {
        let target = channel.get("target");
        let node = target.and_then(|target| number(target, "node"));
        let Some(joint) = node.and_then(|node| joints.get(&node).copied()) else {
            return Ok(None);
        };
        let path = target.and_then(|target| target.get("path")?.as_str());
        let width = match path {
            Some("translation" | "scale") => 3,
            Some("rotation") => 4,
            _ => {
                note(&mut self.left_out, "morph targets");
                return Ok(None);
            }
        };
        let sampler = number(channel, "sampler");
        let sampler = sampler.and_then(|at| list(motion, "samplers").get(at));
        let named = |name: &str| number(sampler?, name);
        let (Some(input), Some(output)) = (named("input"), named("output")) else {
            return bad("a motion has no keys");
        };
        let way = sampler.and_then(|own| own.get("interpolation")?.as_str());
        let way = match way {
            None | Some("LINEAR") => Way::Line,
            Some("STEP") => Way::Step,
            Some("CUBICSPLINE") => Way::Curve,
            Some(_) => return unsupported("the way between two keys"),
        };
        let (times, values) = (
            self.file.numbers(input, 1)?,
            self.file.numbers(output, width)?,
        );
        // Many channels may name the same bytes, so the keys count before they are read.
        *keys += times.count + values.count;
        if *keys > self.limits.keys {
            let (what, limit) = ("keys", self.limits.keys);
            return Err(SceneError::TooMany { what, limit });
        }
        let times = times.parts::<1>()?.into_iter().map(|[time]| time);
        Ok(Some(Track {
            joint,
            times: times.collect(),
            keys: match path {
                Some("translation") => Keys::At(values.parts()?),
                Some("scale") => Keys::Scale(values.parts()?),
                _ => Keys::Turn(values.parts()?),
            },
            way,
        }))
    }
}

/// The opacity of an object whose picture is see-through in places.
const SEE_THROUGH: f32 = 0.999;

/// Light as sRGB, also above 1.
fn bright(light: f32) -> f32 {
    if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    }
}
