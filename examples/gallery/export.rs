//! The page `export`: a chart and a table as files (`chart-export@v1`, `excel-export@v1`).

use rune::{El, LiveRegion, Tx, col};
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::chart::{AxisKind, AxisSpec, ChartSpec, Mark, Series};
use rune_kit_extended::model::export::{Delimiter, Sheet, WorkbookLimits, WriteOptions, workbook};
use rune_kit_extended::model::grid::{ColumnSpec, PlanRow, sheet};
use rune_kit_extended::model::plot::Sample;
use rune_kit_extended::model::time::Zone;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{ChartPicture, ChartState, ChartView};
use rune_kit_extended::view::export::{
    ExportBar, ExportFormat, Exportable, Exporter, PictureEvent,
};
use rune_kit_extended::view::grid::{DataGrid, DataGridState};
use rune_kit_extended::view::messages::Messages;

use super::parts::{Orders, columns};
use super::{Gallery, files, layout, space};

const CHART_HEIGHT: f32 = 320.0;
const TABLE_HEIGHT: f32 = 300.0;
/// The picture of the chart in points, and its pixels in one point.
const PICTURE: [f32; 2] = [960.0, 540.0];
const SHARPNESS: f32 = 2.0;
const ORDERS: u64 = 40;

/// The state of the page.
pub struct Exports {
    chart: ChartState,
    picture: ChartPicture,
    orders: Orders,
    grid: DataGridState,
    /// What happened last with the chart and the table.
    said: [String; 2],
}

/// Orders of twelve weeks from two regions.
fn weekly() -> ChartSpec {
    let monday = 1_767_571_200_000.0;
    let week = 7.0 * 86_400_000.0;
    let series = |id: &str, name: &str, mark, values: [f64; 12]| {
        let at = |(n, y): (u32, f64)| Sample {
            x: monday + f64::from(n) * week,
            y: Some(y),
        };
        let samples: Vec<Sample> = (0..).zip(values).map(at).collect();
        Series::new(Id::new(id), name, mark, samples)
    };
    let north = [
        42.0, 48.0, 45.5, 51.0, 58.0, 55.0, 63.5, 61.0, 70.0, 74.5, 72.0, 81.0,
    ];
    let south = [
        38.0, 36.5, 41.0, 44.0, 43.0, 47.5, 46.0, 52.0, 50.5, 49.0, 56.0, 58.5,
    ];
    ChartSpec::new(
        "Orders per week",
        AxisSpec::new("Week", AxisKind::Time),
        AxisSpec::new("Thousand euros", AxisKind::Linear),
    )
    .series(series("north", "North", Mark::Line, north))
    .series(series("south", "South", Mark::Line, south))
}

impl Exports {
    /// The page as it is first shown. `None` would be a mistake in this file.
    pub fn new() -> Option<Exports> {
        let chart = ChartState::new("export-chart", weekly()).ok()?;
        let orders = Orders::with(ORDERS);
        let mut grid = DataGridState::new("export-table", columns());
        grid.refresh(&orders).ok()?;
        Some(Exports {
            picture: ChartPicture::new("export-picture", &chart),
            chart,
            orders,
            grid,
            said: [
                "The files hold the shown series.".into(),
                "The files hold the rows in the order of the table.".into(),
            ],
        })
    }
}

/// The export of every view of the gallery. A host with several windows has one for each.
fn exporter() -> Exporter<Gallery> {
    Exporter::new(|g: &Gallery| &g.exports, |g| &mut g.exports).on_file(
        |_: &mut Gallery, file, tx| match file {
            Ok(file) => files::save(tx, &file.name, file.bytes, |_, _| {}),
            Err(_) => tx.announce("No file was made.", LiveRegion::Assertive),
        },
    )
}

/// `view` with the button that exports it; `of` finds its state.
pub fn on<T: Exportable + 'static>(
    state: &Gallery,
    k: &Kit,
    key: &str,
    of: impl Fn(&Gallery) -> &T + 'static,
    view: El,
) -> El {
    exporter().attach(state, k, key, of, view)
}

/// The open menu of formats and the picture that is being made, for the layer above the window.
pub fn menus(state: &Gallery) -> Vec<El> {
    exporter().layer(state)
}

/// The state of the page, which asks only while it is there.
fn own(g: &Gallery) -> &Exports {
    g.export.as_ref().unwrap_or_else(|| unreachable!())
}

fn own_mut(g: &mut Gallery) -> &mut Exports {
    g.export.as_mut().unwrap_or_else(|| unreachable!())
}

fn told<const N: usize>(g: &mut Gallery, outcome: Result<Vec<u8>, String>) {
    own_mut(g).said[N] = match outcome {
        Ok(_) => "Saved.".into(),
        Err(error) => error,
    };
}

/// A sheet as a text or Excel file; the name of the file and its bytes.
fn file(name: &str, sheet: &Sheet, format: ExportFormat) -> Result<(String, Vec<u8>), String> {
    let bytes = match format {
        ExportFormat::Excel => workbook(std::slice::from_ref(sheet), WorkbookLimits::default())
            .map_err(|error| format!("No file was made: {error}"))?,
        _ => {
            let text = sheet.text(Delimiter::Csv, WriteOptions::default());
            // Excel shows letters such as ä right only behind a byte order mark.
            format!("\u{feff}{text}").into_bytes()
        }
    };
    Ok((format!("{name}.{}", format.extension()), bytes))
}

fn saved<const N: usize>(g: &mut Gallery, file: Result<(String, Vec<u8>), String>, tx: &mut Tx) {
    match file {
        Ok((name, bytes)) => files::save(tx, &name, bytes, told::<N>),
        Err(error) => own_mut(g).said[N] = error,
    }
}

fn chart_file(g: &mut Gallery, format: ExportFormat, tx: &mut Tx) {
    let state = own_mut(g);
    if format == ExportFormat::Png {
        // The picture comes a few frames later, see `layer`.
        if let Err(error) = state.picture.request(&state.chart, PICTURE, SHARPNESS) {
            state.said[0] = format!("No picture was made: {error}");
        }
        return;
    }
    let sheet = state.chart.sheet(&Zone::utc(), &Messages::default());
    saved::<0>(g, file("orders-per-week", &sheet, format), tx);
}

fn row_of(row: &PlanRow) -> Option<usize> {
    match row {
        PlanRow::Data { row } => Some(*row),
        PlanRow::Group { .. } => None,
    }
}

fn table_file(g: &mut Gallery, format: ExportFormat, tx: &mut Tx) {
    let state = own(g);
    // As the user sorted it and arranged its columns.
    let rows: Vec<usize> = state.grid.plan().rows.iter().filter_map(row_of).collect();
    let views = state.grid.views();
    let shown = views.iter().filter(|view| view.visible);
    let all = state.grid.columns();
    let shown: Vec<&ColumnSpec> = shown
        .filter_map(|view| all.iter().find(|c| c.id == view.id))
        .collect();
    let sheet = sheet("Orders", &state.orders, &rows, &shown, &Zone::utc());
    saved::<1>(g, file("orders", &sheet, format), tx);
}

fn view() -> ChartView<Gallery> {
    ChartView::new(|g| &own(g).chart, |g| &mut own_mut(g).chart)
}

/// The chart whose picture is being made, for the layer above the window.
pub fn layer(state: &Gallery, k: &Kit) -> Option<El> {
    state.export.as_ref()?;
    view().picture(
        |g| &own(g).picture,
        |g| &mut own_mut(g).picture,
        |g: &mut Gallery, event, tx| match event {
            PictureEvent::Ready {
                picture, per_point, ..
            } => {
                let png = picture.png(per_point);
                files::save(tx, "orders-per-week.png", png, told::<0>);
            }
            _ => own_mut(g).said[0] = "The picture could not be made.".into(),
        },
        state,
        k,
    )
}

fn framed(k: &Kit, bar: El, height: f32, main: El, said: El) -> El {
    col()
        .self_stretch()
        .gap(space::of(k).group)
        .child(layout::controls(k, [bar, said]))
        .child(col().h(height).self_stretch().child(main))
}

/// A chart with a button for each file.
pub fn chart(state: &Gallery, k: &Kit) -> El {
    let Some(exports) = &state.export else {
        return col();
    };
    let formats = [ExportFormat::Csv, ExportFormat::Excel, ExportFormat::Png];
    let bar = ExportBar::new("export-chart-bar", &formats)
        .busy(exports.picture.is_busy())
        .on_export(chart_file)
        .build(k);
    let said = layout::status(k, "export-chart/said", &exports.said[0])
        .wrap()
        .shrink();
    framed(k, bar, CHART_HEIGHT, view().build(state, k), said)
}

/// A table with a button for each file.
pub fn table(state: &Gallery, k: &Kit) -> El {
    let Some(exports) = &state.export else {
        return col();
    };
    let formats = [ExportFormat::Csv, ExportFormat::Excel];
    let bar = ExportBar::new("export-table-bar", &formats)
        .on_export(table_file)
        .build(k);
    let grid = DataGrid::new(
        "Orders",
        |g: &Gallery| &own(g).grid,
        |g: &mut Gallery| &mut own_mut(g).grid,
        |g: &Gallery| &own(g).orders,
    );
    let said = layout::status(k, "export-table/said", &exports.said[1])
        .wrap()
        .shrink();
    framed(k, bar, TABLE_HEIGHT, grid.build(state, k), said)
}
