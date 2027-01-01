//! Maps of the free editor *Tiled* in its JSON form (feature `tiled`).
//!
//! It reads maps with square cells and a fixed size, whose layers are stored as "CSV". What it does
//! not know it refuses, rather than showing another map than the editor.

use std::fmt;

use serde::Deserialize;
use serde::de::{Deserializer, Error, IgnoredAny, MapAccess, SeqAccess, Visitor};

use super::{MAX_TILES, TileKind, TileLayer, TileSet};
use crate::SimError;

/// The most bytes of a map.
pub const MAX_BYTES: usize = 64 << 20;
/// The most layers, sets or objects of a map.
pub const MAX_PARTS: usize = 10_000;
/// The most opening brackets, round an object or a list, in the text of a map. Each may become an
/// object in memory, so this bounds the memory before anything is read.
const MAX_BRACKETS: usize = 300_000;

/// A map that was read.
#[derive(Clone, Debug, PartialEq)]
pub struct TiledMap {
    /// Columns and rows.
    pub size: [u32; 2],
    /// Width and height of a cell in pixels.
    pub tile: [u32; 2],
    /// The layers that show, from the bottom to the top.
    pub layers: Vec<TileLayer>,
    /// The sets of tiles. The pictures of all of them count on: the first picture of a set has the
    /// number [`first`](TiledSet::first) in the layers.
    pub sets: Vec<TiledSet>,
    /// What the tiles mean, from their properties `solid`, `opaque` and `cost`.
    pub kinds: TileSet,
    /// The objects of all layers of objects that show, such as starting places.
    pub objects: Vec<TiledObject>,
}

/// A set of tiles that a map uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TiledSet {
    /// The number of its first picture in the layers.
    pub first: u32,
    /// Its name.
    pub name: String,
    /// The image as the map names it. The host decides whether and how to open it.
    pub image: String,
    /// How many pictures stand side by side.
    pub columns: u32,
    /// How many pictures it has.
    pub count: u32,
}

/// An object of a map: a point or a box. Of an ellipse or a text it is the box around it.
#[derive(Clone, Debug, PartialEq)]
pub struct TiledObject {
    /// Its name.
    pub name: String,
    /// What it is, as the author of the map called it.
    pub class: String,
    /// Left and top in pixels.
    pub at: [f32; 2],
    /// Width and height in pixels; zeros for a point.
    pub size: [f32; 2],
}

#[derive(Deserialize)]
struct RawMap {
    width: u32,
    height: u32,
    tilewidth: u32,
    tileheight: u32,
    #[serde(default)]
    orientation: String,
    #[serde(default)]
    infinite: bool,
    #[serde(default)]
    layers: Vec<RawLayer>,
    #[serde(default)]
    tilesets: Vec<RawSet>,
}

#[derive(Deserialize)]
struct RawLayer {
    #[serde(default)]
    name: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default = "yes")]
    visible: bool,
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
    #[serde(default)]
    data: Option<RawCells>,
    #[serde(default)]
    objects: Vec<RawObject>,
    #[serde(default)]
    layers: Vec<RawLayer>,
    #[serde(default)]
    offsetx: f32,
    #[serde(default)]
    offsety: f32,
    #[serde(default = "one")]
    parallaxx: f32,
    #[serde(default = "one")]
    parallaxy: f32,
    #[serde(default = "one")]
    opacity: f32,
    #[serde(default)]
    tintcolor: Option<IgnoredAny>,
    #[serde(default)]
    mode: Option<String>,
}

impl RawLayer {
    /// Whether it stands or looks otherwise than its cells say.
    fn check(&self) -> Result<(), SimError> {
        let still = [self.offsetx, self.offsety] == [0.0; 2];
        if !still || [self.parallaxx, self.parallaxy] != [1.0; 2] {
            return Err(refuse("a layer is moved against the map"));
        }
        let plain = self.mode.as_deref().is_none_or(|mode| mode == "normal");
        let colored = self.opacity != 1.0 || self.tintcolor.is_some() || !plain;
        if colored && self.kind != "objectgroup" {
            return Err(refuse("a layer is see-through or colored"));
        }
        Ok(())
    }
}

/// Numbers, or a text with packed ones.
enum RawCells {
    Plain(Vec<u32>),
    Packed,
}

impl<'de> Deserialize<'de> for RawCells {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<RawCells, D::Error> {
        struct Cells;
        impl<'de> Visitor<'de> for Cells {
            type Value = RawCells;

            fn expecting(&self, text: &mut fmt::Formatter<'_>) -> fmt::Result {
                text.write_str("the cells of a layer")
            }

            fn visit_str<E: Error>(self, _: &str) -> Result<RawCells, E> {
                Ok(RawCells::Packed)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut from: A) -> Result<RawCells, A::Error> {
                let mut cells = Vec::new();
                while let Some(cell) = from.next_element()? {
                    if cells.len() >= MAX_TILES as usize {
                        return Err(A::Error::custom("too many cells"));
                    }
                    cells.push(cell);
                }
                Ok(RawCells::Plain(cells))
            }
        }
        from.deserialize_any(Cells)
    }
}

#[derive(Deserialize)]
struct RawObject {
    #[serde(default)]
    name: String,
    /// Before version 1.9 and since 1.10.
    #[serde(default, rename = "type")]
    kind: String,
    /// In version 1.9.
    #[serde(default)]
    class: String,
    x: f32,
    y: f32,
    #[serde(default)]
    width: f32,
    #[serde(default)]
    height: f32,
    #[serde(default = "yes")]
    visible: bool,
    #[serde(default)]
    rotation: f32,
    #[serde(default)]
    gid: Option<IgnoredAny>,
    #[serde(default)]
    template: Option<IgnoredAny>,
    #[serde(default)]
    polygon: Option<IgnoredAny>,
    #[serde(default)]
    polyline: Option<IgnoredAny>,
}

impl RawObject {
    fn read(self) -> Result<TiledObject, SimError> {
        let (at, size) = ([self.x, self.y], [self.width, self.height]);
        if !at.iter().chain(&size).all(|n| n.is_finite()) {
            return Err(refuse("an object has no place"));
        }
        if self.template.is_some() {
            return Err(refuse("an object is described in a file of its own"));
        }
        if self.gid.is_some() || self.polygon.is_some() || self.polyline.is_some() {
            return Err(refuse("an object is a picture or a free shape"));
        }
        if self.rotation != 0.0 {
            return Err(refuse("an object is turned"));
        }
        Ok(TiledObject {
            name: self.name,
            class: if self.kind.is_empty() {
                self.class
            } else {
                self.kind
            },
            at,
            size,
        })
    }
}

#[derive(Deserialize)]
struct RawSet {
    firstgid: u32,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    image: String,
    #[serde(default)]
    columns: u32,
    #[serde(default)]
    tilecount: u32,
    #[serde(default)]
    spacing: u32,
    #[serde(default)]
    margin: u32,
    #[serde(default)]
    tilewidth: u32,
    #[serde(default)]
    tileheight: u32,
    #[serde(default)]
    tiles: Vec<RawTile>,
    #[serde(default)]
    tileoffset: Option<RawOffset>,
    #[serde(default)]
    transparentcolor: Option<IgnoredAny>,
}

#[derive(Deserialize)]
struct RawOffset {
    x: f32,
    y: f32,
}

#[derive(Deserialize)]
struct RawTile {
    id: u32,
    #[serde(default)]
    properties: Vec<RawProperty>,
}

#[derive(Deserialize)]
struct RawProperty {
    name: String,
    value: RawValue,
}

/// The value of a property, as far as one of ours can have it.
#[derive(Clone, Copy)]
enum RawValue {
    Switch(bool),
    Number(u64),
    Other,
}

impl<'de> Deserialize<'de> for RawValue {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<RawValue, D::Error> {
        struct Value;
        impl<'de> Visitor<'de> for Value {
            type Value = RawValue;

            fn expecting(&self, text: &mut fmt::Formatter<'_>) -> fmt::Result {
                text.write_str("a value")
            }

            fn visit_bool<E: Error>(self, own: bool) -> Result<RawValue, E> {
                Ok(RawValue::Switch(own))
            }

            fn visit_u64<E: Error>(self, own: u64) -> Result<RawValue, E> {
                Ok(RawValue::Number(own))
            }

            fn visit_i64<E: Error>(self, _: i64) -> Result<RawValue, E> {
                Ok(RawValue::Other)
            }

            fn visit_f64<E: Error>(self, _: f64) -> Result<RawValue, E> {
                Ok(RawValue::Other)
            }

            fn visit_str<E: Error>(self, _: &str) -> Result<RawValue, E> {
                Ok(RawValue::Other)
            }

            fn visit_unit<E: Error>(self) -> Result<RawValue, E> {
                Ok(RawValue::Other)
            }

            fn visit_seq<A: SeqAccess<'de>>(self, mut from: A) -> Result<RawValue, A::Error> {
                while from.next_element::<IgnoredAny>()?.is_some() {}
                Ok(RawValue::Other)
            }

            fn visit_map<A: MapAccess<'de>>(self, mut from: A) -> Result<RawValue, A::Error> {
                while from.next_entry::<IgnoredAny, IgnoredAny>()?.is_some() {}
                Ok(RawValue::Other)
            }
        }
        from.deserialize_any(Value)
    }
}

fn one() -> f32 {
    1.0
}

fn yes() -> bool {
    true
}

fn refuse(reason: &'static str) -> SimError {
    SimError::InvalidMap { reason }
}

fn bounded(count: usize, what: &'static str) -> Result<(), SimError> {
    if count <= MAX_PARTS {
        return Ok(());
    }
    let limit = MAX_PARTS as u64;
    Err(SimError::LimitExceeded { what, limit })
}

impl TiledMap {
    /// Reads a map from the text of a file that ends in `.tmj` or `.json`.
    pub fn read(text: &str) -> Result<TiledMap, SimError> {
        if text.len() > MAX_BYTES {
            let (what, limit) = ("bytes of a map", MAX_BYTES as u64);
            return Err(SimError::LimitExceeded { what, limit });
        }
        let opens = text.bytes().filter(|byte| matches!(byte, b'{' | b'['));
        if opens.count() > MAX_BRACKETS {
            let (what, limit) = ("brackets in a map", MAX_BRACKETS as u64);
            return Err(SimError::LimitExceeded { what, limit });
        }
        let raw: RawMap =
            serde_json::from_str(text).map_err(|_| refuse("it is no map of Tiled in JSON"))?;
        if raw.orientation != "orthogonal" {
            return Err(refuse("only maps with square cells can be read"));
        }
        if raw.infinite {
            return Err(refuse("the map has no fixed size"));
        }
        if raw.tilewidth == 0 || raw.tileheight == 0 {
            return Err(refuse("the cells have no size"));
        }
        let mut map = TiledMap {
            size: [raw.width, raw.height],
            tile: [raw.tilewidth, raw.tileheight],
            layers: Vec::new(),
            sets: Vec::new(),
            kinds: TileSet::default(),
            objects: Vec::new(),
        };
        bounded(raw.tilesets.len(), "sets of tiles")?;
        for set in raw.tilesets {
            map.add_set(set)?;
        }
        map.sets.sort_by_key(|set| set.first);
        map.add_layers(raw.layers)?;
        Ok(map)
    }

    fn add_set(&mut self, set: RawSet) -> Result<(), SimError> {
        if set.source.is_some() {
            return Err(refuse(
                "the tiles are in a file of their own; embed them in the map",
            ));
        }
        if set.spacing > 0 || set.margin > 0 {
            return Err(refuse("the pictures of the tiles have gaps between them"));
        }
        if [set.tilewidth, set.tileheight] != self.tile {
            return Err(refuse("the tiles have another size than the cells"));
        }
        if set.columns == 0 || set.image.is_empty() {
            return Err(refuse("the tiles are not in one image"));
        }
        let moved = set.tileoffset.is_some_and(|by| [by.x, by.y] != [0.0; 2]);
        if moved || set.transparentcolor.is_some() {
            return Err(refuse(
                "the pictures of the tiles are moved or lose a color",
            ));
        }
        let first = set.firstgid.checked_sub(1);
        let first = first.ok_or(refuse("a set of tiles starts at 0"))?;
        for tile in set.tiles {
            if tile.id >= set.tilecount {
                return Err(refuse("a set of tiles describes a tile that it has not"));
            }
            let mut kind = TileKind::default();
            let mut known = false;
            for RawProperty { name, value } in tile.properties {
                let wrong = refuse("a property of a tile has the wrong type");
                match (name.as_str(), value) {
                    ("solid", RawValue::Switch(own)) => kind.solid = own,
                    ("opaque", RawValue::Switch(own)) => kind.opaque = own,
                    ("cost", RawValue::Number(own)) => {
                        kind.cost = u8::try_from(own).map_err(|_| wrong)?;
                    }
                    ("solid" | "opaque" | "cost", _) => return Err(wrong),
                    _ => continue,
                }
                known = true;
            }
            if known {
                self.kinds.set(first.saturating_add(tile.id), kind)?;
            }
        }
        self.sets.push(TiledSet {
            first,
            name: set.name,
            image: set.image,
            columns: set.columns,
            count: set.tilecount,
        });
        Ok(())
    }

    /// Whether one of the sets, which are in order, has this picture.
    fn has(&self, picture: u32) -> bool {
        let after = self.sets.partition_point(|set| set.first <= picture);
        let set = after.checked_sub(1).and_then(|at| self.sets.get(at));
        set.is_some_and(|set| picture - set.first < set.count)
    }

    fn add_layers(&mut self, layers: Vec<RawLayer>) -> Result<(), SimError> {
        // JSON cannot be nested deep enough to exhaust the stack: its reader allows 128 levels.
        for layer in layers.into_iter().filter(|layer| layer.visible) {
            bounded(self.layers.len() + 1, "layers")?;
            layer.check()?;
            match layer.kind.as_str() {
                "tilelayer" => {
                    let Some(RawCells::Plain(cells)) = layer.data else {
                        return Err(refuse(
                            "the cells are packed; store the map with CSV layers",
                        ));
                    };
                    if [layer.width, layer.height] != self.size {
                        return Err(refuse("a layer has another size than the map"));
                    }
                    let [width, height] = self.size;
                    let own = TileLayer::from_raw(layer.name, width, height, cells)?;
                    if own.tiles().any(|(_, tile)| !self.has(tile.picture())) {
                        return Err(refuse("a cell has a tile that no set has"));
                    }
                    self.layers.push(own);
                }
                "objectgroup" => {
                    bounded(self.objects.len() + layer.objects.len(), "objects")?;
                    for object in layer.objects.into_iter().filter(|object| object.visible) {
                        self.objects.push(object.read()?);
                    }
                }
                "group" => self.add_layers(layer.layers)?,
                "imagelayer" => return Err(refuse("the map has a layer with an image")),
                _ => return Err(refuse("the map has a layer of an unknown kind")),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::Tile;

    const MAP: &str = r#"{
      "width": 3, "height": 2, "tilewidth": 16, "tileheight": 16,
      "orientation": "orthogonal", "infinite": false, "version": "1.10",
      "layers": [
        {"type": "tilelayer", "name": "ground", "width": 3, "height": 2, "visible": true,
         "data": [1, 2, 0, 2147483650, 6, 1]},
        {"type": "tilelayer", "name": "notes", "width": 3, "height": 2, "visible": false,
         "data": "packed"},
        {"type": "group", "name": "more", "layers": [
          {"type": "objectgroup", "name": "things", "objects": [
            {"name": "start", "type": "player", "x": 24, "y": 8.5, "point": true},
            {"name": "zone", "class": "goal", "x": 1, "y": 2, "width": 3, "height": 4}]}]}],
      "tilesets": [
        {"firstgid": 1, "name": "earth", "image": "earth.png", "columns": 4, "tilecount": 4,
         "tilewidth": 16, "tileheight": 16,
         "tiles": [{"id": 1, "properties": [
           {"name": "solid", "type": "bool", "value": true},
           {"name": "color", "type": "string", "value": "red"},
           {"name": "cost", "type": "int", "value": 0}]}]},
        {"firstgid": 5, "name": "sky", "image": "sky.png", "columns": 2, "tilecount": 2,
         "tilewidth": 16, "tileheight": 16}]
    }"#;

    #[test]
    fn tlm020_a_map_of_tiled_is_read() {
        let map = TiledMap::read(MAP).unwrap();
        assert_eq!(
            (map.size, map.tile, map.layers.len()),
            ([3, 2], [16, 16], 1)
        );
        let ground = &map.layers[0];
        assert_eq!(ground.get([2, 0]), None);
        assert_eq!(ground.get([0, 1]), Some(Tile::new(1).mirrored()));
        assert!(map.kinds.kind(Tile::new(1)).solid);
        assert_eq!(ground.costs(&map.kinds, 1), [1, 0, 1, 0, 1, 1]);
        assert_eq!(map.sets[1].first, 4);
        let [start, zone] = &map.objects[..] else {
            panic!("{:?}", map.objects);
        };
        assert_eq!((&*start.class, start.at), ("player", [24.0, 8.5]));
        assert_eq!((&*zone.class, zone.size), ("goal", [3.0, 4.0]));
    }

    #[test]
    fn tlm021_other_maps_are_refused_with_a_reason() {
        let change = |from: &str, to: &str| {
            assert!(MAP.contains(from), "{from}");
            TiledMap::read(&MAP.replacen(from, to, 1))
                .unwrap_err()
                .to_string()
        };
        assert!(change("orthogonal", "hexagonal").contains("square"));
        assert!(change("\"infinite\": false", "\"infinite\": true").contains("fixed size"));
        assert!(change("[1, 2, 0, 2147483650, 6, 1]", "\"eJw=\"").contains("packed"));
        assert!(change("[1, 2, 0,", "[1, 2,").contains("number of cells"));
        assert!(change("\"name\": \"earth\"", "\"source\": \"a.tsj\"").contains("embed"));
        assert!(change("\"columns\": 4", "\"columns\": 4, \"margin\": 1").contains("gaps"));
        assert!(change("\"value\": true", "\"value\": 3").contains("type"));
        assert!(change("\"firstgid\": 1,", "\"firstgid\": 0,").contains("starts at 0"));
        assert!(
            change(
                "\"width\": 3, \"height\": 2, \"tilew",
                "\"width\": 4, \"height\": 2, \"tilew"
            )
            .contains("another size")
        );
        // A tile that no set has, in a layer and in a set.
        assert!(change("[1, 2, 0,", "[1, 7, 0,").contains("no set has"));
        assert!(change("{\"id\": 1,", "{\"id\": 4,").contains("has not"));
        let drawn = "\"name\": \"ground\",";
        for (more, reason) in [
            ("\"offsetx\": 4", "moved"),
            ("\"offsety\": -1.5", "moved"),
            ("\"parallaxx\": 0.5", "moved"),
            ("\"opacity\": 0.5", "see-through"),
            ("\"tintcolor\": \"#ff0000\"", "colored"),
            ("\"mode\": \"add\"", "colored"),
        ] {
            assert!(
                change(drawn, &format!("{drawn} {more},")).contains(reason),
                "{more}"
            );
        }
        let group = "\"type\": \"group\",";
        assert!(change(group, &format!("{group} \"offsetx\": 4,")).contains("moved"));
        for (more, reason) in [
            ("\"gid\": 3", "picture"),
            ("\"polygon\": [{\"x\": 1, \"y\": 2}]", "free shape"),
            ("\"polyline\": []", "free shape"),
            ("\"rotation\": 45", "turned"),
            ("\"template\": \"a.tj\"", "file of its own"),
        ] {
            let to = format!("\"name\": \"zone\", {more},");
            assert!(
                change("\"name\": \"zone\",", &to).contains(reason),
                "{more}"
            );
        }
        let images = "\"columns\": 4,";
        for more in [
            "\"tileoffset\": {\"x\": 1, \"y\": 0}",
            "\"transparentcolor\": \"#f0f\"",
        ] {
            assert!(
                change(images, &format!("{images} {more},")).contains("moved or lose"),
                "{more}"
            );
        }
        assert!(TiledMap::read("{").is_err());
        let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
        assert!(TiledMap::read(&deep).is_err());
    }

    #[test]
    fn tlm022_small_texts_cannot_become_large_in_memory() {
        let many = |part: &str, count: usize| vec![part; count].join(",");
        let with = |from: &str, to: &str| TiledMap::read(&MAP.replacen(from, to, 1));
        // The reader takes a list for an object too.
        for (list, part) in [
            ("layers", "{}"),
            ("layers", "[\"\",\"\"]"),
            ("tilesets", "[1]"),
            ("tiles", "[0]"),
            ("objects", "[\"\",\"\",\"\",0,0]"),
        ] {
            let begin = format!("\"{list}\": [");
            let refused = with(&begin, &format!("{begin}{},", many(part, 300_001)));
            assert_eq!(
                refused.unwrap_err().code(),
                "limit_exceeded",
                "{list} {part}"
            );
        }
        // Cells end at the most that a layer may have, and other values are not kept at all.
        let cells = format!("[{}]", many("0", MAX_TILES as usize + 1));
        let refused = with("[1, 2, 0, 2147483650, 6, 1]", &cells);
        assert_eq!(refused.unwrap_err().code(), "invalid_map");
        let value = format!("[[{}], {{\"a\": null}}, -1, 0.5]", many("[]", 100_000));
        assert!(with("\"red\"", &value).is_ok());
    }
}
