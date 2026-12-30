//! The made-up tables from which the user of the gallery builds charts.

use rune_kit_extended::model::base::ModelError;
use rune_kit_extended::model::chart::{BuilderColumn, BuilderTable};

/// Orders of half a year: the week, the region, the product, the customer, the pieces, the amount and
/// the quarter.
pub fn orders() -> Result<BuilderTable, ModelError> {
    const COUNT: usize = 240;
    let regions = ["North", "South", "East", "West"];
    let products = ["Pumps", "Valves", "Service"];
    let pick = |i: usize, by: usize, of: usize| (i * by + i / 7) % of;
    let start = 1_767_571_200_000.0;
    let week = |i: usize| start + (i * 26 / COUNT) as f64 * 604_800_000.0;
    let pieces = |i: usize| 2 + pick(i, 13, 9) + 3 * pick(i, 5, 3);
    let amount = |i: usize| {
        let price = [310.0, 145.0, 90.0][pick(i, 5, 3)];
        let season = 1.0 + 0.35 * (i as f64 / 38.0).sin();
        // One order has no amount yet.
        (i != 200).then(|| (pieces(i) as f64 * price * season).round())
    };
    let all = 0..COUNT;
    let names = |of: &dyn Fn(usize) -> String| (0..COUNT).map(of).collect::<Vec<_>>();
    BuilderTable::new(vec![
        BuilderColumn::times(
            "week",
            "Week",
            all.clone().map(|i| Some(week(i))).collect::<Vec<_>>(),
        ),
        BuilderColumn::names(
            "region",
            "Region",
            names(&|i| regions[pick(i, 3, 4)].into()),
        ),
        BuilderColumn::names(
            "product",
            "Product",
            names(&|i| products[pick(i, 5, 3)].into()),
        ),
        BuilderColumn::names(
            "customer",
            "Customer",
            names(&|i| format!("Customer {}", i % 87)),
        ),
        BuilderColumn::numbers(
            "pieces",
            "Pieces",
            all.clone()
                .map(|i| Some(pieces(i) as f64))
                .collect::<Vec<_>>(),
        ),
        BuilderColumn::numbers("amount", "Amount", all.map(amount).collect::<Vec<_>>()).unit("€"),
        BuilderColumn::names(
            "quarter",
            "Quarter",
            names(&|i| format!("Quarter {}", 1 + i * 2 / COUNT)),
        ),
    ])
}

/// The prices of a year, one row for each day on which there was trade.
pub fn prices() -> Result<BuilderTable, ModelError> {
    const COUNT: usize = 120;
    let start = 1_767_571_200_000.0;
    let day = |i: usize| start + ((i / 5) * 7 + i % 5) as f64 * 86_400_000.0;
    let cents = |v: f64| (v * 100.0).round() / 100.0;
    let close = |i: usize| {
        let i = i as f64;
        80.0 + i * 0.12 + 6.0 * (i / 14.0).sin() + 1.8 * (i * 1.7).sin()
    };
    let open = |i: usize| close(i.max(1) - 1) + 0.6 * (i as f64 * 2.3).cos();
    let high = |i: usize| close(i).max(open(i)) + 0.5 + 0.9 * (i as f64 * 0.9).sin().abs();
    let low = |i: usize| close(i).min(open(i)) - 0.4 - 0.9 * (i as f64 * 1.3).cos().abs();
    let traded = |i: usize| 900.0 + 60.0 * (i % 9) as f64 + 700.0 * (close(i) - open(i)).abs();
    let all = |of: &dyn Fn(usize) -> f64| (0..COUNT).map(|i| Some(of(i))).collect::<Vec<_>>();
    BuilderTable::new(vec![
        BuilderColumn::times("day", "Day", all(&day)),
        BuilderColumn::numbers("open", "Opening price", all(&|i| cents(open(i)))).unit("€"),
        BuilderColumn::numbers("high", "Highest price", all(&|i| cents(high(i)))).unit("€"),
        BuilderColumn::numbers("low", "Lowest price", all(&|i| cents(low(i)))).unit("€"),
        BuilderColumn::numbers("close", "Closing price", all(&|i| cents(close(i)))).unit("€"),
        BuilderColumn::numbers("volume", "Volume", all(&|i| traded(i).round())),
    ])
}

/// Guests of a house by the country they came from.
pub fn guests() -> Result<BuilderTable, ModelError> {
    let rows = [
        ("Germany", "Europe", 412.0, 2.4),
        ("France", "Europe", 188.0, 2.1),
        ("Italy", "Europe", 143.0, 2.8),
        ("Spain", "Europe", 97.0, 3.0),
        ("Poland", "Europe", 121.0, 1.9),
        ("Austria", "Europe", 96.0, 2.2),
        ("Netherlands", "Europe", 164.0, 2.0),
        ("Sweden", "Europe", 58.0, 2.6),
        ("United Kingdom", "Europe", 151.0, 2.5),
        ("United States", "America", 176.0, 3.9),
        ("Canada", "America", 44.0, 4.1),
        ("Brazil", "America", 39.0, 4.6),
        ("Japan", "Asia", 87.0, 3.4),
        ("India", "Asia", 62.0, 4.4),
        ("China", "Asia", 74.0, 3.7),
        ("Australia", "Oceania", 35.0, 5.2),
    ];
    BuilderTable::new(vec![
        BuilderColumn::names("country", "Country", rows.map(|r| r.0.to_owned()).to_vec()),
        BuilderColumn::names("part", "Continent", rows.map(|r| r.1.to_owned()).to_vec()),
        BuilderColumn::numbers("guests", "Guests", rows.map(|r| Some(r.2)).to_vec()),
        BuilderColumn::numbers(
            "nights",
            "Nights for each guest",
            rows.map(|r| Some(r.3)).to_vec(),
        ),
    ])
}

/// How warm a plate is at 21 by 15 places.
pub fn plate() -> Result<BuilderTable, ModelError> {
    let at = |i: usize| [(i % 21) as f64 * 5.0, (i / 21) as f64 * 5.0];
    let warm = |[x, y]: [f64; 2]| {
        let hot = |cx: f64, cy: f64, wide: f64| {
            (-((x - cx).powi(2) + (y - cy).powi(2)) / (wide * wide)).exp()
        };
        ((20.0 + 58.0 * hot(32.0, 42.0, 26.0) + 34.0 * hot(78.0, 20.0, 19.0)) * 10.0).round() / 10.0
    };
    let all = |of: &dyn Fn(usize) -> f64| (0..315).map(|i| Some(of(i))).collect::<Vec<_>>();
    BuilderTable::new(vec![
        BuilderColumn::numbers("across", "Across", all(&|i| at(i)[0])).unit("cm"),
        BuilderColumn::numbers("up", "Up", all(&|i| at(i)[1])).unit("cm"),
        BuilderColumn::numbers("warm", "Temperature", all(&|i| warm(at(i)))).unit("°C"),
    ])
}
