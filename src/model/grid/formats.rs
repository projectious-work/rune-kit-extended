//! `Formats`: colors, bars and marks that follow the values of a column (`grid-formats`). What they
//! look like is for the view to say.

use std::collections::BTreeMap;

use super::{CellValue, Filter, RowSource};
use crate::model::base::Id;

/// What a mark says about a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Mark {
    /// As it should be.
    Good,
    /// Worth a look.
    Attention,
    /// Wrong or too late.
    Bad,
}

/// How a column shows its values.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum FormatStyle {
    /// A color that gets stronger from the smallest value to the largest. With a middle there are two
    /// colors, one for each side of it.
    Scale {
        /// The value without a color, such as zero.
        middle: Option<CellValue>,
    },
    /// A bar behind the value, as long as the value is large. It starts at zero.
    Bar,
    /// A sign beside every value that passes a filter.
    Mark {
        /// Which values.
        when: Filter,
        /// What it says.
        mark: Mark,
        /// The words for it, such as "Overdue"; the sign alone would say too little.
        words: String,
    },
}

/// The format of one column. Several rules can name the same column.
#[derive(Clone, Debug, PartialEq)]
pub struct FormatRule {
    /// The column.
    pub column: Id,
    /// How it shows its values.
    pub style: FormatStyle,
}

/// A bar behind a value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValueBar {
    /// Where it starts, as a share of the width of the cell.
    pub from: f64,
    /// Where it ends.
    pub to: f64,
    /// Whether the value is below zero.
    pub below: bool,
}

/// What a cell shows besides its value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    /// The strength of the color: 0 to 1, and below 0 on the other side of a middle.
    pub scale: Option<f64>,
    /// The bar.
    pub bar: Option<ValueBar>,
    /// The first mark that fits, and its words.
    pub mark: Option<(Mark, String)>,
}

/// Rules with the smallest and largest value of each of their columns.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Formats {
    rules: Vec<FormatRule>,
    spans: BTreeMap<Id, [f64; 2]>,
}

/// The value as a number on a line, for drawing only.
#[expect(clippy::cast_precision_loss, reason = "a color or a bar is not exact")]
fn number(value: &CellValue) -> Option<f64> {
    match value {
        CellValue::Integer(v) => Some(*v as f64),
        CellValue::Decimal(v) => Some(v.mantissa() as f64 / 10_f64.powi(i32::from(v.scale()))),
        CellValue::Float(v) => Some(v.get()),
        CellValue::Date(v) => Some(v.day_number() as f64),
        CellValue::Instant(v) => Some(v.millis() as f64),
        CellValue::Missing | CellValue::Text(_) | CellValue::Boolean(_) => None,
    }
}

/// How far `value` is from `from` to `to`; nothing where these are the same or out of range.
fn share(value: f64, from: f64, to: f64) -> f64 {
    // Halves, because the difference of two large numbers may be infinite.
    let share = (value / 2.0 - from / 2.0) / (to / 2.0 - from / 2.0);
    if share.is_finite() {
        share.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

impl Formats {
    /// Measures the columns of the rules over these rows, once for all cells.
    pub fn measure(
        rules: Vec<FormatRule>,
        source: &impl RowSource,
        rows: impl IntoIterator<Item = usize>,
    ) -> Formats {
        let mut spans: BTreeMap<Id, [f64; 2]> = BTreeMap::new();
        let measured = rules
            .iter()
            .filter(|r| !matches!(r.style, FormatStyle::Mark { .. }));
        let mut columns: Vec<&Id> = measured.map(|r| &r.column).collect();
        columns.sort();
        columns.dedup();
        if !columns.is_empty() {
            for row in rows {
                for column in &columns {
                    let Some(value) = number(&source.value(row, column)) else {
                        continue;
                    };
                    let span = spans.entry((*column).clone()).or_insert([value; 2]);
                    *span = [span[0].min(value), span[1].max(value)];
                }
            }
        }
        Formats { rules, spans }
    }

    /// The rules.
    pub fn rules(&self) -> &[FormatRule] {
        &self.rules
    }

    /// The smallest and the largest number of a column that has a color or a bar.
    pub fn span(&self, column: &Id) -> Option<[f64; 2]> {
        self.spans.get(column).copied()
    }

    /// What a cell with this value shows, `None` where no rule says anything.
    pub fn look(&self, column: &Id, value: &CellValue) -> Option<Look> {
        let mut look = Look::default();
        for rule in self.rules.iter().filter(|r| r.column == *column) {
            let at = number(value).zip(self.span(column));
            match &rule.style {
                FormatStyle::Scale { middle } => {
                    let Some((value, [low, high])) = at else {
                        continue;
                    };
                    let middle = middle.as_ref().and_then(number);
                    look.scale = Some(match middle {
                        Some(middle) if value < middle => -share(value, middle, low.min(middle)),
                        Some(middle) => share(value, middle, high.max(middle)),
                        None => share(value, low, high),
                    });
                }
                FormatStyle::Bar => {
                    let Some((value, [low, high])) = at else {
                        continue;
                    };
                    let (low, high) = (low.min(0.0), high.max(0.0));
                    let (zero, end) = (share(0.0, low, high), share(value, low, high));
                    look.bar = Some(ValueBar {
                        from: zero.min(end),
                        to: zero.max(end),
                        below: value < 0.0,
                    });
                }
                FormatStyle::Mark { when, mark, words } => {
                    if look.mark.is_none() && when.accepts(value) {
                        look.mark = Some((*mark, words.clone()));
                    }
                }
            }
        }
        (look != Look::default()).then_some(look)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::grid::Finite;

    struct Rows(Vec<CellValue>, Id);

    impl RowSource for Rows {
        fn len(&self) -> usize {
            self.0.len()
        }
        fn id(&self, _: usize) -> &Id {
            &self.1
        }
        fn value(&self, row: usize, _: &Id) -> CellValue {
            self.0[row].clone()
        }
    }

    fn float(value: f64) -> CellValue {
        CellValue::Float(Finite::new(value).unwrap())
    }

    fn formats(style: FormatStyle, values: &[f64]) -> Formats {
        let mut cells: Vec<CellValue> = values.iter().map(|v| float(*v)).collect();
        cells.push(CellValue::Missing);
        let rows = Rows(cells, Id::new("r"));
        let rule = FormatRule {
            column: Id::new("c"),
            style,
        };
        Formats::measure(vec![rule], &rows, 0..rows.len())
    }

    fn look(formats: &Formats, value: f64) -> Look {
        formats.look(&Id::new("c"), &float(value)).unwrap()
    }

    #[test]
    fn grf001_a_scale_goes_from_the_smallest_to_the_largest() {
        let plain = formats(FormatStyle::Scale { middle: None }, &[10.0, 30.0, 20.0]);
        for (value, wanted) in [(10.0, 0.0), (20.0, 0.5), (30.0, 1.0), (99.0, 1.0)] {
            assert_eq!(look(&plain, value).scale, Some(wanted));
        }
        let middle = Some(CellValue::Integer(0));
        let sides = formats(FormatStyle::Scale { middle }, &[-10.0, 40.0]);
        for (value, wanted) in [(-10.0, -1.0), (-5.0, -0.5), (0.0, 0.0), (20.0, 0.5)] {
            assert_eq!(look(&sides, value).scale, Some(wanted));
        }
        assert_eq!(plain.look(&Id::new("c"), &CellValue::Missing), None);
        assert_eq!(plain.look(&Id::new("d"), &float(1.0)), None);
    }

    #[test]
    fn grf002_a_bar_starts_at_zero() {
        let up = formats(FormatStyle::Bar, &[5.0, 20.0]);
        let bar = |formats, value| {
            let bar = look(formats, value).bar.unwrap();
            (bar.from, bar.to, bar.below)
        };
        assert_eq!(bar(&up, 5.0), (0.0, 0.25, false));
        let both = formats(FormatStyle::Bar, &[-10.0, 30.0]);
        assert_eq!(bar(&both, 30.0), (0.25, 1.0, false));
        assert_eq!(bar(&both, -10.0), (0.0, 0.25, true));
    }

    #[test]
    fn grf003_equal_and_huge_values_have_a_finite_look() {
        for values in [&[7.0, 7.0][..], &[0.0], &[f64::MIN, f64::MAX]] {
            for style in [FormatStyle::Scale { middle: None }, FormatStyle::Bar] {
                let formats = formats(style, values);
                for value in values {
                    let look = look(&formats, *value);
                    let bar = look.bar.map_or([0.0; 2], |bar| [bar.from, bar.to]);
                    let all = look.scale.into_iter().chain(bar);
                    assert!(all.into_iter().all(|v| (0.0..=1.0).contains(&v)));
                }
            }
        }
    }

    #[test]
    fn grf004_the_first_mark_that_fits_is_shown() {
        let rule = |limit: i64, mark, words: &str| FormatRule {
            column: Id::new("c"),
            style: FormatStyle::Mark {
                when: Filter::AtLeast(CellValue::Integer(limit)),
                mark,
                words: words.into(),
            },
        };
        let rules = vec![
            rule(10, Mark::Bad, "Too many"),
            rule(5, Mark::Attention, "Many"),
        ];
        let formats = Formats::measure(rules, &Rows(Vec::new(), Id::new("r")), 0..0);
        let look = |v: i64| formats.look(&Id::new("c"), &CellValue::Integer(v));
        assert_eq!(look(10).unwrap().mark, Some((Mark::Bad, "Too many".into())));
        assert_eq!(
            look(7).unwrap().mark,
            Some((Mark::Attention, "Many".into()))
        );
        assert_eq!(look(1), None);
    }
}
