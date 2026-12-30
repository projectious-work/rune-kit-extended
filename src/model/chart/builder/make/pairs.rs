//! Two columns of values in one chart, and lines through the rows in their order.

use super::*;

impl Parts<'_> {
    /// Two columns of values over the same places.
    pub(super) fn combination(&self) -> Result<Built, RecipeGap> {
        let second = self.needed(Role::Second)?;
        let other = Parts {
            y: second,
            values: numbers(second),
            groups: Names::one(&second.title, self.values.len()),
            x: self.x,
            size: None,
            group: None,
            ..*self
        };
        let mark = |of: CombinedMark| match of {
            CombinedMark::Bars | CombinedMark::StackedBars => Mark::Bars,
            CombinedMark::Lines => Mark::Line,
            CombinedMark::Areas | CombinedMark::StackedAreas => Mark::Area,
        };
        let [first, then] = self.recipe.marks;
        let stacked = matches!(
            first,
            CombinedMark::StackedBars | CombinedMark::StackedAreas
        );
        let (first, then) = (mark(first), mark(then));
        // On one axis the second values would stand on the first ones.
        let beside = self.recipe.second_axis || (stacked && first == then);
        let names = self.x_names()?;
        let kind = match &names {
            Some(names) => AxisKind::Categories(names.all.clone().into()),
            None => self.axis(),
        };
        let mut spec = self.spec(kind);
        if beside {
            spec = spec.second_y(AxisSpec::new(second.full_title(), AxisKind::Linear));
        } else {
            // Both read the same axis, so it has the names of both.
            let title = format!("{} / {}", self.y.full_title(), second.full_title());
            let x = spec.x().clone();
            spec = ChartSpec::new(self.title, x, AxisSpec::new(title, AxisKind::Linear));
        }
        if stacked {
            spec = spec.stacked_marks(&[first]).stacked(Stacking::Values);
        }
        let (own, shown) = self.series(names.as_ref(), stacked && first == Mark::Area)?;
        let (more, also) = other.series(names.as_ref(), false)?;
        let own = own.into_iter().zip(&self.groups.all).enumerate();
        for (i, (samples, name)) in own {
            let series = Series::new(Id::new(i.to_string()), name, first, samples);
            spec = spec.series(self.looking(series));
        }
        for samples in more {
            let series = Series::new(Id::new("second"), &second.title, then, samples);
            let series = self.looking(series);
            spec = spec.series(if beside {
                series.on_second_axis()
            } else {
                series
            });
        }
        spec.check()?;
        Ok(self.built(spec, shown.max(also)))
    }

    /// The rows of each group as a line in their order.
    pub(super) fn curves(&self) -> Result<Built, RecipeGap> {
        let places = self.x.map_or(&[][..], numbers);
        let mut all = vec![Vec::new(); self.groups.all.len()];
        let mut shown = 0;
        for (row, (&x, &y)) in places.iter().zip(self.values).enumerate() {
            if let Some(x) = finite(x) {
                // The chart itself says which points have no value.
                shown += 1;
                all[self.groups.of[row]].push((x, finite(y)));
            }
        }
        let mark = match self.look() {
            LineLook::Plain => XyMark::Line,
            LineLook::Marked => XyMark::Both,
            LineLook::Smooth => XyMark::Smooth,
            LineLook::SmoothMarked => XyMark::SmoothBoth,
        };
        let series = all.into_iter().zip(&self.groups.all).enumerate();
        let series =
            series.map(|(i, (points, name))| XySeries::new(i.to_string(), name, points).mark(mark));
        let spec = SpecialSpec::new(self.title, Xy::new(series.collect())?);
        let x = self.x.map_or_else(String::new, BuilderColumn::full_title);
        Ok(self.built(spec.axes(x, self.y.full_title()), shown))
    }
}
