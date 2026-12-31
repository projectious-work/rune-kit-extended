//! A host with a table, for the tests of the additions to the grid.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::grid::{
    Aggregate, CellChange, CellValue, ColumnSpec, Decimal, Editor, RowSource,
};
use rune_kit_extended::rune::render::cpu_boot::{CpuPainter, Scene, Target};
use rune_kit_extended::rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, text};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::grid::{DataGrid, DataGridEvent, DataGridState};
use serde_json::Value;

/// A row, the row above it and its values.
pub struct Row {
    pub id: Id,
    pub above: Option<Id>,
    pub values: Vec<CellValue>,
}

pub struct Rows(pub Vec<Row>);

impl RowSource for Rows {
    fn len(&self) -> usize {
        self.0.len()
    }
    fn id(&self, row: usize) -> &Id {
        &self.0[row].id
    }
    fn value(&self, row: usize, column: &Id) -> CellValue {
        let at: usize = column.as_str()[1..].parse().unwrap();
        self.0[row].values[at].clone()
    }
    fn parent(&self, row: usize) -> Option<&Id> {
        self.0[row].above.as_ref()
    }
}

pub struct App {
    pub rows: Rows,
    pub grid: DataGridState,
    pub events: Vec<DataGridEvent>,
    pub details: bool,
    pub check: bool,
    pub dark: bool,
    pub touch: bool,
    pub size: (f32, f32),
}

pub fn kit(app: &App) -> Kit {
    let mut kit = Kit::neutral(app.dark);
    if app.touch {
        kit = kit.with_touch_controls(true);
    }
    kit
}

pub fn table(app: &App, kit: &Kit) -> El {
    let mut grid = DataGrid::new(
        "Tasks",
        |a: &App| &a.grid,
        |a: &mut App| &mut a.grid,
        |a: &App| &a.rows,
    )
    .on_event(|a: &mut App, event, _| {
        if let DataGridEvent::Edited(changes) = &event {
            a.apply(changes);
        }
        a.events.push(event);
    });
    if app.details {
        grid = grid.details(|a: &App, id: &Id, kit: &Kit| {
            let row = a.rows.0.iter().find(|r| r.id == *id).unwrap();
            text(format!("More about {}", row.values[0]))
                .key(format!("more/{id}"))
                .font(kit.ty.ui)
                .color(kit.c.text_base)
                .h(90.0)
        });
    }
    if app.check {
        grid = grid.check(|_: &App, _, column: &Id, value: &CellValue| {
            let big = value.exact().is_some_and(|v| {
                column.as_str() == "c1" && v.compare(Decimal::parse("100").unwrap()).is_gt()
            });
            big.then(|| "At most 100".to_owned())
        });
    }
    grid.build(app, kit)
}

pub fn view(app: &App, _: &mut Cx<App>) -> El {
    table(app, &kit(app))
}

impl App {
    pub fn apply(&mut self, changes: &[CellChange]) {
        for change in changes {
            let column: usize = change.column.as_str()[1..].parse().unwrap();
            let row = self.rows.0.iter_mut().find(|r| r.id == change.row);
            row.unwrap().values[column] = change.after.clone();
        }
        self.grid.refresh(&self.rows).unwrap();
    }
}

fn read(editor: Editor, value: &str) -> CellValue {
    editor.read(value).unwrap()
}

/// Rows of identity, row above, name, amount and day.
pub fn rows(all: &[[&str; 5]]) -> Rows {
    let row = |[id, above, name, amount, day]: &[&str; 5]| Row {
        id: Id::new(*id),
        above: (!above.is_empty()).then(|| Id::new(*above)),
        values: vec![
            read(Editor::Text, name),
            read(Editor::Decimal, amount),
            read(Editor::Date, day),
        ],
    };
    Rows(all.iter().map(row).collect())
}

pub fn columns() -> Vec<ColumnSpec> {
    let column = |at: usize, title: &str, editor, aggregate| ColumnSpec {
        id: Id::new(format!("c{at}")),
        title: title.into(),
        width: 160.0,
        editor: Some(editor),
        aggregate,
    };
    vec![
        column(0, "Name", Editor::Text, None),
        column(1, "Amount", Editor::Decimal, Some(Aggregate::Sum)),
        column(2, "Day", Editor::Date, None),
    ]
}

pub fn sample() -> Rows {
    rows(&[
        ["a", "", "Plan", "", ""],
        ["b", "a", "Draft", "10", "2026-01-05"],
        ["c", "a", "Review", "20", "2026-01-06"],
        ["d", "", "Build", "", ""],
        ["e", "d", "Code", "5.5", "2026-01-12"],
        ["f", "d", "Test", "4", ""],
    ])
}

pub fn app(change: impl FnOnce(DataGridState) -> DataGridState) -> App {
    let rows = sample();
    let mut grid = change(DataGridState::new("grid", columns()));
    grid.refresh(&rows).unwrap();
    App {
        rows,
        grid,
        events: Vec::new(),
        details: false,
        check: false,
        dark: false,
        touch: false,
        size: (700.0, 460.0),
    }
}

pub fn run(app: App) -> Runtime<App> {
    let size = app.size;
    let mut rt = Runtime::new(app, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    rt
}

pub fn settle<S: 'static>(rt: &mut Runtime<S>) {
    rt.invalidate();
    for _ in 0..4 {
        rt.frame(1.0 / 60.0);
    }
}

pub fn click<S: 'static>(rt: &mut Runtime<S>, key: &str) {
    rt.click(key);
    settle(rt);
}

pub const PLAIN: Mods = Mods {
    shift: false,
    cmd: false,
    alt: false,
    ctrl: false,
    logo: false,
};

pub fn shift() -> Mods {
    Mods {
        shift: true,
        ..Mods::default()
    }
}

pub fn command() -> Mods {
    Mods {
        ctrl: !cfg!(target_os = "macos"),
        cmd: cfg!(target_os = "macos"),
        ..Mods::default()
    }
}

pub fn press<S: 'static>(rt: &mut Runtime<S>, key: Key, mods: Mods) {
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

pub fn events(rt: &mut Runtime<App>) -> Vec<DataGridEvent> {
    std::mem::take(&mut rt.state.events)
}

pub fn ids(all: &[&str]) -> Vec<Id> {
    all.iter().map(|id| Id::new(*id)).collect()
}

pub fn nodes<S: 'static>(rt: &mut Runtime<S>) -> Vec<Value> {
    fn walk(value: &Value, out: &mut Vec<Value>) {
        match value {
            Value::Object(map) => {
                if map.contains_key("role") {
                    out.push(value.clone());
                }
                map.values().for_each(|v| walk(v, out));
            }
            Value::Array(all) => all.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let tree: Value = serde_json::from_str(&rt.accessibility_json().to_string()).unwrap();
    let mut out = Vec::new();
    walk(&tree, &mut out);
    out
}

/// Whether some element of the tree has this name or value.
pub fn says<S: 'static>(rt: &mut Runtime<S>, wanted: &str) -> bool {
    format!("{:?}", nodes(rt)).contains(wanted)
}

/// Whether the row is drawn.
pub fn shown<S: 'static>(rt: &Runtime<S>, id: &str) -> bool {
    rt.find(&format!("r/0/{id}")).is_some()
}

/// Writes a picture into `target/gallery/tables`.
// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
pub fn picture<S: 'static>(rt: &mut Runtime<S>, (w, h): (u32, u32), name: &str) {
    for _ in 0..40 {
        rt.frame(1.0 / 60.0);
    }
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let scene = Scene::new(
        &rt.instances,
        &rt.text.atlas,
        &rt.images,
        (w, h),
        rt.clear_color(),
    )
    .srgb_blend(true)
    .fade_stops(rt.fade_stops())
    .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (w * h * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, w, h));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/tables");
    let png = rune_kit_extended::rune::image::encode_png_rgba8(w, h, &pixels).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(name), png).unwrap();
}
