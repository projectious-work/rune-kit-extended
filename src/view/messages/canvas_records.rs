//! `CanvasRecordsMessages`: the texts of the lists on a canvas.

use rune_kit::{Kit, KitExt};

use crate::model::canvas::{
    FieldKind, Hue, Layout, RecordChoice, RecordField, RecordValue, Records,
};

/// Makes the type of texts, so that no field misses its English text.
macro_rules! english {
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
    };
}

english! {
    /// The texts of a list of records on a canvas, in English by default. The `Kit` carries it, as it
    /// does [`Messages`](super::Messages).
    CanvasRecordsMessages {
        /// How the records show: a line for each.
        table: "Table",
        /// How the records show: cards in columns.
        board: "Board",
        /// How the records show: bars on a time axis.
        timeline: "Timeline",
        /// The choice between the three.
        layouts: "Show as",
        /// The button that opens the settings of the view.
        view: "View",
        /// Stands for a title that is missing.
        untitled: "Untitled list",
        /// Stands for a name that is missing.
        unnamed: "Unnamed",
        /// How many records show; knows `{shown}` and `{count}`.
        shown: "{shown} of {count}",
        /// How a list is used, for those who do not see it; knows `{count}`.
        help: "{count} entries. Arrow keys go from entry to entry, Enter edits, Alt with an arrow key moves the entry, Alt with Enter puts it on the canvas, Delete removes it.",
        /// The button that adds a record.
        add: "New entry",
        /// The button that adds a field.
        add_field: "Add a field",
        /// The name of a new field.
        new_field: "New field",
        /// Said of a list without fields.
        empty: "This list has no fields yet.",
        /// The button that fills it.
        start: "Start with tasks",
        /// Said where no field can give the columns.
        no_columns: "Cards stand in the columns of a choice, a person or a check box.",
        /// Said where no field can give the time.
        no_days: "A timeline needs a field with a date.",
        /// The button that adds a state to such a list.
        add_state: "Add a status",
        /// The button that adds the days.
        add_days: "Add start and end",
        /// The heading of records without a value; knows `{field}`.
        without: "No {field}",
        /// The heading of records whose check is set; knows `{field}`.
        checked: "{field}: yes",
        /// The heading of records whose check is not set; knows `{field}`.
        unchecked: "{field}: no",
        /// Which field gives the columns.
        columns: "Columns",
        /// Which field gives the headings over the records.
        sections: "Sections",
        /// Which fields the records are ordered by.
        sort: "Sort by",
        /// Which fields are filtered.
        filter: "Filter by",
        /// The button that takes all filters away.
        clear: "Show all",
        /// Which field has the first day.
        start_field: "Start",
        /// Which field has the last day.
        end_field: "End",
        /// How much time shows.
        scale: "Time",
        /// A day has its own column.
        days: "Days",
        /// A week has its own column.
        weeks: "Weeks",
        /// A month has its own column.
        months: "Months",
        /// The choice of no field.
        none: "None",
        /// The field for a text to look for.
        contains: "Contains",
        /// The field for the least value.
        from: "From",
        /// The field for the greatest value.
        to: "To",
        /// The kind of a field.
        kind: "Kind",
        /// A field with a text.
        kind_text: "Text",
        /// A field with a number.
        kind_number: "Number",
        /// A field with a day.
        kind_date: "Date",
        /// A field with one of several values.
        kind_choice: "Choice",
        /// A field with a person.
        kind_person: "Person",
        /// A field with yes or no.
        kind_check: "Check box",
        /// A field with steps.
        kind_tasks: "Steps",
        /// How full a column with a limit is; knows `{count}` and `{limit}`.
        full: "{count} of {limit}",
        /// Said of a column that holds more than its limit; knows `{column}`, `{count}` and `{limit}`.
        over: "{column} is over its limit: {count} of {limit}",
        /// The most entries that a column should hold.
        limit: "At most",
        /// Stands for a limit that is missing.
        no_limit: "No limit",
        /// What has to be true before an entry stands in a column.
        rule: "Rule",
        /// Stands for a rule that is missing.
        no_rule: "What has to be true here",
        /// The heading of the limits and rules of the columns.
        column_rules: "Limits and rules",
        /// The button that shows all columns.
        all_columns: "All columns",
        /// Which field says how much work an entry is.
        estimate: "Estimate",
        /// The estimates of a column together; knows `{sum}`.
        sum: "Sum of the estimates: {sum}",
        /// How many steps are done; knows `{done}` and `{count}`.
        steps: "{done} of {count}",
        /// The button that adds a step.
        new_step: "New step",
        /// The button that ticks a step; knows `{name}`.
        tick: "Done: {name}",
        /// The button that takes an entry out of the list and makes it a card on the canvas.
        take_out: "Put on the canvas",
        /// Said after something became an entry of a list; knows `{name}` and `{list}`.
        landed: "{name} is now in {list}",
        /// Said after an entry became a card on the canvas; knows `{name}`.
        taken_out: "{name} is now a card on the canvas",
        /// The name of a field, a choice or a list.
        name: "Name",
        /// The values that a field offers.
        choices: "Choices",
        /// The field that adds a value.
        new_choice: "New choice",
        /// The button that changes the color of a value; knows `{name}`.
        color: "Next color for {name}",
        /// The button that moves something towards the start; knows `{name}`.
        earlier: "Move {name} forward",
        /// The button that moves something towards the end; knows `{name}`.
        later: "Move {name} back",
        /// The button that takes a value or a field away; knows `{name}`.
        remove: "Remove {name}",
        /// The button that takes a record away.
        remove_entry: "Delete",
        /// The button that copies a record.
        duplicate: "Duplicate",
        /// The button that empties a date.
        no_date: "No date",
        /// The button that closes what is open.
        close: "Close",
        /// Said after a card was moved; knows `{name}` and `{column}`.
        moved: "{name} is now in {column}",
        /// The days of a record; knows `{from}` and `{to}`.
        span: "{from} to {to}",
        /// Said of a record without days.
        undated: "No date yet. Drag across the line to set it.",
        /// The field of the first example list.
        task: "Task",
        /// The field with the state.
        status: "Status",
        /// The first state.
        open: "To do",
        /// The second state.
        doing: "In progress",
        /// The last state.
        done: "Done",
        /// The field with the person.
        person: "Person",
    }
}

impl KitExt for CanvasRecordsMessages {
    fn derive(_: &Kit) -> CanvasRecordsMessages {
        CanvasRecordsMessages::default()
    }
}

impl CanvasRecordsMessages {
    /// The field with the three usual states.
    pub(crate) fn states(&self) -> FieldKind {
        FieldKind::Choice(vec![
            RecordChoice::new("open", self.open.as_str(), Hue::Gray),
            RecordChoice::new("doing", self.doing.as_str(), Hue::Blue),
            RecordChoice::new("done", self.done.as_str(), Hue::Green),
        ])
    }

    /// A list of tasks to begin with: a name, a state, a person, a start and an end, and three empty
    /// tasks in the first state.
    pub fn starter(&self, title: &str, layout: Layout) -> Records {
        let fields = vec![
            RecordField::new("task", self.task.as_str(), FieldKind::Text),
            RecordField::new("status", self.status.as_str(), self.states()),
            RecordField::new("person", self.person.as_str(), FieldKind::Person),
            RecordField::new("start", self.start_field.as_str(), FieldKind::Date),
            RecordField::new("end", self.end_field.as_str(), FieldKind::Date),
        ];
        let state = fields[1].id.clone();
        let Ok(mut list) = Records::new(title, fields) else {
            return Records::default();
        };
        for number in 1..=3 {
            let Ok(record) = list.add(&format!("{} {number}", self.task), None) else {
                break;
            };
            let open = RecordValue::Choice(crate::model::base::Id::new("open"));
            let _ = list.set(&record, &state, Some(open));
        }
        list.layout = layout;
        list
    }
}
