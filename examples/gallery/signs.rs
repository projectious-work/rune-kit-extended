//! The signs of the pages in the navigation: each says what its page shows.

use rune::Icon;

macro_rules! signs {
    ($($(#[$said:meta])* $name:ident $key:literal $path:literal)*) => {$(
        $(#[$said])*
        pub static $name: Icon = Icon {
            name: concat!("gallery-", $key),
            view: 16.0,
            body: concat!(
                r#"<path d=""#,
                $path,
                r#"" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#
            ),
        };
    )*};
}

signs! {
    /// A word with a line around it.
    CIRCLED "circled"
        "M2 3.5H14M2 12.5H14M5.5 8H10.5M8 5.4C11.6 5.4 13.2 6.5 13.2 8C13.2 9.5 11.6 10.6 8 10.6C4.4 10.6 2.8 9.5 2.8 8C2.8 6.5 4.4 5.4 8 5.4Z"
    /// A source text beside its page.
    SOURCE "source"
        "M5 4L1.8 8L5 12M8.5 2.5H14.2V13.5H8.5ZM10.5 5.5H12.2M10.5 8H12.2M10.5 10.5H12.2"
    /// Two who talk.
    TALK "talk"
        "M1.8 2.5H10.5V8.5H6L3.8 10.6V8.5H1.8ZM12.5 5.5H14.2V11.5H12.2V13.6L10 11.5H7"
    /// A question, spoken.
    QUESTION "question"
        "M2 2.2H14V11.4H7.5L4.5 14V11.4H2ZM6.3 5.4C6.3 4.5 7 4 8 4C9 4 9.7 4.6 9.7 5.4C9.7 6.6 8 6.6 8 7.7M8 9.4V9.5"
    /// A person.
    PERSON "person"
        "M8 8A2.7 2.7 0 1 0 8 2.6A2.7 2.7 0 1 0 8 8ZM3 13.5C3 11 5 9.8 8 9.8C11 9.8 13 11 13 13.5"
    /// A way that parts in two.
    BRANCHES "branches"
        "M2 8H6L9.5 4H13.5M6 8L9.5 12H13.5M11.8 2.3L13.5 4L11.8 5.7M11.8 10.3L13.5 12L11.8 13.7"
    /// Bars on their axes.
    ANALYSIS "analysis"
        "M2 2V14H14M5 11.5V8M8 11.5V4.5M11 11.5V6.5"
    /// A clipboard.
    CLIPBOARD "clipboard"
        "M5.5 3H3V14H13V3H10.5M5.5 1.8H10.5V4.2H5.5ZM5.5 7.5H10.5M5.5 10.5H9"
    /// A sheet with a chart.
    REPORT "report"
        "M3.5 1.8H9.5L12.5 4.8V14.2H3.5ZM6 11.5V9.5M8 11.5V7.5M10 11.5V8.8"
    /// A table.
    TABLE "table"
        "M2 3H14V13H2ZM2 6.3H14M2 9.6H14M6 3V13"
    /// A table whose rows come from elsewhere.
    TABLE_FAR "table-far"
        "M14 7V3H2V13H8M2 6.3H14M6 3V13M10 10.7L12 8.7L14 10.7M12 8.7V14"
    /// A table that turns its axes.
    PIVOT "pivot"
        "M2 3H14V13H2ZM2 6.3H14M6 3V13M11.5 8.3V10.6H8.5M9.8 9.3L8.5 10.6L9.8 11.9"
    /// A list to tick off.
    TASKS "tasks"
        "M2 4.2L3.2 5.4L5.4 3M2 10.7L3.2 11.9L5.4 9.5M8 4.2H14M8 10.7H14"
    /// A calculator.
    CALCULATOR "calculator"
        "M4 2H12V14H4ZM6 4.2H10V6.4H6ZM6.2 9H6.3M8 9H8.1M9.8 9H9.9M6.2 11.5H6.3M8 11.5H8.1M9.8 11.5H9.9"
    /// A form with its fields.
    FORM "form"
        "M3 2H13V14H3ZM5.5 4.5H8M5.5 6.3H10.5V8.5H5.5ZM5.5 11.3H8"
    /// Three sliders.
    SLIDERS "sliders"
        "M2 4H6M9 4H14M2 8H10M13 8H14M2 12H4M7 12H14M9 4A1.5 1.5 0 1 1 6 4A1.5 1.5 0 1 1 9 4ZM13 8A1.5 1.5 0 1 1 10 8A1.5 1.5 0 1 1 13 8ZM7 12A1.5 1.5 0 1 1 4 12A1.5 1.5 0 1 1 7 12Z"
    /// A pen.
    PEN "pen"
        "M3 13L3.6 10.2L10.8 3L13 5.2L5.8 12.4ZM9.3 4.5L11.5 6.7"
    /// Blocks one below the other, with a grip.
    BLOCKS "blocks"
        "M5.5 2H14V5H5.5ZM5.5 6.5H14V9.5H5.5ZM5.5 11H14V14H5.5ZM2 7H2.1M2 9H2.1M3.4 7H3.5M3.4 9H3.5"
    /// Words spoken about a text.
    SPEECH "speech"
        "M2 2.5H14V11H7.5L4.5 13.8V11H2ZM5 5.5H11M5 8H9"
    /// A letter.
    LETTER "letter"
        "M2 3.5H14V12.5H2ZM2.3 4L8 8.6L13.7 4"
    /// Two people side by side.
    TWO "two"
        "M5.5 7.6A2.2 2.2 0 1 0 5.5 3.2A2.2 2.2 0 1 0 5.5 7.6ZM1.5 13C1.5 10.6 3.2 9.4 5.5 9.4C7.8 9.4 9.5 10.6 9.5 13M10 3.4A2.2 2.2 0 1 1 10 7.4M11.3 9.6C13.3 9.9 14.5 11 14.5 13"
    /// Boxes with lines.
    DIAGRAM "diagram"
        "M6 2H10V5H6ZM2 11H6V14H2ZM10 11H14V14H10ZM8 5V8M4 11V8H12V11"
    /// Curly brackets.
    BRACES "braces"
        "M6 2.5C4 2.5 4.5 4 4.5 5.5C4.5 7 4 8 2.8 8C4 8 4.5 9 4.5 10.5C4.5 12 4 13.5 6 13.5M10 2.5C12 2.5 11.5 4 11.5 5.5C11.5 7 12 8 13.2 8C12 8 11.5 9 11.5 10.5C11.5 12 12 13.5 10 13.5"
    /// Two sheets.
    PAGES "pages"
        "M5 2H13V11H5ZM3 4.5V13.5H11"
    /// An open book.
    BOOK "book"
        "M8 4.2C6.5 3 4.3 2.8 2 3.2V12.4C4.3 12 6.5 12.2 8 13.4C9.5 12.2 11.7 12 14 12.4V3.2C11.7 2.8 9.5 3 8 4.2ZM8 4.2V13.4"
    /// A picture.
    PICTURE "picture"
        "M2 3H14V13H2ZM2 11L6 7.5L9 10L11 8.5L14 11M10.8 6H10.9"
    /// A frame to cut with.
    CROP "crop"
        "M4.5 1.5V11.5H14.5M1.5 4.5H11.5V14.5"
    /// A shape, a round one and a line between them.
    SKETCH "sketch"
        "M2 2.5H8V7H2ZM14 11.5A2.5 2.5 0 1 1 9 11.5A2.5 2.5 0 1 1 14 11.5ZM5 7C5 10 6 11.5 9 11.5"
    /// A note with a corner that is folded.
    STICKY "sticky"
        "M2.5 2.5H13.5V9.5L9.5 13.5H2.5ZM9.5 13.5V9.5H13.5"
    /// An arrow out of a box.
    EXPORT "export"
        "M8 9.5V2M5.3 4.6L8 2L10.7 4.6M3 8.5V13.5H13V8.5"
    /// A printer.
    PRINTER "printer"
        "M4.5 6V2H11.5V6M4.5 11.5H2V6H14V11.5H11.5M4.5 9.5H11.5V14H4.5Z"
    /// Points with lines.
    GRAPH "graph"
        "M5 4A1.5 1.5 0 1 1 2 4A1.5 1.5 0 1 1 5 4ZM14 5.5A1.5 1.5 0 1 1 11 5.5A1.5 1.5 0 1 1 14 5.5ZM8.5 12A1.5 1.5 0 1 1 5.5 12A1.5 1.5 0 1 1 8.5 12ZM5 4.2L11 5.3M4.2 5.4L6.3 10.6M11.5 6.7L8.1 11"
    /// A tree of boxes.
    TREE "tree"
        "M6 2H10V5H6ZM1.5 11H5V14H1.5ZM6.3 11H9.7V14H6.3ZM11 11H14.5V14H11ZM8 5V11M3.2 11V8H12.8V11"
    /// Two servers.
    SERVERS "servers"
        "M2.5 2.5H13.5V7H2.5ZM2.5 9H13.5V13.5H2.5ZM5 4.7H5.1M5 11.2H5.1M8 4.7H11M8 11.2H11"
    /// Two boxes with a curve.
    NODES "nodes"
        "M1.5 3H6V7H1.5ZM10 9H14.5V13H10ZM6 5C9 5 7 11 10 11"
    /// Two states and the way between them.
    STATES "states"
        "M4.5 10.5A2.7 2.7 0 1 0 4.5 5.1A2.7 2.7 0 1 0 4.5 10.5ZM11.8 10A2.2 2.2 0 1 0 11.8 5.6A2.2 2.2 0 1 0 11.8 10ZM4.5 5C5.5 2 10 1.8 11.6 4.8M11.8 2.8L11.6 4.8L9.7 4.2"
    /// A rail with a way around.
    RAILS "rails"
        "M1.5 5H4.5M11.5 5H14.5M4.5 3H11.5V7H4.5ZM2.5 5C3.5 5 3 11.5 4.5 11.5H11.5C13 11.5 12.5 5 13.5 5"
    /// A middle with branches.
    MIND "mind"
        "M8 10.2A2.2 2.2 0 1 0 8 5.8A2.2 2.2 0 1 0 8 10.2ZM5.9 7.3C4 7 4.5 4 2 4M5.9 8.8C4 9 4.5 12 2 12M10.1 7.3C12 7 11.5 4 14 4M10.1 8.8C12 9 11.5 12 14 12"
    /// Two things and their relation.
    ENTITIES "entities"
        "M1.5 6H5V10H1.5ZM11 6H14.5V10H11ZM8 5.8L10 8L8 10.2L6 8ZM5 8H6M10 8H11"
    /// A resistor in its circuit.
    CIRCUIT "circuit"
        "M4.5 5H2V12H14V5H11.5M4.5 3.2H11.5V6.8H4.5ZM7 10.3V13.7M9 11V13"
    /// A triangle and a circle.
    FIGURES "figures"
        "M2 13H11.5L4.5 3.5ZM10.5 10A3.6 3.6 0 1 0 10.5 2.8A3.6 3.6 0 1 0 10.5 10Z"
    /// A flask.
    FLASK "flask"
        "M6.2 2V6.2L2.8 12.2C2.3 13.1 2.9 14 3.9 14H12.1C13.1 14 13.7 13.1 13.2 12.2L9.8 6.2V2M5 2H11M4.6 10H11.4"
    /// A clock signal above a value.
    TIMING "timing"
        "M1.5 7H4V3H7.5V7H11V3H14.5M1.5 9.5H7L9 13H14.5M1.5 13H7L9 9.5H14.5"
    /// A console.
    CONSOLE "console"
        "M2 3H14V13H2ZM4.3 6L6.3 8L4.3 10M8 10H11"
    /// A pulse.
    PULSE "pulse"
        "M1.5 8H4.5L6.3 3.5L9.3 12.5L11.3 8H14.5"
    /// A line without axes.
    SPARKLINE "sparkline"
        "M2 10L5 6.5L7.5 9L10.5 4L14 7"
    /// A line with axes.
    LINES "lines"
        "M2 2V14H14M4.5 10.5L7.3 7L9.5 9L13 4.5"
    /// A line that grows.
    LIVE "live"
        "M2 2V14H14M4 9L6 6.5L8 10L10 7.5M13 7.5H13.1"
    /// Two candles.
    CANDLES "candles"
        "M5 2V4M5 10V13M3.5 4H6.5V10H3.5ZM11 3V6M11 11.5V14M9.5 6H12.5V11.5H9.5Z"
    /// A histogram.
    HISTOGRAM "histogram"
        "M2 14H14M3 14V10H5.7V14M5.7 14V5H8.3V14M8.3 7H11V14M11 11H13.5V14"
    /// Steps down to zero.
    STEPS "steps"
        "M2 2V14H14M4 4H6.5V7H9.5V10H12.5V12"
    /// Bands that run together.
    FLOWS "flows"
        "M2 3.5C8 3.5 8 5 14 5M2 6.5C8 6.5 8 8 14 8M2 12.5C8 12.5 8 11 14 11"
    /// A gauge.
    GAUGE "gauge"
        "M2 12A6 6 0 0 1 14 12M8 12L11 7.5"
    /// A box plot.
    BOX_PLOT "box-plot"
        "M8 2V4.5M8 11V14M5 4.5H11V11H5ZM5 7.5H11M6 2H10M6 14H10"
    /// Points between axes.
    POINTS "points"
        "M2 2V14H14M5 10.5H5.1M7 7H7.1M9 9H9.1M11 4.5H11.1M12.5 7.5H12.6"
    /// Two rows, each with a hollow and a filled point.
    RANGE "range"
        "M4.5 5A1.5 1.5 0 1 1 1.5 5A1.5 1.5 0 1 1 4.5 5ZM4.5 5H11M12.4 5H12.6M7.5 11A1.5 1.5 0 1 1 4.5 11A1.5 1.5 0 1 1 7.5 11ZM7.5 11H13M14.4 11H14.6"
    /// A wave around two axes.
    CURVE "curve"
        "M2 8H14M8 2V14M2.5 11C4.5 14.5 6 12 8 8C10 4 11.5 1.5 13.5 5"
    /// Two pairs of lines and a wave between them.
    FEYNMAN "feynman"
        "M2 3L5 8L2 13M14 3L11 8L14 13M5 8Q6 5.8 7 8T9 8T11 8"
    /// The sign of a root over an x.
    FORMULA "formula"
        "M1.8 8.8L3.4 8L6 13.5L8.6 2.8H14.2M9.6 7.2L13.4 12M13.4 7.2L9.6 12"
    /// Lines that step in and out beside their numbers.
    PSEUDOCODE "pseudocode"
        "M2 3H2.1M2 6.4H2.1M2 9.7H2.1M2 13H2.1M5 3H12M7.5 6.4H14M7.5 9.7H12.5M5 13H9"
    /// Four corners and the arrows between them.
    SQUARE "square"
        "M4.5 3H11.5M9.8 1.5L11.5 3L9.8 4.5M4.5 13H11.5M9.8 11.5L11.5 13L9.8 14.5M3 5V11M13 5V11"
    /// Two wires with a gate and a controlled NOT.
    QUANTUM "quantum"
        "M1 4.5H2.5M7.5 4.5H15M1 11.5H15M2.5 2H7.5V7H2.5ZM11.5 4.5V14M11.5 14A2.5 2.5 0 1 0 11.5 9A2.5 2.5 0 1 0 11.5 14Z"
    /// Two nodes and a bent arrow between them.
    TIKZ "tikz"
        "M5.5 11.5A2 2 0 1 1 1.5 11.5A2 2 0 1 1 5.5 11.5ZM10.5 2.5H14.5V6.5H10.5ZM3.5 9.5C3.5 6 6 4.5 9 4.5M7.3 2.9L9 4.5L7.3 6.1"
    /// A statement beside its bar, with the square that ends a proof.
    THEOREM "theorem"
        "M2.5 2.5V13.5M5.5 3.5H13.5M5.5 6.8H13.5M5.5 10.1H8.5M10.5 10H13.5V13H10.5Z"
    /// A circle with directions.
    ROSE "rose"
        "M14 8A6 6 0 1 1 2 8A6 6 0 1 1 14 8ZM8 8L12.2 3.8M8 8L3.5 10.5"
    /// Bars and a plus.
    NEW_CHART "new-chart"
        "M2 14H11M3.5 14V9M6.5 14V5M9.5 14V11M12 2V7M9.5 4.5H14.5"
    /// A folded map.
    MAP "map"
        "M2 4L6 2.5L10 4L14 2.5V12L10 13.5L6 12L2 13.5ZM6 2.5V12M10 4V13.5"
    /// Bars from a line in the middle to both sides.
    BARS_TWO_WAYS "bars-two-ways"
        "M8 2V14M8 4H13.5M8 8H11.5M8 4H4.5M8 12H2.5M8 12H10M8 8H5.5"
    /// A circle with a part pulled out.
    PIE "pie"
        "M7 3.2A5.4 5.4 0 1 0 12.8 9H7ZM9.4 1.8A5.2 5.2 0 0 1 14.2 6.6H9.4Z"
    /// Bars from left to right.
    BARS "bars"
        "M2 2V14M2 3.2H10V5.7H2M2 6.8H14V9.3H2M2 10.4H7V12.9H2"
    /// An arrow upwards.
    TREND "trend"
        "M2 12L6 8L8.5 10.5L14 4M10.5 4H14V7.5"
    /// Bars one after the other.
    PLAN "plan"
        "M2 3H8V5.5H2ZM5 6.8H11V9.2H5ZM8 10.5H14V13H8Z"
    /// Two persons.
    PEOPLE "people"
        "M8 5A2 2 0 1 1 4 5A2 2 0 1 1 8 5ZM2 13C2 10 3.5 9 6 9C8.5 9 10 10 10 13M10.5 3.2A2 2 0 0 1 10.5 6.8M12 9.4C13.4 10 14 11.2 14 13"
    /// Columns of cards.
    BOARD "board"
        "M2 3H5V13H2ZM6.5 3H9.5V9H6.5ZM11 3H14V11H11Z"
    /// A step with two that follow.
    STEPS_AHEAD "steps-ahead"
        "M1.5 6H5V10H1.5ZM11 2.5H14.5V6.5H11ZM11 9.5H14.5V13.5H11ZM5 8H8M8 4.5V11.5M8 4.5H11M8 11.5H11"
    /// Bars below a line.
    LIMIT "limit"
        "M2 14H14M3 14V6.5H6V14M10 14V9H13V14M2 3.5H14"
    /// A door.
    DOOR "door"
        "M4 14V2.5H12V14M2 14H14M9.6 8.3H9.7"
    /// A field with a caret and a letter.
    FORMULA_FIELD "formula-field"
        "M1.8 3.5H14.2V12.5H1.8ZM4.6 5.8V10.2M7.6 6.3L11.4 9.7M11.4 6.3L7.6 9.7"
    /// A case.
    CASE "case"
        "M2 5H14V13H2ZM5.5 5V3H10.5V5M2 9H14"
    /// Two arrows.
    EXCHANGE "exchange"
        "M3 5.5H13M10.5 3L13 5.5L10.5 8M13 10.5H3M5.5 8L3 10.5L5.5 13"
    /// A shield with a tick.
    SHIELD "shield"
        "M8 1.8L13 3.5V8C13 11 10.8 13.2 8 14.2C5.2 13.2 3 11 3 8V3.5ZM5.8 8L7.4 9.6L10.4 6.4"
    /// A clock that runs back.
    HISTORY "history"
        "M3 3.5V6.5H6M3.2 6.5A5.3 5.3 0 1 1 2.8 9M8 5.5V8.3L10 9.5"
    /// A bar of commands above a sheet.
    RIBBON "ribbon"
        "M2 2.5H14V7H2ZM2 9.5H14V13.5H2ZM4.5 4.75H6M8 4.75H11.5"
    /// A bell.
    BELL "bell"
        "M4 11V7.5A4 4 0 0 1 12 7.5V11L13 12.5H3L4 11M6.7 14H9.3"
    /// A pawn of chess.
    PAWN "pawn"
        "M8 7A2.4 2.4 0 1 0 8 2.2A2.4 2.4 0 1 0 8 7ZM5.5 7H10.5M6.8 7C6.8 9 6 10.4 4.8 11.4H11.2C10 10.4 9.2 9 9.2 7M3.8 11.4H12.2V13.8H3.8Z"
    /// Strings and frets with two fingers.
    FINGERS "fingers"
        "M3 3H13V14H3ZM8 3V14M3 6.7H13M3 10.3H13M9.2 8.5A1.2 1.2 0 1 1 6.8 8.5A1.2 1.2 0 1 1 9.2 8.5ZM14.2 4.9A1.2 1.2 0 1 1 11.8 4.9A1.2 1.2 0 1 1 14.2 4.9Z"
    /// A flag.
    FLAG "flag"
        "M4 14V2.5M4 3H12L10 6L12 9H4"
    /// Lines below each other with gaps.
    SEQUENCES "sequences"
        "M2 4H6M8.5 4H14M2 8H9M11.5 8H14M2 12H4M6.5 12H14"
    /// A chain that winds through a band.
    MEMBRANE "membrane"
        "M1.5 5.5H14.5M1.5 10.5H14.5M4 13.5V4A2 2 0 0 1 8 4V12A2 2 0 0 0 12 12V2.5"
    /// A tree that lies on its side.
    DESCENT "descent"
        "M1.5 9H5M5 5V13M5 13H14M5 5H9M9 2.5V7.5M9 2.5H14M9 7.5H14"
    /// A square and a circle with a child.
    FAMILY "family"
        "M2 2.5H6V6.5H2ZM10 4.5A2 2 0 1 0 14 4.5A2 2 0 1 0 10 4.5M6 4.5H10M8 4.5V9.5M6 9.5H10V13.5H6Z"
}
