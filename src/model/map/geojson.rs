//! Regions from GeoJSON (RFC 7946). Only polygons count; everything else in the text is passed over.

use serde_json::Value;

use super::MapError;
use super::shapes::MapRegion;

fn point(value: &Value) -> Option<[f64; 2]> {
    let numbers = value.as_array()?;
    // A height may follow.
    Some([numbers.first()?.as_f64()?, numbers.get(1)?.as_f64()?])
}

fn polygon(value: &Value) -> Option<Vec<Vec<[f64; 2]>>> {
    let ring = |ring: &Value| ring.as_array()?.iter().map(point).collect();
    value.as_array()?.iter().map(ring).collect()
}

/// The polygons of a geometry; none where it is no area. `None` for a geometry that is broken.
fn polygons(geometry: &Value) -> Option<Vec<Vec<Vec<[f64; 2]>>>> {
    let places = geometry.get("coordinates");
    match geometry.get("type").and_then(Value::as_str) {
        Some("Polygon") => Some(vec![polygon(places?)?]),
        Some("MultiPolygon") => places?.as_array()?.iter().map(polygon).collect(),
        _ => Some(Vec::new()),
    }
}

/// A text or a number as text.
fn words(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

pub(super) fn regions(text: &str, id: &str, title: &str) -> Result<Vec<MapRegion>, MapError> {
    // The error of the reader could repeat a part of the text.
    let root: Value = serde_json::from_str(text).map_err(|_| MapError::NotGeoJson)?;
    let features = root.get("features").and_then(Value::as_array);
    let mut out = Vec::new();
    for (index, feature) in features.ok_or(MapError::NotGeoJson)?.iter().enumerate() {
        let geometry = feature.get("geometry").unwrap_or(&Value::Null);
        let polygons = polygons(geometry).ok_or(MapError::NotGeoJson)?;
        if polygons.is_empty() {
            continue;
        }
        let of = |name: &str| words(feature.get("properties").and_then(|p| p.get(name)));
        let id = of(id).or_else(|| words(feature.get("id")));
        let id = id.ok_or(MapError::MissingId { index })?;
        let mut region = MapRegion::new(id.as_str(), of(title).unwrap_or(id.clone()));
        region.polygons = polygons;
        out.push(region);
    }
    Ok(out)
}
