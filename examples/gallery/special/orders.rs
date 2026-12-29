//! The made-up orders from which the chart builder of the gallery starts.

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
