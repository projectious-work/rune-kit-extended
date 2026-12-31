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
    /// A node that the selected one has a link to, with its name.
    linked_to: "to {name}", "zu {name}";
    /// A node that has a link to the selected one, with its name.
    linked_from: "from {name}", "von {name}";
    /// A node with links in both directions, with its name.
    linked_both: "to and from {name}", "zu und von {name}";
    /// The line above an empty list of links, with the name of the node.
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
    /// The button that takes the last step back.
    undo: "Undo", "Rückgängig";
    /// The button that makes an undone step again.
    redo: "Redo", "Wiederholen";
    /// The button that arranges the nodes.
    arrange: "Arrange", "Anordnen";
    /// The kinds of nodes that can be added.
    palette: "Add", "Hinzufügen";
    /// The button that adds a node of a kind.
    add_kind: "Add {kind}", "{kind} hinzufügen";
    /// The buttons for what is selected.
    selection: "Selection", "Auswahl";
    /// Several nodes and links that are selected.
    several: "{count} selected", "{count} ausgewählt";
    /// The button that adds a copy of the selected nodes.
    duplicate: "Duplicate", "Duplizieren";
    /// The button that removes what is selected.
    delete: "Delete", "Löschen";
    /// The buttons that move the selected nodes.
    move_nodes: "Move", "Verschieben";
    /// The button that moves them to the left.
    move_left: "Move left", "Nach links";
    /// The button that moves them to the right.
    move_right: "Move right", "Nach rechts";
    /// The button that moves them up.
    move_up: "Move up", "Nach oben";
    /// The button that moves them down.
    move_down: "Move down", "Nach unten";
    /// An input of a node and what it carries.
    input: "Input {port}", "Eingang {port}";
    /// An output of a node.
    output: "Output {port}", "Ausgang {port}";
    /// What a port carries.
    port_with: "{port}: {content}", "{port}: {content}";
    /// The button at a port that starts a link.
    link: "Link", "Verbinden";
    /// The button at a port that starts a link, with the name of the port.
    link_port: "Link {port}", "{port} verbinden";
    /// The choice of the other end of a link.
    link_with: "Link {port} of {name} with", "{port} von {name} verbinden mit";
    /// A port of another node.
    port_of: "{name}, {port}", "{name}, {port}";
    /// There is no port that a link could end at.
    no_target: "No port fits", "Kein Anschluss passt";
    /// The button that ends the choice.
    cancel: "Cancel", "Abbrechen";
    /// A port without a link.
    not_linked: "Not linked", "Nicht verbunden";
    /// A change was refused by the host.
    refused: "Not possible", "Nicht möglich";
    /// The last step was taken back.
    undone: "Undone", "Rückgängig gemacht";
    /// The step was made again.
    redone: "Done again", "Wiederholt";
    /// The buttons that change a drawing.
    edit: "Edit", "Bearbeiten";
    /// The button that gives another name.
    rename: "Rename", "Umbenennen";
    /// The field with the name.
    name: "Name", "Name";
    /// The field with the second line of an entry, such as a role.
    second_line: "Second line", "Zweite Zeile";
    /// The field with the group of a node.
    group: "Group", "Gruppe";
    /// The button that takes what was typed.
    done: "Done", "Fertig";
    /// The button that adds an entry at the top of a hierarchy.
    add_entry: "Add entry", "Eintrag hinzufügen";
    /// The button that adds an entry below the selected one.
    add_below: "Add below", "Darunter hinzufügen";
    /// The button that adds a node.
    add_node: "Add node", "Knoten hinzufügen";
    /// The button that adds a node with a link from the selected one.
    add_linked: "Add linked node", "Verbundenen Knoten hinzufügen";
    /// The button that adds a system.
    add_system: "Add system", "System hinzufügen";
    /// The button that adds a group of systems.
    add_group: "Add group", "Gruppe hinzufügen";
    /// The name of a new entry until the user gives one.
    new_entry: "New entry", "Neuer Eintrag";
    /// The name of a new node until the user gives one.
    new_node: "New node", "Neuer Knoten";
    /// The name of a new system until the user gives one.
    new_system: "New system", "Neues System";
    /// The name of a new group until the user gives one.
    new_group: "New group", "Neue Gruppe";
    /// The button that starts the choice of what to link with.
    link_to: "Link with…", "Verbinden mit…";
    /// The button that starts the choice of a link to remove.
    unlink: "Remove link…", "Verbindung lösen…";
    /// The button that starts the choice of the entry to move below.
    move_below: "Move below…", "Verschieben unter…";
    /// The button that starts the choice of the group to move into.
    move_into: "Move into…", "Verschieben in…";
    /// The button that moves an entry before the one before it.
    earlier: "Move forward", "Weiter nach vorn";
    /// The button that moves an entry behind the one after it.
    later: "Move back", "Weiter nach hinten";
    /// The choice of what to link something with.
    link_name_with: "Link {name} with", "{name} verbinden mit";
    /// The choice of the link that goes.
    unlink_name_from: "Remove the link of {name} with", "{name} lösen von";
    /// The choice of the entry that something moves below.
    move_name_below: "Move {name} below", "{name} verschieben unter";
    /// The choice of the group that something moves into.
    move_name_into: "Move {name} into", "{name} verschieben in";
    /// No entry above, or no group around.
    top_level: "Top level", "Oberste Ebene";
    /// There is nothing that fits a choice.
    nothing_fits: "Nothing fits", "Nichts passt";
    /// Where a dragged entry goes: below another one.
    goes_below: "Below {name}", "Unter {name}";
    /// Where a dragged entry goes: before another one.
    goes_before: "Before {name}", "Vor {name}";
    /// Where a dragged entry goes: after another one.
    goes_after: "After {name}", "Nach {name}";
    /// Where a dragged system goes: into a group.
    goes_into: "Into {name}", "In {name}";
    /// Something has another place now.
    moved: "{name} moved", "{name} verschoben";
    /// Something has another name now.
    renamed: "{name} renamed", "{name} umbenannt";
    /// Something was added.
    added: "{name} added", "{name} hinzugefügt";
    /// Something is gone.
    removed: "{name} deleted", "{name} gelöscht";
    /// Two parts have a link now.
    linked: "{from} linked with {to}", "{from} mit {to} verbunden";
    /// Two parts have no link any more.
    unlinked: "Link of {from} with {to} removed", "Verbindung von {from} mit {to} gelöst";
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
