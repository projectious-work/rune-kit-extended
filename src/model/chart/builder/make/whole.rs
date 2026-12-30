//! The parts of a whole: circles, rings and what is nested.

use super::*;

impl Parts<'_> {
    /// A circle of one group, or a ring for each. With a second picture, the smallest parts are there.
    pub(super) fn pie(&self) -> Result<Built, RecipeGap> {
        let names = names(self.x, Role::X, SLICES)?.ok_or(RecipeGap::Unfit(Role::X))?;
        let sums = self.sums(&names);
        let shown = self.finite_count();
        let slices = |order: &[usize]| -> Vec<PieSlice> {
            let slice = |&i: &usize| PieSlice::new(i.to_string(), &names.all[i]);
            order.iter().map(slice).collect()
        };
        let mut order: Vec<usize> = (0..names.all.len()).collect();
        let spec = |pie: Pie| SpecialSpec::new(self.valued_title(), pie).unit(&self.y.unit);
        if self.recipe.chart == ChartChoice::Rings {
            if self.groups.all.len() > RINGS {
                return Err(RecipeGap::TooMany {
                    role: Role::Group,
                    count: self.groups.all.len(),
                    limit: RINGS,
                });
            }
            let mut rings = Vec::new();
            for (i, (places, name)) in sums.iter().zip(&self.groups.all).enumerate() {
                let values = self.values(places)?;
                rings.push(SpecialSeries::new(i.to_string(), name, values));
            }
            return Ok(self.built(spec(Pie::rings(slices(&order), rings)?), shown));
        }
        let values = self.values(&sums[0])?;
        let rest = match self.recipe.chart {
            ChartChoice::PieOfPie => Some(PieRest::Pie),
            ChartChoice::BarOfPie => Some(PieRest::Bar),
            _ => None,
        };
        let size = |i: usize| values[i].unwrap_or(0.0);
        if rest.is_some() {
            order.sort_by(|&a, &b| size(b).total_cmp(&size(a)));
        }
        let ordered = order.iter().map(|&i| values[i]).collect();
        let mut pie = Pie::new(slices(&order), ordered)?;
        if let Some(rest) = rest {
            let count = order.len();
            if count <= REST {
                return Err(RecipeGap::TooFew {
                    role: Role::X,
                    count,
                    least: REST + 1,
                });
            }
            pie = pie.rest(count - (count / 3).max(REST), rest)?;
        }
        Ok(self.built(spec(pie), shown))
    }

    /// The parts below their groups.
    pub(super) fn hierarchy(&self) -> Result<Built, RecipeGap> {
        let names = match self.x.map(|x| &x.values) {
            Some(BuilderValues::Names(all)) => Names::new(all),
            _ => return Err(RecipeGap::Unfit(Role::X)),
        };
        let grouped = self.group.is_some();
        let mut items = Vec::new();
        if grouped {
            let groups = self.groups.all.iter().enumerate();
            items.extend(groups.map(|(g, name)| HierarchyItem::new(g.to_string(), name)));
        }
        // By row, since there can be many more parts than a chart with an axis has.
        let mut sums: HashMap<(usize, usize), Sum> = HashMap::new();
        let mut order = Vec::new();
        for (row, &value) in self.values.iter().enumerate() {
            if let Some(value) = finite(value) {
                let at = (self.groups.of[row], names.of[row]);
                let sum = sums.entry(at).or_insert_with(|| {
                    order.push(at);
                    Sum::default()
                });
                sum.add(value);
            }
        }
        for (group, name) in order {
            let Some(value) = sums[&(group, name)].value(self.recipe.total)? else {
                continue;
            };
            let item = HierarchyItem::new(format!("{group}/{name}"), &names.all[name]);
            let item = item.value(value);
            items.push(if grouped {
                item.parent(group.to_string())
            } else {
                item
            });
        }
        let chart = BuiltChart::Hierarchy {
            title: self.valued_title(),
            data: Hierarchy::new(items)?,
            sunburst: self.recipe.chart == ChartChoice::Sunburst,
        };
        Ok(self.built(chart, self.finite_count()))
    }
}
