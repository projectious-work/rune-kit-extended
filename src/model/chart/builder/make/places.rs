//! Steps, prices, fields and countries.

use super::*;

impl Parts<'_> {
    /// A value for each name: the largest first, or as rises and falls after the first one. Those end in
    /// a bar with the name of the values.
    pub(super) fn steps(&self) -> Result<Built, RecipeGap> {
        let names = self.x_names()?.ok_or(RecipeGap::Unfit(Role::X))?;
        let values = self.values(&self.sums(&names)[0])?;
        let all = names.all.iter().zip(values);
        let spec = if self.recipe.chart == ChartChoice::Pareto {
            let items = all.map(|(name, value)| ParetoItem::new(name, value));
            StatSpec::pareto(self.title, items.collect())
        } else {
            let step = |(i, (name, value)): (usize, (&String, Option<f64>))| {
                let kind = match i {
                    0 => WaterfallKind::Start(value.unwrap_or(0.0)),
                    _ => WaterfallKind::Change(value),
                };
                WaterfallStep::new(name, kind)
            };
            let mut steps: Vec<WaterfallStep> = all.enumerate().map(step).collect();
            steps.push(WaterfallStep::new(&self.y.title, WaterfallKind::End));
            StatSpec::waterfall(self.title, steps)
        };
        let spec = spec.y_title(self.y.full_title());
        spec.figures()?;
        Ok(self.built(spec, self.finite_count()))
    }

    /// Prices by time. Rows of one time are one period, in their order.
    pub(super) fn prices(&self) -> Result<Built, RecipeGap> {
        let of = |role| Ok::<_, RecipeGap>(numbers(self.needed(role)?));
        let (highs, lows) = (of(Role::High)?, of(Role::Low)?);
        let opens = self.column(Role::Open)?.map(numbers);
        let volumes = self.column(Role::Volume)?.map(numbers);
        let times = self.x.map_or(&[][..], numbers);
        let mut rows: Vec<Period> = Vec::new();
        for (row, &close) in self.values.iter().enumerate() {
            let close = finite(close);
            let open = opens.map_or(close, |all| finite(all[row]));
            let at = finite(times[row]).filter(|t| t.abs() < i64::MAX as f64);
            let (Some(t), Some(open), Some(high), Some(low), Some(close)) =
                (at, open, finite(highs[row]), finite(lows[row]), close)
            else {
                continue;
            };
            let candle = Candle {
                t_ms: t as i64,
                open,
                high,
                low,
                close,
            };
            let volume = volumes.and_then(|all| finite(all[row]));
            rows.push(Period { candle, volume });
        }
        let shown = rows.len();
        if shown == 0 {
            return Err(RecipeGap::Empty);
        }
        rows.sort_by_key(|p| p.candle.t_ms);
        let periods: Vec<Period> = rows
            .chunk_by(|a, b| a.candle.t_ms == b.candle.t_ms)
            .map(|same| {
                let mut all = same[0];
                for period in &same[1..] {
                    all.candle.high = all.candle.high.max(period.candle.high);
                    all.candle.low = all.candle.low.min(period.candle.low);
                    all.candle.close = period.candle.close;
                    let volumes = [all.volume, period.volume].into_iter().flatten();
                    all.volume = volumes.reduce(|a, b| a + b);
                }
                all
            })
            .collect();
        let mut spec = FinancialSpec::new(self.title, periods);
        if opens.is_none() {
            spec = spec.high_low_close();
        }
        if volumes.is_none() {
            spec = spec.prices_only();
        }
        spec.check()?;
        Ok(self.built(spec, shown))
    }

    /// Values at each pair of places.
    pub(super) fn field(&self) -> Result<Built, RecipeGap> {
        let heights = self.needed(Role::Height)?;
        let across = self.x.map_or(&[][..], numbers);
        let mut rows = Vec::new();
        for ((&x, &y), &value) in across.iter().zip(self.values).zip(numbers(heights)) {
            if let (Some(x), Some(y), Some(value)) = (finite(x), finite(y), finite(value)) {
                rows.push((x, y, value));
            }
        }
        let side = |role: Role, of: &dyn Fn(&(f64, f64, f64)) -> f64| {
            let mut places: Vec<f64> = rows.iter().map(of).collect();
            places.sort_by(f64::total_cmp);
            places.dedup();
            let count = places.len();
            match SIDES {
                [least, _] if count < least => Err(RecipeGap::TooFew { role, count, least }),
                [_, limit] if count > limit => Err(RecipeGap::TooMany { role, count, limit }),
                _ => Ok(places),
            }
        };
        let (xs, ys) = (side(Role::X, &|r| r.0)?, side(Role::Y, &|r| r.1)?);
        let mut sums = vec![Sum::default(); xs.len() * ys.len()];
        for (x, y, value) in &rows {
            let column = xs.partition_point(|v| v < x);
            let row = ys.partition_point(|v| v < y);
            sums[row * xs.len() + column].add(*value);
        }
        let values = self.values(&sums)?;
        let title = match (self.title, heights.full_title()) {
            ("", title) => title,
            (own, title) => format!("{own}: {title}"),
        };
        let spec = SpecialSpec::new(title, Field::new(xs, ys, values)?).unit(&heights.unit);
        let x = self.x.map_or_else(String::new, BuilderColumn::full_title);
        Ok(self.built(spec.axes(x, self.y.full_title()), rows.len()))
    }

    /// A value for each country, by the names of the table.
    pub(super) fn map(&self) -> Result<Built, RecipeGap> {
        let names = match self.x.map(|x| &x.values) {
            Some(BuilderValues::Names(all)) => Names::new(all),
            _ => return Err(RecipeGap::Unfit(Role::X)),
        };
        let values = names.all.iter().zip(self.values(&self.sums(&names)[0])?);
        let values = values.filter_map(|(name, value)| Some((name.clone(), value?)));
        let chart = BuiltChart::Map {
            title: self.valued_title(),
            values: values.collect(),
        };
        Ok(self.built(chart, self.finite_count()))
    }
}
