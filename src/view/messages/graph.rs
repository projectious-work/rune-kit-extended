//! The texts of large networks, tree diagrams, system topologies and the node editor.

use rune_kit::{Kit, KitExt};

/// Makes [`GraphMessages`] from a table with the English and the German text of each field.
macro_rules! texts {
    ($($(#[$doc:meta])+ $field:ident: $english:literal, $german:literal;)+) => {
        /// The texts of the feature `node-editor`, in English by default. The `Kit` carries them, so a
        /// host replaces them once with `Kit::with_ext` (`RKA-097`).
        #[derive(Clone, Debug, PartialEq)]
        pub struct GraphMessages {
            $($(#[$doc])+ pub $field: String,)+
        }

        impl GraphMessages {
            /// The English texts.
            pub fn english() -> GraphMessages {
                GraphMessages { $($field: $english.into(),)+ }
            }

            /// The German texts.
            pub fn german() -> GraphMessages {
                GraphMessages { $($field: $german.into(),)+ }
            }
        }
    };
}

texts! {
    /// The small map of the whole drawing.
    overview: "Overview map", "Übersichtskarte";
    /// The field that finds nodes by name.
    find: "Find by name", "Nach Namen suchen";
    /// The number of nodes and links of a network.
    network_counts: "{nodes} nodes, {links} links", "{nodes} Knoten, {links} Verbindungen";
    /// A search without a result.
    nothing_found: "Nothing found", "Nichts gefunden";
    /// The number of results of a search.
    found: "{count} found", "{count} gefunden";
    /// The names of the groups with their signs.
    groups: "Groups", "Gruppen";
    /// The nodes that show in the list where one is selected.
    linked_with: "Linked with {name}", "Verbunden mit {name}";
    /// A node that is linked with nothing.
    linked_with_nothing: "{name} is linked with nothing", "{name} ist mit nichts verbunden";
    /// A node of a group.
    in_group: "{name}, {group}", "{name}, {group}";
    /// The number of entries of a hierarchy.
    tree_counts: "{count} entries", "{count} Einträge";
    /// The button that shows everything of a hierarchy.
    tree_unfold: "Open all", "Alle öffnen";
    /// The button that shows only the top of a hierarchy.
    tree_fold: "Close all", "Alle schließen";
    /// The button that shows what is below an entry.
    tree_show: "Show {count} below {name}", "{count} unter {name} zeigen";
    /// The button that hides what is below an entry.
    tree_hide: "Hide what is below {name}", "Alles unter {name} ausblenden";
    /// An entry that shows what is below it.
    tree_opened: "{name}, open", "{name}, geöffnet";
    /// An entry that hides what is below it.
    tree_closed: "{name}, closed, {count} below", "{name}, geschlossen, {count} darunter";
    /// The state of a system that works.
    health_ok: "Working", "In Betrieb";
    /// The state of a system that nobody knows.
    health_unknown: "Unknown", "Unbekannt";
    /// The state of a system that works, but not well.
    health_warning: "Warning", "Warnung";
    /// The state of a system that does not work.
    health_failed: "Failed", "Ausgefallen";
    /// A system or connection with its state.
    with_state: "{name}, {state}", "{name}, {state}";
    /// The number of systems of one state.
    state_count: "{count} {state}", "{count} {state}";
    /// The systems of a closed group.
    system_count: "{count} systems", "{count} Systeme";
    /// The switch that hides what works.
    only_problems: "Only problems", "Nur Probleme";
    /// The number of systems and connections that do not work well.
    problems: "{count} problems", "{count} Probleme";
    /// Everything works.
    no_problems: "No problems", "Keine Probleme";
    /// A connection without a name of its own.
    connection: "{from} to {to}", "{from} zu {to}";
    /// A connection with its name.
    named_connection: "{from} to {to}, {name}", "{from} zu {to}, {name}";
    /// The connections of a system.
    connections_of: "Connections of {name}", "Verbindungen von {name}";
    /// A system without connections.
    no_connections: "{name} has no connections", "{name} hat keine Verbindungen";
}

impl Default for GraphMessages {
    fn default() -> GraphMessages {
        GraphMessages::english()
    }
}

impl KitExt for GraphMessages {
    fn derive(_: &Kit) -> GraphMessages {
        GraphMessages::default()
    }
}
