//! Maps of the free editor *Tiled* in its JSON form (feature `tiled`).
//!
//! It reads maps with square cells and a fixed size, whose layers are stored as "CSV". What it does
//! not know it refuses, rather than showing another map than the editor.

use serde::Deserialize;

use super::{TileKind, TileLayer, TileSet};
use crate::SimError;

/// The most bytes of a map.
pub const MAX_BYTES: usize = 64 << 20;
/// The most layers, sets or objects of a map.
pub const MAX_PARTS: usize = 10_000;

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

/// An object of a map.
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
}

/// Numbers, or a text with packed ones.
#[derive(Deserialize)]
#[serde(untagged)]
enum RawCells {
    Plain(Vec<u32>),
    Packed(#[allow(dead_code)] String),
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
    value: serde_json::Value,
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
        let first = set.firstgid.checked_sub(1);
        let first = first.ok_or(refuse("a set of tiles starts at 0"))?;
        for tile in set.tiles {
            let mut kind = TileKind::default();
            let mut known = false;
            for RawProperty { name, value } in tile.properties {
                let own = match name.as_str() {
                    "solid" => value.as_bool().map(|own| kind.solid = own),
                    "opaque" => value.as_bool().map(|own| kind.opaque = own),
                    "cost" => {
                        let own = value.as_u64().and_then(|own| u8::try_from(own).ok());
                        own.map(|own| kind.cost = own)
                    }
                    _ => continue,
                };
                own.ok_or(refuse("a property of a tile has the wrong type"))?;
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

    fn add_layers(&mut self, layers: Vec<RawLayer>) -> Result<(), SimError> {
        // JSON cannot be nested deep enough to exhaust the stack: its reader allows 128 levels.
        for layer in layers.into_iter().filter(|layer| layer.visible) {
            bounded(self.layers.len() + 1, "layers")?;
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
                    self.layers.push(own);
                }
                "objectgroup" => {
                    bounded(self.objects.len() + layer.objects.len(), "objects")?;
                    for object in layer.objects.into_iter().filter(|object| object.visible) {
                        let numbers = [object.x, object.y, object.width, object.height];
                        if !numbers.iter().all(|n| n.is_finite()) {
                            return Err(refuse("an object has no place"));
                        }
                        self.objects.push(TiledObject {
                            name: object.name,
                            class: if object.kind.is_empty() {
                                object.class
                            } else {
                                object.kind
                            },
                            at: [object.x, object.y],
                            size: [object.width, object.height],
                        });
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
        assert!(TiledMap::read("{").is_err());
        let deep = format!("{}{}", "[".repeat(100_000), "]".repeat(100_000));
        assert!(TiledMap::read(&deep).is_err());
    }
}
