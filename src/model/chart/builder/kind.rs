//! The kinds of charts that a user can choose, what each takes, and how it can be drawn.

use super::{BuilderValues, Total};

/// The kinds of charts that a user can build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChartChoice {
    /// A line for each group.
    Line,
    /// The lines of the groups on top of each other.
    StackedLines,
    /// The same as shares of the whole at each place.
    ShareLines,
    /// A line for each group with the area below it.
    Area,
    /// The areas of the groups on top of each other.
    StackedAreas,
    /// The same as shares of the whole at each place.
    ShareAreas,
    /// A bar for each group.
    Bars,
    /// The bars of the groups on top of each other.
    StackedBars,
    /// The same as shares of the whole at each place.
    ShareBars,
    /// Bars from left to right, for long names.
    HorizontalBars,
    /// Bars from right to left.
    LeftwardBars,
    /// Two columns of values, each with a mark of its own.
    Combination,
    /// A sign for each row; with a column for the size, bubbles.
    Points,
    /// The rows of each group as one line, in their order.
    Curves,
    /// A sign for each group, those at one name connected.
    ConnectedPoints,
    /// Lines from the first of two groups to the second.
    Slope,
    /// The parts of a whole as a full circle.
    Pie,
    /// The parts of a whole as a ring.
    Donut,
    /// A ring for each group.
    Rings,
    /// A circle whose smallest parts are a second circle.
    PieOfPie,
    /// A circle whose smallest parts are a bar.
    BarOfPie,
    /// The parts of a whole, in groups, as nested rectangles.
    Treemap,
    /// The parts of a whole, in groups, as nested rings.
    Sunburst,
    /// Shares in two directions.
    Marimekko,
    /// How often values occur.
    Histogram,
    /// The largest values first, with their share so far.
    Pareto,
    /// Boxes with whiskers.
    Boxes,
    /// Densities by group.
    Violins,
    /// Points counted in hexagons.
    Hexagons,
    /// Rises and falls from a start to an end.
    Waterfall,
    /// Stages.
    Funnel,
    /// Prices with their highest and lowest, with an opening and volumes where there are columns.
    Stock,
    /// A value for each day.
    Calendar,
    /// Profiles over several axes.
    Radar,
    /// Values at places in two directions, with lines of equal value.
    Contours,
    /// Values of countries. The host shows it, see [`BuiltChart::Map`](super::BuiltChart::Map).
    Map,
}

/// What a column is for in a chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Role {
    /// The horizontal axis, the stages, the axes of a profile or the boxes.
    X,
    /// The values; the closing prices of a stock.
    Y,
    /// What parts the values into series.
    Group,
    /// The size of each sign.
    Size,
    /// The second values of a combination.
    Second,
    /// The values at places in two directions.
    Height,
    /// The highest prices.
    High,
    /// The lowest prices.
    Low,
    /// The opening prices.
    Open,
    /// How much was traded.
    Volume,
}

impl Role {
    /// All of them.
    pub(crate) const ALL: [Role; 10] = [
        Role::X,
        Role::Y,
        Role::Group,
        Role::Size,
        Role::Second,
        Role::Height,
        Role::High,
        Role::Low,
        Role::Open,
        Role::Volume,
    ];

    /// Beginnings of the titles by which a column of prices is found, in English and German.
    pub(super) fn words(self) -> &'static [&'static str] {
        match self {
            Role::Y => &["clos", "schlu"],
            Role::High => &["high", "hoch", "höch"],
            Role::Low => &["low", "tief"],
            Role::Open => &["open", "eröffn"],
            Role::Volume => &["volum"],
            _ => &[],
        }
    }
}

/// Which way bars grow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BarsToward {
    /// From the bottom.
    #[default]
    Up,
    /// From the left.
    Right,
    /// From the right.
    Left,
}

impl BarsToward {
    /// All of them, in the order in which they are offered.
    pub const ALL: [BarsToward; 3] = [BarsToward::Up, BarsToward::Right, BarsToward::Left];
}

/// How lines are drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LineLook {
    /// A line.
    #[default]
    Plain,
    /// A line with a sign at each value.
    Marked,
    /// A line without corners.
    Smooth,
    /// A line without corners and with a sign at each value.
    SmoothMarked,
}

impl LineLook {
    /// All of them, in the order in which they are offered.
    pub const ALL: [LineLook; 4] = [
        LineLook::Plain,
        LineLook::Marked,
        LineLook::Smooth,
        LineLook::SmoothMarked,
    ];
}

/// How the values of a combination are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CombinedMark {
    /// Bars beside each other.
    Bars,
    /// Bars on top of each other.
    StackedBars,
    /// Lines.
    Lines,
    /// Areas.
    Areas,
    /// Areas on top of each other.
    StackedAreas,
}

impl CombinedMark {
    /// All of them, in the order in which they are offered for the first values. The second ones are
    /// one series, which has nothing to stand on.
    pub const ALL: [CombinedMark; 5] = [
        CombinedMark::Bars,
        CombinedMark::StackedBars,
        CombinedMark::Lines,
        CombinedMark::Areas,
        CombinedMark::StackedAreas,
    ];
    /// Those for the second values.
    pub const SECOND: [CombinedMark; 3] =
        [CombinedMark::Lines, CombinedMark::Bars, CombinedMark::Areas];
}

/// The groups in which the kinds are offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Family {
    Lines,
    Areas,
    Bars,
    Points,
    Whole,
    Spread,
    Course,
    Other,
}

/// Which columns a role takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Want {
    names: bool,
    numbers: bool,
    times: bool,
    pub(crate) needed: bool,
}

impl Want {
    pub(super) fn takes(self, values: &BuilderValues) -> bool {
        match values {
            BuilderValues::Names(_) => self.names,
            BuilderValues::Numbers(_) => self.numbers,
            BuilderValues::Times(_) => self.times,
        }
    }
}

impl ChartChoice {
    /// All kinds, in the order in which they are offered.
    pub const ALL: [ChartChoice; 36] = [
        ChartChoice::Line,
        ChartChoice::StackedLines,
        ChartChoice::ShareLines,
        ChartChoice::Area,
        ChartChoice::StackedAreas,
        ChartChoice::ShareAreas,
        ChartChoice::Bars,
        ChartChoice::StackedBars,
        ChartChoice::ShareBars,
        ChartChoice::HorizontalBars,
        ChartChoice::LeftwardBars,
        ChartChoice::Combination,
        ChartChoice::Points,
        ChartChoice::Curves,
        ChartChoice::ConnectedPoints,
        ChartChoice::Slope,
        ChartChoice::Pie,
        ChartChoice::Donut,
        ChartChoice::Rings,
        ChartChoice::PieOfPie,
        ChartChoice::BarOfPie,
        ChartChoice::Treemap,
        ChartChoice::Sunburst,
        ChartChoice::Marimekko,
        ChartChoice::Histogram,
        ChartChoice::Pareto,
        ChartChoice::Boxes,
        ChartChoice::Violins,
        ChartChoice::Hexagons,
        ChartChoice::Waterfall,
        ChartChoice::Funnel,
        ChartChoice::Stock,
        ChartChoice::Calendar,
        ChartChoice::Radar,
        ChartChoice::Contours,
        ChartChoice::Map,
    ];

    /// The group in which it is offered.
    pub(crate) fn family(self) -> Family {
        use ChartChoice as C;
        match self {
            C::Line | C::StackedLines | C::ShareLines => Family::Lines,
            C::Area | C::StackedAreas | C::ShareAreas => Family::Areas,
            C::Bars
            | C::StackedBars
            | C::ShareBars
            | C::HorizontalBars
            | C::LeftwardBars
            | C::Combination => Family::Bars,
            C::Points | C::Curves | C::ConnectedPoints | C::Slope => Family::Points,
            C::Pie
            | C::Donut
            | C::Rings
            | C::PieOfPie
            | C::BarOfPie
            | C::Treemap
            | C::Sunburst
            | C::Marimekko => Family::Whole,
            C::Histogram | C::Pareto | C::Boxes | C::Violins | C::Hexagons => Family::Spread,
            C::Waterfall | C::Funnel | C::Stock | C::Calendar => Family::Course,
            C::Radar | C::Contours | C::Map => Family::Other,
        }
    }

    /// What the kind takes for a role; `None` where it has no such role.
    pub(crate) fn want(self, role: Role) -> Option<Want> {
        use ChartChoice as C;
        let want = |names, numbers, needed| {
            Some(Want {
                names,
                numbers,
                // A time is a place along an axis; its sum or mean says nothing.
                times: numbers && role == Role::X,
                needed,
            })
        };
        match role {
            Role::Y => want(false, true, true),
            Role::X => match self {
                C::Histogram => None,
                C::Calendar | C::Stock => Some(Want {
                    names: false,
                    numbers: false,
                    times: true,
                    needed: true,
                }),
                C::Points | C::Hexagons => want(false, true, true),
                // Their axes count in numbers, not in days.
                C::Curves | C::Contours => Some(Want {
                    names: false,
                    numbers: true,
                    times: false,
                    needed: true,
                }),
                C::Boxes | C::Violins => want(true, false, false),
                _ if self.over_an_axis() => want(true, true, true),
                _ => want(true, false, true),
            },
            Role::Group => match self {
                C::Marimekko
                | C::StackedLines
                | C::ShareLines
                | C::StackedAreas
                | C::ShareAreas
                | C::StackedBars
                | C::ShareBars
                | C::Rings
                | C::ConnectedPoints
                | C::Slope => want(true, false, true),
                C::Line
                | C::Area
                | C::Bars
                | C::HorizontalBars
                | C::LeftwardBars
                | C::Combination
                | C::Points
                | C::Curves
                | C::Treemap
                | C::Sunburst
                | C::Radar => want(true, false, false),
                _ => None,
            },
            Role::Size if self == C::Points => want(false, true, false),
            Role::Second if self == C::Combination => want(false, true, true),
            Role::Height if self == C::Contours => want(false, true, true),
            Role::High | Role::Low if self == C::Stock => want(false, true, true),
            Role::Open | Role::Volume if self == C::Stock => want(false, true, false),
            _ => None,
        }
    }

    /// Whether its places are names, numbers or times along an axis.
    fn over_an_axis(self) -> bool {
        use ChartChoice as C;
        matches!(self.family(), Family::Lines | Family::Areas)
            || matches!(
                self,
                C::Bars | C::StackedBars | C::ShareBars | C::Combination
            )
    }

    /// Whether the kind has a role.
    pub fn has(self, role: Role) -> bool {
        self.want(role).is_some()
    }

    /// Whether the kind needs a column for a role.
    pub fn needs(self, role: Role) -> bool {
        self.want(role).is_some_and(|w| w.needed)
    }

    /// Whether several rows at one place become one value.
    pub fn has_total(self) -> bool {
        use ChartChoice as C;
        !matches!(
            self,
            C::Points | C::Curves | C::Histogram | C::Boxes | C::Violins | C::Hexagons | C::Stock
        )
    }

    /// How several rows can become one value. Parts of a whole are sums or counts: means, smallest and
    /// largest values add up to nothing.
    pub fn totals(self) -> &'static [Total] {
        use ChartChoice as C;
        if !self.has_total() {
            return &[];
        }
        match self {
            C::ShareBars | C::ShareLines | C::ShareAreas | C::Pareto => &[Total::Sum, Total::Count],
            _ if self.family() == Family::Whole => &[Total::Sum, Total::Count],
            _ => &Total::ALL,
        }
    }

    /// Which ways its bars can grow, where the places are names.
    pub fn directions(self) -> &'static [BarsToward] {
        use ChartChoice as C;
        match self {
            C::Bars | C::StackedBars | C::ShareBars => &BarsToward::ALL,
            _ => &[],
        }
    }

    /// How its lines can be drawn. One on top of another has corners, since between two values it could
    /// cross the one below.
    pub fn looks(self) -> &'static [LineLook] {
        use ChartChoice as C;
        match self {
            C::Line | C::Curves | C::Combination => &LineLook::ALL,
            C::StackedLines | C::ShareLines => &LineLook::ALL[..2],
            _ => &[],
        }
    }
}
