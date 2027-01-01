//! The texts of moving projects in a portfolio (`portfolio-views`). The `Kit` carries them beside
//! [`Messages`](super::Messages), so a host replaces them the same way.

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// What a portfolio view says of moving its projects, beside the texts that it shares with the
    /// chart.
    PortfolioEditMessages {
        /// How to begin.
        choose: "Select a project to move it",
        /// The project where nothing moved yet; knows `{title}` and `{when}`.
        stays: "{title}: {when}",
        /// The project with its new time; knows `{title}`, `{when}` and `{days}`.
        later: "{title}: {when}, {days} later",
        /// The same for an earlier time.
        earlier: "{title}: {when}, {days} earlier",
        /// What the move does to its overloaded days; knows `{before}` and `{after}`.
        over: "overloaded days: {after}, before: {before}",
    }
}
