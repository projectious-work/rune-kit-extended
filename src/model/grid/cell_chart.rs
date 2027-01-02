//! `cell_chart`: the numbers of selected cells as series for a chart (`chart-from-cells`). It names no
//! chart type, so that this module needs none.

use super::{CellValue, ColumnSpec, RowSource};
use crate::model::base::Id;

/// The most rows that a chart of cells takes.
pub const CHART_ROWS: usize = 1_000;
/// The most columns of numbers that a chart of cells takes: more lines could not be told apart.
pub const CHART_SERIES: usize = 8;

/// One column of numbers, or a row of them.
#[derive(Clone, Debug, PartialEq)]
pub struct CellSeries {
    /// The column, or the row.
    pub id: Id,
    /// The title of the column, or the name of the row.
    pub title: String,
    /// One number for each category; none where the cell is empty.
    pub values: Vec<Option<f64>>,
}

/// Selected cells as a table of numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct CellChart {
    /// The title of the column that names the rows; empty where they are numbered, and where the columns
    /// are the categories.
    pub label: String,
    /// The name of each row: the text of the first column without numbers, else its number from 1. For
    /// a single row with several numbers, which would be single bars, the titles of their columns.
    pub categories: Vec<String>,
    /// The columns of numbers in the order they are shown.
    pub series: Vec<CellSeries>,
    /// The titles of the columns that are neither.
    pub left_out: Vec<String>,
}

/// Why cells make no chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChartRefusal {
    /// No column has numbers.
    NoNumbers,
    /// More than [`CHART_ROWS`] rows.
    Rows,
    /// More than [`CHART_SERIES`] columns of numbers.
    Series,
}

fn number(value: &CellValue) -> Option<f64> {
    match value {
        CellValue::Float(v) => Some(v.get()),
        // The text of an exact number reads as the nearest float.
        value => value.exact().and_then(|v| v.to_string().parse().ok()),
    }
}

/// The cells of a column with their numbers, if it is one of numbers.
fn numbers(cells: &[CellValue]) -> Option<Vec<Option<f64>>> {
    let values: Vec<Option<f64>> = cells.iter().map(number).collect();
    let mut fits = cells.iter().zip(&values);
    let whole = fits.all(|(c, v)| c.is_missing() || v.is_some());
    (whole && values.iter().any(Option::is_some)).then_some(values)
}

/// The numbers of these rows and columns. `names` is a column that names the rows if none of `columns`
/// does, such as the first one of the table. A column counts as numbers when every cell that is not empty
/// holds one, and at least one does.
///
/// # Errors
///
/// A [`ChartRefusal`] where there is nothing to draw, or more than a chart can show.
pub fn cell_chart(
    source: &impl RowSource,
    rows: &[usize],
    columns: &[&ColumnSpec],
    names: Option<&ColumnSpec>,
) -> Result<CellChart, ChartRefusal> {
    if rows.len() > CHART_ROWS {
        return Err(ChartRefusal::Rows);
    }
    let mut chart = CellChart {
        label: String::new(),
        categories: (1..=rows.len()).map(|n| n.to_string()).collect(),
        series: Vec::new(),
        left_out: Vec::new(),
    };
    let cells = |column: &ColumnSpec| -> Vec<CellValue> {
        let cells = rows.iter().map(|&row| source.value(row, &column.id));
        cells.collect()
    };
    let mut named = None;
    for &column in columns {
        let cells = cells(column);
        if let Some(values) = numbers(&cells) {
            chart.series.push(CellSeries {
                id: column.id.clone(),
                title: column.title.clone(),
                values,
            });
        } else if named.is_some() {
            chart.left_out.push(column.title.clone());
        } else {
            named = Some((column, cells));
        }
    }
    let outside = names.map(|column| (column, cells(column)));
    let outside = outside.filter(|(_, cells)| numbers(cells).is_none());
    if let Some((column, cells)) = named.or(outside) {
        chart.label.clone_from(&column.title);
        chart.categories = cells.iter().map(ToString::to_string).collect();
    }
    match chart.series.len() {
        0 => Err(ChartRefusal::NoNumbers),
        count if count > 1 && rows.len() == 1 => Ok(turned(chart, source.id(rows[0]))),
        count if count > CHART_SERIES => Err(ChartRefusal::Series),
        _ => Ok(chart),
    }
}

/// The numbers of a single row beside each other: its columns are the categories.
fn turned(chart: CellChart, row: &Id) -> CellChart {
    let titles = chart.series.iter().map(|s| s.title.clone()).collect();
    let values = chart.series.iter().flat_map(|s| s.values.iter().copied());
    CellChart {
        label: String::new(),
        series: vec![CellSeries {
            id: row.clone(),
            title: chart.categories.into_iter().next().unwrap_or_default(),
            values: values.collect(),
        }],
        categories: titles,
        left_out: chart.left_out,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::grid::Decimal;

    struct Rows(Vec<Id>);

    impl RowSource for Rows {
        fn len(&self) -> usize {
            self.0.len()
        }
        fn id(&self, row: usize) -> &Id {
            &self.0[row]
        }
        fn value(&self, row: usize, column: &Id) -> CellValue {
            let row = i64::try_from(row).unwrap();
            match column.as_str() {
                "city" => CellValue::Text(format!("City {row}")),
                "count" => CellValue::Integer(row),
                "amount" if row == 1 => CellValue::Missing,
                "amount" => CellValue::Decimal(Decimal::new(i128::from(row) * 25, 1).unwrap()),
                "mixed" if row == 0 => CellValue::Integer(1),
                "mixed" => CellValue::Text("x".into()),
                _ => CellValue::Missing,
            }
        }
    }

    fn chart(count: usize, ids: &[&str]) -> Result<CellChart, ChartRefusal> {
        let source = Rows((0..count).map(|n| Id::new(n.to_string())).collect());
        let column = |id: &&str| ColumnSpec {
            id: Id::new(*id),
            title: id.to_uppercase(),
            width: 80.0,
            editor: None,
            aggregate: None,
        };
        let columns: Vec<ColumnSpec> = ids.iter().map(column).collect();
        let rows: Vec<usize> = (0..count).collect();
        cell_chart(&source, &rows, &columns.iter().collect::<Vec<_>>(), None)
    }

    #[test]
    fn cfc001_the_first_words_name_the_rows() {
        let chart = chart(3, &["count", "city", "amount", "mixed", "none"]).unwrap();
        assert_eq!(chart.label, "CITY");
        assert_eq!(chart.categories, ["City 0", "City 1", "City 2"]);
        let titles: Vec<&str> = chart.series.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(titles, ["COUNT", "AMOUNT"]);
        assert_eq!(chart.series[1].values, [Some(0.0), None, Some(5.0)]);
        assert_eq!(chart.left_out, ["MIXED", "NONE"]);
    }

    #[test]
    fn cfc002_rows_without_words_are_numbered() {
        let chart = chart(2, &["count"]).unwrap();
        assert_eq!(
            (chart.label.as_str(), &chart.categories[..]),
            ("", &["1", "2"].map(String::from)[..])
        );
    }

    #[test]
    fn cfc004_another_column_names_the_rows_and_one_row_lies_down() {
        let source = Rows(["a", "b"].map(Id::new).into());
        let column = |id: &str| ColumnSpec {
            id: Id::new(id),
            title: id.to_uppercase(),
            width: 80.0,
            editor: None,
            aggregate: None,
        };
        let (city, count, amount) = (column("city"), column("count"), column("amount"));
        let both = cell_chart(&source, &[0, 1], &[&count], Some(&city)).unwrap();
        assert_eq!(both.label, "CITY");
        assert_eq!(both.categories, ["City 0", "City 1"]);
        let numbered = cell_chart(&source, &[0, 1], &[&amount], Some(&count)).unwrap();
        assert_eq!(numbered.categories, ["1", "2"], "numbers are no names");
        let one = cell_chart(&source, &[0], &[&count, &amount], Some(&city)).unwrap();
        assert_eq!(one.categories, ["COUNT", "AMOUNT"]);
        let lying = CellSeries {
            id: Id::new("a"),
            title: "City 0".into(),
            values: vec![Some(0.0), Some(0.0)],
        };
        assert_eq!((one.label.as_str(), one.series), ("", vec![lying]));
    }

    #[test]
    fn cfc003_what_no_chart_can_show_is_refused() {
        assert_eq!(chart(3, &["city", "none"]), Err(ChartRefusal::NoNumbers));
        assert_eq!(chart(0, &["count"]), Err(ChartRefusal::NoNumbers));
        assert_eq!(chart(CHART_ROWS + 1, &["count"]), Err(ChartRefusal::Rows));
        let many = ["count"; CHART_SERIES + 1];
        assert_eq!(chart(2, &many), Err(ChartRefusal::Series));
    }
}
