//! The five workloads (`workload`, `RKA-047`).

/// One data set with its script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workload {
    /// The pointer moving over a line.
    ChartHover,
    /// Zoom and pan over a line.
    ChartZoom,
    /// Candles that change while the chart is dragged.
    CandlesLive,
    /// Dragging bars and scrolling rows.
    GanttDrag,
    /// A zoom through a million samples.
    ChartHistory,
}

impl Workload {
    /// In the order of the specification, which is that of measuring and of the results.
    pub const ALL: [Workload; 5] = [
        Workload::ChartHover,
        Workload::ChartZoom,
        Workload::CandlesLive,
        Workload::GanttDrag,
        Workload::ChartHistory,
    ];

    /// The name on the command line and in the results.
    pub fn id(self) -> &'static str {
        match self {
            Workload::ChartHover => "chart-hover",
            Workload::ChartZoom => "chart-zoom",
            Workload::CandlesLive => "candles-live",
            Workload::GanttDrag => "gantt-drag",
            Workload::ChartHistory => "chart-history",
        }
    }

    /// The workload with this name.
    pub fn from_id(id: &str) -> Option<Workload> {
        Workload::ALL.into_iter().find(|w| w.id() == id)
    }

    /// A stress workload has no target.
    pub fn stress(self) -> bool {
        self == Workload::ChartHistory
    }
}
