//! Tables in files: sizes, cells with their looks, and merged cells.

use serde_json::{Map, Value, json};

use super::colors;
use super::write::number;
use crate::model::canvas::{CanvasFont, CellRange, Table, TableAxis, TableCell, TextAlign};

const AXES: [TableAxis; 2] = [TableAxis::Rows, TableAxis::Columns];
const FONTS: [(&str, CanvasFont); 3] = [
    ("hand", CanvasFont::Hand),
    ("plain", CanvasFont::Plain),
    ("code", CanvasFont::Code),
];
const ALIGNS: [(&str, TextAlign); 3] = [
    ("left", TextAlign::Left),
    ("center", TextAlign::Center),
    ("right", TextAlign::Right),
];

fn name<T: PartialEq + Copy>(all: &[(&'static str, T)], value: T) -> &'static str {
    let found = all.iter().find(|(_, one)| *one == value);
    found.map_or("", |(name, _)| *name)
}

fn named<T: PartialEq + Copy>(all: &[(&'static str, T)], value: &Value) -> Option<T> {
    let text = value.as_str()?;
    all.iter().find(|(name, _)| *name == text).map(|one| one.1)
}

/// The rows with texts between bars, for those who cannot see the table.
pub(super) fn summary(table: &Table) -> String {
    let rows = table.texts(table.all());
    let rows: Vec<String> = rows.iter().map(|row| row.join(" | ")).collect();
    rows.join("\n")
}

pub(super) fn write(table: &Table) -> Value {
    let cell = |cell: &TableCell| {
        let TableCell {
            text,
            fill,
            align,
            bold,
        } = cell;
        if *cell == TableCell::new(text.as_str()) {
            return json!(text);
        }
        json!({
            "text": text,
            "fill": fill.map(colors::own),
            "align": name(&ALIGNS, *align),
            "bold": bold,
        })
    };
    let row = |row| {
        let cells = (0..table.count(TableAxis::Columns)).filter_map(|at| table.cell([row, at]));
        cells.map(cell).collect::<Vec<Value>>()
    };
    let rows: Vec<Vec<Value>> = (0..table.count(TableAxis::Rows)).map(row).collect();
    let [heights, widths] = AXES.map(|axis| {
        let sizes = table.sizes(axis).iter().map(|size| number(*size));
        sizes.collect::<Vec<Value>>()
    });
    let merged = table.merged().iter().map(|m| [m.from, m.to]);
    json!({
        "kind": "table",
        "rows": rows,
        "heights": heights,
        "widths": widths,
        "merged": merged.collect::<Vec<_>>(),
        "heads": AXES.map(|axis| table.has_head(axis)),
        "font": name(&FONTS, table.font),
        "letters": number(table.letters),
    })
}

fn read_cell(value: &Value) -> Option<TableCell> {
    if let Some(text) = value.as_str() {
        return Some(TableCell::new(text));
    }
    Some(TableCell {
        text: value.get("text")?.as_str()?.to_owned(),
        fill: match value.get("fill")? {
            Value::Null => None,
            fill => Some(colors::from_own(fill.as_str()?)?),
        },
        align: named(&ALIGNS, value.get("align")?)?,
        bold: value.get("bold")?.as_bool()?,
    })
}

fn read_range(value: &Value, [rows, columns]: [usize; 2]) -> Option<CellRange> {
    let range: [[usize; 2]; 2] = serde_json::from_value(value.clone()).ok()?;
    let inside = range.iter().all(|at| at[0] < rows && at[1] < columns);
    inside.then(|| CellRange::new(range[0], range[1]))
}

/// The table, unless a value is broken or beyond the limits of a table.
pub(super) fn read(value: &Map<String, Value>) -> Option<Table> {
    let rows = value.get("rows")?.as_array()?;
    let wide = rows.first()?.as_array()?.len();
    let mut table = Table::new(rows.len(), wide).ok()?;
    for (axis, sizes) in AXES.into_iter().zip(["heights", "widths"]) {
        let sizes = value.get(sizes)?.as_array()?;
        for (at, size) in sizes.iter().enumerate().take(table.count(axis)) {
            table.set_size(axis, at, size.as_f64()? as f32);
        }
    }
    let heads: [bool; 2] = serde_json::from_value(value.get("heads")?.clone()).ok()?;
    for (axis, on) in AXES.into_iter().zip(heads) {
        table.set_head(axis, on);
    }
    table.font = named(&FONTS, value.get("font")?)?;
    table.letters = value.get("letters")?.as_f64()? as f32;
    // Merging moves texts together, and there are none yet.
    let count = AXES.map(|axis| table.count(axis));
    for range in value
        .get("merged")?
        .as_array()?
        .iter()
        .take(rows.len() * wide)
    {
        table.merge(read_range(range, count)?);
    }
    let mut all = Vec::new();
    for (row, cells) in rows.iter().enumerate() {
        let cells = cells.as_array().filter(|cells| cells.len() == wide)?;
        for (column, cell) in cells.iter().enumerate() {
            let (at, cell) = ([row, column], read_cell(cell)?);
            // Merged cells hold one text, that of the first one.
            if table.owner(at).from == at {
                all.push(cell);
            }
        }
    }
    // One change goes through the cells in the same order.
    let mut all = all.into_iter();
    table.change(table.all(), |own| {
        if let Some(cell) = all.next() {
            *own = cell;
        }
    });
    table.check().ok()?;
    Some(table)
}
