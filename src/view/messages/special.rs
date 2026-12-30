//! The texts of the special charts and of the chart builder.

use rune_kit::{Kit, KitExt};

/// Makes [`SpecialMessages`] from a table, as `messages!` does for the other texts.
macro_rules! texts {
    ($($(#[$doc:meta])+ $field:ident: $text:literal,)+) => {
        /// The texts of the special charts and of the chart builder, in English by default. The `Kit`
        /// carries them, so a host replaces them once with `Kit::with_ext`.
        #[derive(Clone, Debug, PartialEq)]
        pub struct SpecialMessages {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for SpecialMessages {
            fn default() -> SpecialMessages {
                SpecialMessages {
                    $($field: $text.into(),)+
                }
            }
        }
    };
}

impl KitExt for SpecialMessages {
    fn derive(_: &Kit) -> SpecialMessages {
        SpecialMessages::default()
    }
}

texts! {
    /// A value with its unit.
    with_unit: "{value} {unit}",
    /// A name with its value, such as in a readout.
    pair: "{name}: {value}",
    /// Two names that are one place together.
    both: "{first}, {second}",
    /// From one value to another.
    span: "{from} to {to}",
    /// A share in percent.
    percent: "{value} %",
    /// A share with the amount that it is.
    share_of: "{share} ({amount})",
    /// An item with its values, as announced.
    said: "{name}: {values}",
    /// A place without a value.
    missing: "no value",
    /// A value that is no finite number.
    not_finite: "not finite",
    /// A chart without data.
    empty: "Nothing to draw.",
    /// How many values are missing.
    count_missing: "Without a value: {count}.",
    /// How many values are not finite.
    count_not_finite: "Not a number: {count}.",
    /// How many values are negative and so not drawn.
    count_negative: "Negative, not drawn: {count}.",
    /// How many values are beyond their scale and drawn at its end.
    count_beyond: "Beyond the scale, drawn at its end: {count}.",
    /// How many values are beyond their scale and not drawn.
    count_outside: "Beyond the scale, not drawn: {count}.",
    /// How many items have no place in the chart.
    count_no_place: "Without a place in the chart: {count}.",
    /// The name of the choice between the pictures of a chart.
    shapes: "Picture",
    /// The value of an item.
    value: "Value",
    /// The name of an item.
    name: "Name",
    /// The target of a goal.
    target: "Target",
    /// The share of the target.
    reached: "Of the target",
    /// The band of a value.
    band: "Band",
    /// The scale of a value.
    scale: "Scale",
    /// The start of a scale, in the head of a column.
    scale_from: "Scale from",
    /// The end of a scale, in the head of a column.
    scale_to: "Scale to",
    /// The label of the target on a dial.
    target_at: "Target {value}",
    /// The summary of goals.
    goals_summary: "{count} goals, {reached} met.",
    /// A stage of a funnel.
    stage: "Stage",
    /// The share of the first stage.
    of_first: "Of the first",
    /// The share of the stage before.
    of_previous: "Of the one before",
    /// The summary of a funnel.
    funnel_summary: "{count} stages from {first} to {last}.",
    /// A series.
    series: "Series",
    /// An axis of a radar chart.
    axis: "Axis",
    /// The summary of a radar chart.
    radar_summary: "{series} series over {axes} axes.",
    /// A group of values.
    group: "Group",
    /// How many values there are.
    count: "Count",
    /// The middle value.
    median: "Median",
    /// The lower quartile.
    lower: "Lower quartile",
    /// The upper quartile.
    upper: "Upper quartile",
    /// The smallest value.
    smallest: "Smallest",
    /// The largest value.
    largest: "Largest",
    /// The width of the kernel of a density.
    bandwidth: "Bandwidth",
    /// The picture of mirrored densities.
    violins: "Violins",
    /// The picture of densities above each other.
    ridges: "Ridges",
    /// The picture of single values.
    swarm: "Dots",
    /// The sign of the box in a violin.
    middle_half: "Middle half of the values",
    /// The summary of a distribution.
    distribution_summary: "{groups} groups with {count} values.",
    /// A column of a Marimekko chart.
    column: "Column",
    /// The share of a column.
    of_column: "Of the column",
    /// The share of everything.
    of_all: "Of all",
    /// The summary of a Marimekko chart.
    marimekko_summary: "{columns} columns with {series} parts, {total} in total.",
    /// A row of a chart.
    row: "Row",
    /// The place along the horizontal axis.
    place: "Place",
    /// A band above the base of a horizon chart.
    above: "Above: {span}",
    /// A band below the base of a horizon chart, whose areas hang from the top.
    below: "Below, from the top: {span}",
    /// The summary of a horizon chart.
    horizon_summary: "{rows} rows with {places} places, {bands} bands of {height} from {base}.",
    /// A record.
    record: "Record",
    /// The picture of scatter plots.
    matrix: "Matrix",
    /// The picture of parallel axes.
    parallel: "Parallel axes",
    /// A correlation of two variables.
    correlation: "r = {value}",
    /// How many records are inside the ranges.
    inside: "{count} of {all} records are inside the ranges.",
    /// The range of a variable.
    range: "{name} from {from} to {to}",
    /// A variable whose range was taken away.
    no_range: "{name}: all values",
    /// The hint for ranges.
    range_hint: "Drag along an axis to choose a range; a press on the axis takes it away.",
    /// The button that takes all ranges away.
    clear_ranges: "Clear ranges",
    /// The summary of records.
    records_summary: "{records} records with {variables} variables.",
    /// The picture of lines of equal value.
    contours: "Contours",
    /// The picture of single cells.
    cells: "Cells",
    /// The picture of lines of equal value without areas.
    contour_lines: "Contour lines",
    /// The picture of a radar with areas.
    areas: "Areas",
    /// The picture with lines and points.
    lines_and_points: "Lines and points",
    /// The picture with lines alone.
    lines: "Lines",
    /// The summary of a field.
    field_summary: "{columns} by {rows} values from {from} to {to}.",
    /// The number of points in a hexagon.
    points: "Points",
    /// The summary of points in hexagons.
    hexbin_summary: "{count} points in {cells} hexagons, at most {most} in one.",
    /// An angle.
    angle: "Angle",
    /// An angle in degrees.
    degrees: "{value}°",
    /// The summary of a polar chart.
    polar_summary: "{series} series with {count} points from {from} to {to}.",
    /// The summary of a ternary chart.
    ternary_summary: "{count} mixtures of {a}, {b} and {c}.",
    /// Where an impedance was measured.
    measured_at: "At",
    /// An impedance.
    impedance: "Impedance",
    /// A positive reactance.
    inductive: "{resistance} + j{reactance} Ω",
    /// A negative reactance.
    capacitive: "{resistance} − j{reactance} Ω",
    /// The real part of an impedance, in the head of a column.
    resistance: "Resistance, Ω",
    /// The imaginary part of an impedance, in the head of a column.
    reactance: "Reactance, Ω",
    /// The angle of a reflection, in the head of a column.
    reflection_angle: "Angle of the reflection, °",
    /// The size of a reflection.
    reflection: "Reflection",
    /// The size and angle of a reflection.
    reflection_at: "{size} at {angle}°",
    /// The standing wave ratio.
    standing_wave: "Standing wave ratio",
    /// A ratio without an end.
    infinite: "infinite",
    /// The choice of the kind in the chart builder.
    builder_chart: "Chart",
    /// The choice of the column along the horizontal axis.
    builder_x: "Horizontal axis",
    /// The choice of the column of the values where they go up.
    builder_y: "Vertical axis",
    /// The choice of the column of the values.
    builder_values: "Values",
    /// The choice of the column that parts the values into groups.
    builder_groups: "Groups",
    /// The choice of the column with the stages of a funnel.
    builder_stages: "Stages",
    /// The choice of the column with the axes of a radar chart.
    builder_axes: "Axes",
    /// The choice of the column with the columns of a Marimekko chart.
    builder_columns: "Columns",
    /// The choice of the column with the series.
    builder_series: "Series",
    /// The choice of the column with the parts of a Marimekko chart.
    builder_parts: "Parts",
    /// The choice of the column with the names beside bars, points or lines.
    builder_names: "Names",
    /// The choice of the column with the days of a calendar.
    builder_days: "Days",
    /// The choice of the name at the first end of a slope chart.
    builder_first_end: "First end",
    /// The choice of the column with the two ends of a slope chart.
    builder_ends: "Before and after",
    /// The choice of the column with the size of points.
    builder_size: "Size",
    /// The choice of how several rows become one value.
    builder_total: "Several rows become",
    /// No column for a role.
    builder_none: "None",
    /// A choice that is still open.
    builder_open: "Choose",
    /// The name of the group of choices.
    builder_choices: "What the chart shows",
    /// The kind with lines.
    kind_line: "Line",
    /// The kind with areas.
    kind_area: "Area",
    /// The kind with areas on top of each other.
    kind_stacked_areas: "Stacked areas",
    /// The kind with bars.
    kind_bars: "Bars",
    /// The kind with bars on top of each other.
    kind_stacked_bars: "Stacked bars",
    /// The kind with bars as shares of the whole.
    kind_share_bars: "Shares as bars",
    /// The kind with bars from left to right.
    kind_horizontal_bars: "Horizontal bars",
    /// The kind with points.
    kind_points: "Points",
    /// The kind with points that are connected.
    kind_connected_points: "Connected points",
    /// The kind with lines between two ends.
    kind_slope: "Slope chart",
    /// The kind with the parts of a ring.
    kind_donut: "Donut",
    /// The kind with a value for each day.
    kind_calendar: "Calendar",
    /// The kind that counts values.
    kind_histogram: "Histogram",
    /// The kind with boxes.
    kind_boxes: "Box plot",
    /// The kind with densities.
    kind_violins: "Violins",
    /// The kind with stages.
    kind_funnel: "Funnel",
    /// The kind with profiles.
    kind_radar: "Radar",
    /// The kind with shares in two directions.
    kind_marimekko: "Marimekko",
    /// The kind that counts points.
    kind_hexagons: "Hexagons",
    /// The sum of several rows.
    total_sum: "Sum",
    /// Their mean.
    total_mean: "Mean",
    /// The smallest of them.
    total_least: "Smallest",
    /// The largest of them.
    total_most: "Largest",
    /// How many have a value.
    total_count: "Count",
    /// A role without a column.
    gap_needs: "Choose a column for: {role}.",
    /// A role whose column is gone or has the wrong kind.
    gap_unfit: "The column chosen for \"{role}\" is gone or does not fit.",
    /// Too many values for a role.
    gap_many: "{role}: {count} different values are too many to tell apart. At most {limit} are shown.",
    /// A calendar over too long a time.
    gap_long: "From the first to the last day there are {count} days. A calendar shows at most {limit}.",
    /// Too few values for a role.
    gap_few: "{role}: this chart needs at least {limit} different values, there are {count}.",
    /// No row with a value.
    gap_empty: "No row of this column has a value.",
    /// Data that the chart refuses.
    gap_refused: "This chart cannot show these columns together.",
    /// How many rows the chart leaves out.
    builder_left_out: "Rows without a place or value, not shown: {count}.",
    /// How much the second value is above the first.
    difference: "Difference",
    /// The summary of rows of two values.
    dumbbells_summary: "{count} rows with two values.",
    /// The summary of events.
    events_summary: "{count} events in {rows} rows from {from} to {to}.",
    /// The summary of points and functions; `x` and `y` name an axis with its ends.
    xy_summary: "{count} series: {names}. {x}. {y}.",
    /// The picture of single vectors.
    arrows: "Arrows",
    /// The picture of lines that follow the vectors.
    streams: "Streamlines",
    /// How strong a vector is.
    strength: "Strength",
    /// Where a vector points, from the right against the clock.
    direction: "Direction",
    /// What the longest arrow stands for.
    longest_arrow: "Longest arrow: {value}",
    /// What the widest line stands for.
    widest_line: "Widest line: {value}",
    /// The summary of vectors.
    flow_summary: "{columns} by {rows} vectors, the strongest {strongest}.",
    /// A slice of a circle.
    slice: "Slice",
    /// A ring of slices.
    ring: "Ring",
    /// The share of a slice in its ring.
    of_ring: "Of the ring",
    /// The slice for all that stand beside the circle.
    rest: "Others",
    /// The order of the rings; knows `{names}`.
    rings_outward: "From the inside: {names}",
    /// The summary of a circle; knows `{count}` and `{total}`.
    pie_summary: "{count} slices, {total} in total.",
    /// The summary of rings; knows `{rings}`, `{count}` and `{names}`.
    rings_summary: "{rings} rings with {count} slices, from the inside: {names}.",
    /// The summary of counted things.
    tally_summary: "{total} in {count} groups.",
    /// The summary of a Smith chart.
    smith_summary: "{series} series with {count} impedances against {reference} Ω.",
}
