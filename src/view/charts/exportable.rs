//! The charts as subjects of an export (`chart-export`): their titles and their data.

use rune_kit::Kit;

use crate::model::export::Sheet;
use crate::model::time::Zone;
use crate::view::export::Exportable;
use crate::view::messages::{ChartMessages, Messages};

/// A chart gives its title and its sheet with the texts it needs.
macro_rules! exportable {
    ($state:ty, |$own:ident| $name:expr, |$zone:ident, $kit:ident| $sheet:expr) => {
        impl Exportable for $state {
            fn export_name(&self, _: &Kit) -> String {
                let $own = self;
                $name
            }

            fn export_sheet(&self, $zone: &Zone, $kit: &Kit) -> Option<Sheet> {
                let $own = self;
                Some($sheet)
            }
        }
    };
}

#[cfg(feature = "series-chart")]
exportable!(
    super::ChartState,
    |chart| chart.spec().title().to_owned(),
    |zone, kit| chart.sheet(zone, &kit.ext::<Messages>())
);
#[cfg(feature = "index-chart")]
exportable!(
    super::IndexState,
    |chart| chart.chart().spec().title().to_owned(),
    |zone, kit| chart.chart().sheet(zone, &kit.ext::<Messages>())
);
#[cfg(feature = "donut-chart")]
exportable!(
    super::DonutState,
    |chart| chart.title().to_owned(),
    |_zone, kit| chart.sheet(&kit.ext::<ChartMessages>())
);
#[cfg(feature = "slope-chart")]
exportable!(
    super::SlopeState,
    |chart| chart.title().to_owned(),
    |_zone, kit| chart.sheet(&kit.ext::<ChartMessages>())
);
#[cfg(feature = "calendar-heatmap")]
exportable!(
    super::CalendarHeatmapState,
    |chart| chart.title().to_owned(),
    |_zone, kit| chart.sheet(&kit.ext::<ChartMessages>())
);
#[cfg(feature = "financial-chart")]
exportable!(
    super::FinancialState,
    |chart| chart.spec().title().to_owned(),
    |zone, kit| chart.sheet(zone, &kit.ext::<Messages>())
);
#[cfg(feature = "statistical-chart")]
exportable!(
    super::StatisticalState,
    |chart| chart.spec().title().to_owned(),
    |_zone, kit| chart.sheet(&kit.ext::<Messages>())
);
#[cfg(feature = "delivery-charts")]
impl Exportable for super::FlowState {
    fn export_name(&self, kit: &Kit) -> String {
        kit.ext::<Messages>().delivery_flow_title.clone()
    }

    fn export_sheet(&self, _: &Zone, kit: &Kit) -> Option<Sheet> {
        Some(self.sheet(&kit.ext::<Messages>()))
    }
}
#[cfg(feature = "hierarchy-chart")]
exportable!(
    super::HierarchyState,
    |chart| chart.title.clone(),
    |_zone, kit| chart.sheet(&kit.ext::<Messages>())
);
#[cfg(feature = "sankey-chart")]
exportable!(
    super::SankeyState,
    |chart| chart.title.clone(),
    |_zone, kit| chart.sheet(
        &kit.ext::<Messages>(),
        &kit.ext::<crate::view::messages::ExportMessages>()
    )
);
#[cfg(feature = "charts-special-base")]
exportable!(
    super::SpecialState,
    |chart| chart.spec().title().to_owned(),
    |zone, kit| chart.sheet(zone, &kit.ext::<crate::view::messages::SpecialMessages>())
);
