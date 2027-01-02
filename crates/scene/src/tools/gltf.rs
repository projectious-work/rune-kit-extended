//! Reading glTF 2.0 files, as text (`.gltf`) or in one piece (`.glb`), with limits.
//!
//! The host reads the file and gives its bytes; this package opens nothing. Meshes with triangles,
//! places of nodes and plain colors of materials are read. Pictures, bones, morph targets and
//! animations are left out, and a file that requires an extension is refused.

use std::sync::Arc;

use glam::{Affine3A, Mat4, Quat, Vec3};
use serde_json::Value;

use crate::error::SceneError;
use crate::flat::MAX_OBJECTS;
use crate::solid::{MAX_TRIANGLES, MAX_VERTICES, Mesh, Object3};
use crate::tone::{Tone, srgb};
use rune_kit_extended::model::base::Id;

/// How much of a file is read at most.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileLimits {
    /// Bytes of the file and of its buffers together.
    pub bytes: usize,
    /// Nodes, each counted as often as it is used.
    pub nodes: usize,
    /// Triangles, each counted as often as it is used.
    pub triangles: usize,
}

impl Default for FileLimits {
    fn default() -> FileLimits {
        FileLimits {
            bytes: 256 << 20,
            nodes: 20_000,
            triangles: MAX_TRIANGLES,
        }
    }
}

/// Bytes of the text of a file at most, whatever the host allows: read, it needs many times its size.
const MAX_TEXT: usize = 64 << 20;
/// Characters of the name of a body at most, because many nodes can share one.
pub(super) const MAX_NAME: usize = 200;
/// How deep nodes may lie within each other.
pub(super) const MAX_DEPTH: usize = 64;

/// One mesh of a file with its place.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// The name of its node, or what stands in for it.
    pub name: String,
    /// The triangles. Bodies that use the same mesh share them.
    pub mesh: Arc<Mesh>,
    /// Where it is.
    pub at: [f32; 3],
    /// Its turn as a quaternion x, y, z, w.
    pub turn: [f32; 4],
    /// How much larger it is along its own axes.
    pub scale: [f32; 3],
    /// The color of its material in sRGB, with its opacity.
    pub color: [f32; 4],
}

/// What a file holds.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bodies {
    /// The meshes in the order of the nodes.
    pub bodies: Vec<Body>,
    /// What the file has and this package leaves out, such as "pictures".
    pub left_out: Vec<&'static str>,
}

impl Bodies {
    /// Objects for a scene, with ids that start with `prefix`.
    pub fn objects(&self, prefix: &str) -> Vec<Object3> {
        let bodies = self.bodies.iter().enumerate();
        bodies
            .map(|(at, body)| {
                let id = Id::new(format!("{prefix}{at}"));
                let [r, g, b, opacity] = body.color;
                Object3::new(id, body.name.clone(), Arc::clone(&body.mesh))
                    .at(body.at)
                    .turn(body.turn)
                    .scale(body.scale)
                    .tone(Tone::Fixed([r, g, b]))
                    .opacity(opacity)
            })
            .collect()
    }
}

pub(super) fn bad<T>(reason: &'static str) -> Result<T, SceneError> {
    Err(SceneError::BadFile { reason })
}

pub(super) fn unsupported<T>(what: impl Into<String>) -> Result<T, SceneError> {
    Err(SceneError::Unsupported { what: what.into() })
}

/// Reads a file. `buffer` gives the bytes of another file that this one names, such as
/// `model.bin`, or nothing; the name comes from the file and is not checked, so the host must not
/// use it as a path without a check of its own.
pub fn load(
    bytes: &[u8],
    limits: FileLimits,
    buffer: impl FnMut(&str) -> Option<Vec<u8>>,
) -> Result<Bodies, SceneError> {
    File::open(bytes, limits, buffer, &[])?.bodies(limits)
}

fn too_large(limits: FileLimits) -> SceneError {
    let (what, limit) = ("bytes", limits.bytes);
    SceneError::TooMany { what, limit }
}

impl File {
    /// Reads the text and the bytes of a file. Of the extensions that it requires, only those in
    /// `known` are accepted.
    pub(super) fn open(
        bytes: &[u8],
        limits: FileLimits,
        mut buffer: impl FnMut(&str) -> Option<Vec<u8>>,
        known: &[&str],
    ) -> Result<File, SceneError> {
        if bytes.len() > limits.bytes {
            return Err(too_large(limits));
        }
        let (text, own) = split(bytes)?;
        if text.len() > MAX_TEXT {
            let (what, limit) = ("bytes of text", MAX_TEXT);
            return Err(SceneError::TooMany { what, limit });
        }
        let Ok(root) = serde_json::from_slice::<Value>(text) else {
            return bad("it is not valid JSON");
        };
        if !str_at(&root, &["asset", "version"]).is_some_and(|v| v.starts_with("2.")) {
            return bad("it is not glTF 2.0");
        }
        let required = list(&root, "extensionsRequired").iter();
        let is_known = |name: &&Value| name.as_str().is_some_and(|name| known.contains(&name));
        if let Some(name) = required.clone().find(|name| !is_known(name)) {
            // The names of extensions hold no other characters; anything else stays out of the
            // error.
            let plain = |name: &&str| {
                name.len() <= 64 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            };
            return unsupported(name.as_str().filter(plain).unwrap_or("an extension"));
        }
        let mut left = limits.bytes - bytes.len();
        let mut buffers = Vec::new();
        for (at, entry) in list(&root, "buffers").iter().enumerate() {
            let data = match entry.get("uri").and_then(Value::as_str) {
                None if at == 0 => own.map(<[u8]>::to_vec),
                None => None,
                Some(uri) if uri.starts_with("data:") => base64(uri),
                Some(uri) => buffer(uri),
            };
            let Some(data) = data else {
                return bad("the bytes of a buffer are missing");
            };
            let rest = left.checked_sub(data.len());
            left = rest.ok_or_else(|| too_large(limits))?;
            buffers.push(data);
        }
        Ok(File {
            root,
            buffers,
            left,
        })
    }
}

/// The text and the bytes of a file, which are together in a `.glb`.
fn split(bytes: &[u8]) -> Result<(&[u8], Option<&[u8]>), SceneError> {
    if !bytes.starts_with(b"glTF") {
        return Ok((bytes, None));
    }
    let word = |at: usize| {
        let part = bytes.get(at..at + 4)?;
        Some(u32::from_le_bytes(part.try_into().ok()?) as usize)
    };
    if word(4) != Some(2) {
        return bad("it is not glTF 2.0");
    }
    let chunk = |at: usize, kind: &[u8; 4]| {
        let long = word(at)?;
        let named = bytes.get(at + 4..at + 8)? == kind;
        let from = at + 8;
        let data = bytes.get(from..from.checked_add(long)?)?;
        named.then_some((data, from + long))
    };
    let Some((text, next)) = chunk(12, b"JSON") else {
        return bad("its parts do not fit together");
    };
    Ok((text, chunk(next, b"BIN\0").map(|(data, _)| data)))
}

/// The bytes of a `data:` address in base 64.
pub(super) fn base64(uri: &str) -> Option<Vec<u8>> {
    let (_, text) = uri.split_once(";base64,")?;
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut count) = (0_u32, 0_u32);
    for byte in text.bytes().filter(|b| *b != b'=') {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = (bits << 6) | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push((bits >> count) as u8);
            bits &= (1 << count) - 1;
        }
    }
    Some(out)
}

pub(super) fn list<'a>(value: &'a Value, name: &str) -> &'a [Value] {
    let entry = value.get(name).and_then(Value::as_array);
    entry.map_or(&[], Vec::as_slice)
}

pub(super) fn number(value: &Value, name: &str) -> Option<usize> {
    usize::try_from(value.get(name)?.as_u64()?).ok()
}

pub(super) fn str_at<'a>(value: &'a Value, path: &[&str]) -> Option<&'a str> {
    path.iter()
        .try_fold(value, |value, name| value.get(name))?
        .as_str()
}

/// `N` numbers of a list; `None` when they are not there or not numbers.
pub(super) fn floats<const N: usize>(value: &Value, name: &str) -> Option<[f32; N]> {
    // Whole lists are not read, because many nodes can name a node with a long one.
    let list = value.get(name)?.as_array().filter(|l| l.len() == N)?;
    let numbers: Option<Vec<f32>> = list.iter().map(|n| Some(n.as_f64()? as f32)).collect();
    numbers?.try_into().ok()
}

/// A file whose text and bytes are read.
pub(super) struct File {
    pub(super) root: Value,
    buffers: Vec<Vec<u8>>,
    /// Bytes that may still be read.
    pub(super) left: usize,
}

/// One part of a mesh with its color.
type Part = (Arc<Mesh>, [f32; 4]);

impl File {
    pub(super) fn entry(&self, name: &str, at: usize) -> Result<&Value, SceneError> {
        let missing = SceneError::BadFile {
            reason: "it names a part that is not there",
        };
        list(&self.root, name).get(at).ok_or(missing)
    }

    /// The numbers of an accessor in groups of `width`.
    pub(super) fn numbers(&self, at: usize, width: usize) -> Result<Numbers<'_>, SceneError> {
        let accessor = self.entry("accessors", at)?;
        if accessor.get("sparse").is_some() {
            return unsupported("sparse accessors");
        }
        let kind = accessor.get("type").and_then(Value::as_str);
        let expected = match kind {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            Some("MAT4") => 16,
            _ => 0,
        };
        let kind = number(accessor, "componentType").unwrap_or(0);
        let size = match kind {
            5120 if width > 1 => 1,
            5122 if width > 1 => 2,
            5121 => 1,
            5123 => 2,
            5125 | 5126 => 4,
            _ => return unsupported("the kind of a number"),
        };
        let count = number(accessor, "count").unwrap_or(0);
        if expected != width || count == 0 {
            return bad("the numbers of a mesh do not fit");
        }
        if count > MAX_VERTICES.max(MAX_TRIANGLES * 3) {
            let limit = MAX_VERTICES;
            let what = "corners of a mesh";
            return Err(SceneError::TooMany { what, limit });
        }
        let Some(view) = number(accessor, "bufferView") else {
            return bad("the bytes of a mesh are missing");
        };
        let view = self.entry("bufferViews", view)?;
        let buffer = number(view, "buffer").and_then(|at| self.buffers.get(at));
        let from = number(view, "byteOffset").unwrap_or(0);
        let long = number(view, "byteLength").unwrap_or(0);
        let start = number(accessor, "byteOffset").unwrap_or(0);
        let step = number(view, "byteStride").unwrap_or(size * width);
        let end = (count - 1)
            .checked_mul(step)
            .and_then(|n| n.checked_add(size * width))
            .and_then(|n| n.checked_add(start));
        let bytes = buffer.and_then(|b| b.get(from..from.checked_add(long)?));
        let Some(bytes) =
            bytes.filter(|_| step >= size * width && end.is_some_and(|end| end <= long))
        else {
            return bad("a mesh reaches beyond its bytes");
        };
        Ok(Numbers {
            bytes: bytes.get(start..).unwrap_or_default(),
            count,
            step,
            size,
            width,
            kind,
        })
    }

    /// The bytes of a part of a buffer, such as a picture.
    pub(super) fn view(&self, at: usize) -> Result<&[u8], SceneError> {
        let view = self.entry("bufferViews", at)?;
        let buffer = number(view, "buffer").and_then(|at| self.buffers.get(at));
        let from = number(view, "byteOffset").unwrap_or(0);
        let long = number(view, "byteLength").unwrap_or(0);
        let bytes = buffer.and_then(|b| b.get(from..from.checked_add(long)?));
        let missing = SceneError::BadFile {
            reason: "it names bytes that are not there",
        };
        bytes.ok_or(missing)
    }

    /// The triangles of one part of a mesh, or nothing for lines and points. `read` counts what the
    /// meshes of a file need together.
    pub(super) fn triangles(
        &self,
        entry: &Value,
        limit: usize,
        read: &mut usize,
        left_out: &mut Vec<&'static str>,
    ) -> Result<Option<Mesh>, SceneError> {
        if number(entry, "mode").unwrap_or(4) != 4 {
            note(left_out, "lines, points and strips");
            return Ok(None);
        }
        let place = |name: &str| number(entry.get("attributes")?, name);
        let Some(positions) = place("POSITION") else {
            return bad("a mesh has no places");
        };
        let positions = self.numbers(positions, 3)?;
        let normals = place("NORMAL").map(|at| self.numbers(at, 3)).transpose()?;
        if normals.as_ref().is_some_and(|n| n.count != positions.count) {
            return bad("a mesh needs one normal for each corner");
        }
        let corners = number(entry, "indices").map(|at| self.numbers(at, 1));
        let corners = corners.transpose()?;
        // Many meshes may name the same bytes, so what they need together counts, before it
        // is read.
        let count = corners.as_ref().map_or(positions.count, |c| c.count);
        *read += positions.count.div_ceil(3) + count.div_ceil(3);
        if *read > limit {
            let what = "triangles";
            return Err(SceneError::TooMany { what, limit });
        }
        let normals = normals.map(|n| n.vectors()).transpose()?;
        let corners: Vec<u32> = match corners {
            Some(numbers) => (0..count).map(|i| numbers.word(i, 0)).collect(),
            None => (0..count as u32).collect(),
        };
        let positions = positions.vectors()?;
        let (triangles, _) = corners.as_chunks::<3>();
        Mesh::new(positions, normals, None, triangles.to_vec()).map(Some)
    }

    /// The parts of a mesh.
    fn parts(
        &self,
        at: usize,
        limit: usize,
        read: &mut usize,
        left_out: &mut Vec<&'static str>,
    ) -> Result<Vec<Part>, SceneError> {
        let mut parts = Vec::new();
        for entry in list(self.entry("meshes", at)?, "primitives") {
            if let Some(mesh) = self.triangles(entry, limit, read, left_out)? {
                parts.push((Arc::new(mesh), self.color(entry, left_out)?));
            }
        }
        Ok(parts)
    }

    fn color(
        &self,
        entry: &Value,
        left_out: &mut Vec<&'static str>,
    ) -> Result<[f32; 4], SceneError> {
        let white = [1.0, 1.0, 1.0, 1.0];
        let Some(at) = number(entry, "material") else {
            return Ok(white);
        };
        let material = self.entry("materials", at)?;
        let Some(surface) = material.get("pbrMetallicRoughness") else {
            return Ok(white);
        };
        if surface.get("baseColorTexture").is_some() {
            note(left_out, "pictures");
        }
        let [r, g, b, a] = floats(surface, "baseColorFactor").unwrap_or(white);
        let [r, g, b] = shown([r, g, b]);
        let blends = material.get("alphaMode").and_then(Value::as_str) == Some("BLEND");
        let opacity = if blends { a.clamp(0.0, 1.0) } else { 1.0 };
        Ok([r, g, b, opacity])
    }

    fn bodies(&self, limits: FileLimits) -> Result<Bodies, SceneError> {
        let mut out = Bodies::default();
        if !list(&self.root, "animations").is_empty() {
            note(&mut out.left_out, "animations");
        }
        if !list(&self.root, "skins").is_empty() {
            note(&mut out.left_out, "bones");
        }
        let mut meshes = Vec::new();
        let mut read = 0;
        for at in 0..list(&self.root, "meshes").len() {
            meshes.push(self.parts(at, limits.triangles, &mut read, &mut out.left_out)?);
        }
        let scene = number(&self.root, "scene").unwrap_or(0);
        let roots = list(&self.root, "scenes").get(scene);
        let mut open = Vec::new();
        if let Some(scene) = roots {
            below(
                &mut open,
                list(scene, "nodes"),
                Affine3A::IDENTITY,
                0,
                limits.nodes,
            )?;
        }
        let (mut nodes, mut triangles) = (0, 0);
        while let Some((at, above, depth)) = open.pop() {
            nodes += 1;
            if nodes > limits.nodes || depth > MAX_DEPTH {
                let (what, limit) = ("nodes", limits.nodes);
                return Err(SceneError::TooMany { what, limit });
            }
            let node = self.entry("nodes", at)?;
            let place = above * placement(node);
            below(
                &mut open,
                list(node, "children"),
                place,
                depth + 1,
                limits.nodes,
            )?;
            let Some(mesh) = number(node, "mesh") else {
                continue;
            };
            let Some(parts) = meshes.get(mesh) else {
                return bad("it names a part that is not there");
            };
            let (scale, turn, at) = place.to_scale_rotation_translation();
            for (mesh, color) in parts {
                triangles += mesh.triangle_count();
                if triangles > limits.triangles {
                    let (what, limit) = ("triangles", limits.triangles);
                    return Err(SceneError::TooMany { what, limit });
                }
                if out.bodies.len() == MAX_OBJECTS {
                    let (what, limit) = ("bodies", MAX_OBJECTS);
                    return Err(SceneError::TooMany { what, limit });
                }
                let name = node.get("name").and_then(Value::as_str);
                let name = name.filter(|name| !name.is_empty());
                let count = out.bodies.len() + 1;
                let body = Body {
                    name: name.map_or_else(
                        || count.to_string(),
                        |name| name.chars().take(MAX_NAME).collect(),
                    ),
                    mesh: Arc::clone(mesh),
                    at: at.to_array(),
                    turn: turn.to_array(),
                    scale: scale.to_array(),
                    color: *color,
                };
                let numbers = [&body.at[..], &body.turn, &body.scale].concat();
                crate::error::check(&numbers, "a node")?;
                out.bodies.push(body);
            }
        }
        Ok(out)
    }
}

/// A color of a file, which counts light, as sRGB.
pub(super) fn shown(light: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = light.map(|part| part.clamp(0.0, 1.0));
    let [r, g, b, _] = srgb(rune::Color { r, g, b, a: 1.0 });
    [r, g, b]
}

/// Notes once that something is left out.
pub(super) fn note(left_out: &mut Vec<&'static str>, what: &'static str) {
    if !left_out.contains(&what) {
        left_out.push(what);
    }
}

/// Puts nodes onto the pile of those to be read, the first one on top. The number is checked before
/// the list is read.
pub(super) fn below<T: Copy>(
    open: &mut Vec<(usize, T, usize)>,
    nodes: &[Value],
    above: T,
    depth: usize,
    limit: usize,
) -> Result<(), SceneError> {
    if open.len() + nodes.len() > limit {
        let what = "nodes";
        return Err(SceneError::TooMany { what, limit });
    }
    for node in nodes.iter().rev() {
        let Some(at) = node.as_u64().and_then(|n| usize::try_from(n).ok()) else {
            return bad("a node is not named by its number");
        };
        open.push((at, above, depth));
    }
    Ok(())
}

/// The place of a node within the one above it.
pub(super) fn placement(node: &Value) -> Affine3A {
    if let Some(columns) = floats::<16>(node, "matrix") {
        return Affine3A::from_mat4(Mat4::from_cols_array(&columns));
    }
    let scale = floats(node, "scale").unwrap_or([1.0; 3]);
    let turn = floats(node, "rotation").unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let at = floats(node, "translation").unwrap_or([0.0; 3]);
    let turn = Quat::from_array(turn);
    let turn = if turn.length_squared() > 1e-6 {
        turn.normalize()
    } else {
        Quat::IDENTITY
    };
    Affine3A::from_scale_rotation_translation(Vec3::from(scale), turn, Vec3::from(at))
}

/// Numbers within bytes, whose limits are checked.
pub(super) struct Numbers<'a> {
    bytes: &'a [u8],
    pub(super) count: usize,
    step: usize,
    size: usize,
    width: usize,
    /// The number that glTF has for the kind of its numbers.
    kind: usize,
}

impl Numbers<'_> {
    fn vectors(&self) -> Result<Vec<[f32; 3]>, SceneError> {
        if self.size != 4 {
            return unsupported("the kind of a number");
        }
        let read = |i, part| f32::from_bits(self.word(i, part));
        Ok((0..self.count)
            .map(|i| [read(i, 0), read(i, 1), read(i, 2)])
            .collect())
    }

    /// The numbers from 0 to 1 or from -1 to 1 that bytes and short words stand for, and those of
    /// real numbers as they are. `N` is at least the width.
    pub(super) fn parts<const N: usize>(&self) -> Result<Vec<[f32; N]>, SceneError> {
        let read: fn(u32) -> f32 = match self.kind {
            5120 => |word| (f32::from(word as u8 as i8) / 127.0).max(-1.0),
            5121 => |word| f32::from(word as u8) / 255.0,
            5122 => |word| (f32::from(word as u16 as i16) / 32767.0).max(-1.0),
            5123 => |word| f32::from(word as u16) / 65535.0,
            5126 => f32::from_bits,
            _ => return unsupported("the kind of a number"),
        };
        let group = |at: usize| {
            let part = |part: usize| (part < self.width).then(|| read(self.word(at, part)));
            std::array::from_fn(|at| part(at).unwrap_or(0.0))
        };
        Ok((0..self.count).map(group).collect())
    }

    /// The bits of one number, filled up with zeros.
    pub(super) fn word(&self, at: usize, part: usize) -> u32 {
        let from = at * self.step + part * self.size;
        let bytes = self.bytes.get(from..from + self.size).unwrap_or_default();
        bytes
            .iter()
            .rev()
            .fold(0, |word, byte| (word << 8) | u32::from(*byte))
    }
}
