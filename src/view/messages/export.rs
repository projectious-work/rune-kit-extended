//! The texts of exporting and printing (`chart-export`, `print-view`).

use rune_kit::{Kit, KitExt};

/// Makes a type of texts from a table: the description of each text, its field and its English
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
    /// The texts of the export buttons, in English by default. The `Kit` carries them, so a host
    /// replaces them once with `Kit::with_ext`.
    ExportMessages {
        /// The name of the group of buttons.
        export: "Export",
        /// The name of a button; knows `{format}`.
        export_as: "Export as {format}",
        /// While a picture is made.
        exporting: "Making the picture…",
        /// The name of the format for the rows as text.
        csv: "CSV",
        /// The name of the format with tabs.
        tsv: "TSV",
        /// The name of the format for Excel.
        excel: "Excel",
        /// The name of the format for a picture.
        png: "PNG",
        /// The name of the format for a drawing.
        svg: "SVG",
        /// The name of the format for pages.
        pdf: "PDF",
        /// The title of the column with the node that a link of a flow comes from.
        link_from: "From",
        /// The title of the column with the node that a link of a flow goes to.
        link_to: "To",
        /// The title of the column that says what a row is.
        column_kind: "Kind",
        /// The title of the column with identities.
        column_id: "ID",
        /// The title of the column with names.
        column_name: "Name",
        /// The title of the column with a second line.
        column_detail: "Detail",
        /// The title of the column with the group.
        column_group: "Group",
        /// The title of the column with the item above in a tree.
        column_above: "Above",
        /// The title of the column with the state of a system.
        column_status: "Status",
        /// The title of the column with values.
        column_value: "Value",
        /// The title of the column with the degrees to the east.
        column_longitude: "Longitude",
        /// The title of the column with the degrees to the north.
        column_latitude: "Latitude",
        /// The title of the column with the first day or time.
        column_start: "Start",
        /// The title of the column with the last day or the time of the end.
        column_end: "End",
        /// The title of the column with the finished part.
        column_done: "Done (%)",
        /// The title of the column that says whether a task is a milestone.
        column_milestone: "Milestone",
        /// The title of the column with the tasks before a task.
        column_after: "After",
        /// The title of the column that says whether a task is critical.
        column_critical: "Critical",
        /// The title of the column with a person, a room or a machine.
        column_resource: "Resource",
        /// The title of the column with work.
        column_work: "Work (hours)",
        /// The title of the column with what can be worked.
        column_capacity: "Capacity (hours)",
        /// The title of the column with the number of days with too much work.
        column_over: "Over-allocated days",
        /// The title of the column with the scenario.
        column_scenario: "Scenario",
        /// The title of the column with the project.
        column_project: "Project",
        /// The title of the column with the number of tasks.
        column_tasks: "Tasks",
        /// The title of the column with the column of a board.
        column_board: "Column",
        /// The title of the column with the lane.
        column_lane: "Lane",
        /// The title of the column with who works on it.
        column_assignee: "Assignee",
        /// The title of the column with short words.
        column_labels: "Labels",
        /// The title of the column with when it is due.
        column_due: "Due",
        /// The title of the column with a note.
        column_note: "Note",
        /// The title of the column with the lines of a diagram as text.
        column_text: "Text",
        /// A row for a node.
        node: "Node",
        /// A row for a link.
        link: "Link",
        /// A row for a region of a map.
        region: "Region",
        /// A row for a place on a map.
        place: "Place",
        /// The name of the file of a network without a name of its own.
        file_network: "Network",
        /// The name of the file of a diagram without a title.
        file_diagram: "Diagram",
        /// The name of the file of an overview of systems.
        file_systems: "Systems",
        /// The name of the file of a tree.
        file_tree: "Tree",
        /// The name of the file of a flow of nodes.
        file_flow: "Flow",
        /// The name of the file of a plan.
        file_plan: "Plan",
        /// The name of the file with the work of the resources.
        file_utilization: "Utilization",
        /// The name of the file of a portfolio.
        file_portfolio: "Portfolio",
        /// The name of the file of a roadmap.
        file_roadmap: "Roadmap",
        /// The name of the file of a schedule.
        file_appointments: "Appointments",
        /// The name of the file of bookings.
        file_bookings: "Bookings",
        /// The name of the file of a board.
        file_board: "Board",
    }
}

#[cfg(feature = "print-view")]
texts! {
    /// The texts of the print view and of the pages, in English by default.
    PrintMessages {
        /// The name of the view.
        preview: "Print preview",
        /// The name of the choice of the paper.
        paper: "Paper",
        /// The name of the choice of how the paper lies.
        orientation: "Orientation",
        /// Paper that stands upright.
        portrait: "Portrait",
        /// Paper that lies across.
        landscape: "Landscape",
        /// The button that prints.
        print: "Print",
        /// The button that stops printing.
        cancel: "Cancel",
        /// While pages are drawn; knows `{number}` and `{count}`.
        printing: "Drawing page {number} of {count}…",
        /// The button to the page before.
        previous: "Previous page",
        /// The button to the next page.
        next: "Next page",
        /// The number of a page; knows `{number}` and `{count}`.
        page: "Page {number} of {count}",
        /// Said instead of the pages of a document that is too long.
        too_long: "The document is too long to print.",
        /// The title of the column with the tasks of a plan.
        task: "Task",
        /// The title of the column with the first days.
        start: "Start",
        /// The title of the column with the last days.
        end: "End",
        /// A cell of a table that holds yes.
        yes: "Yes",
        /// A cell of a table that holds no.
        no: "No",
    }
}
