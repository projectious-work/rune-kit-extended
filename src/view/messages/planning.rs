//! The texts of the details of a plan in the Gantt view (`gantt-view`, `gantt-editing`). The `Kit`
//! carries them beside [`Messages`](super::Messages), so a host replaces them the same way.

use rune_kit::{Kit, KitExt};

/// Makes a group of texts from a table: the description of each text, its field and its English
/// default stand together, so that none can be forgotten.
macro_rules! texts {
    ($(#[$about:meta])+ $name:ident { $($(#[$doc:meta])+ $field:ident: $text:literal,)+ }) => {
        $(#[$about])+
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl Default for $name {
            fn default() -> $name {
                $name {
                    $($field: $text.into(),)+
                }
            }
        }

        impl KitExt for $name {
            fn derive(_: &Kit) -> $name {
                $name::default()
            }
        }
    };
}

texts! {
    /// What the Gantt view says about the critical path.
    GanttDetailMessages {
        /// The switch that shows the critical path.
        critical: "Critical path",
        /// Why no critical path is shown, though the host asks for one.
        no_critical: "The critical path cannot be calculated for this plan",
        /// How many tasks are critical, as part of the summary of the view; knows `{count}`.
        critical_count: "critical: {count}",
    }
}
