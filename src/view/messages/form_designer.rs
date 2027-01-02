//! `FormDesignerMessages`: the texts of the designer for forms.

use super::set::message_set;

message_set! {
    /// The texts of the designer for forms (`form-designer`), in English by default. The `Kit` carries
    /// them, as it does [`Messages`](super::Messages).
    FormDesignerMessages {
        /// The name of the whole.
        name: "Form designer",
        /// The choice that shows the fields to arrange.
        design: "Design",
        /// The choice that shows the form as its users see it.
        preview: "Preview",
        /// The name of that choice.
        mode: "View",
        /// The name of the choice of the width of the preview.
        width: "Width of the preview",
        /// The preview as wide as there is room.
        width_full: "Full width",
        /// The preview as wide as a phone.
        width_phone: "Phone",
        /// The list of the kinds of field to add.
        palette: "Add a field",
        /// How fields are added.
        palette_hint: "Press a kind to add it, or drag it into the form.",
        /// A kind of field.
        kind_text: "Short text",
        /// A kind of field.
        kind_lines: "Long text",
        /// A kind of field.
        kind_email: "Email",
        /// A kind of field.
        kind_number: "Number",
        /// A kind of field.
        kind_date: "Date",
        /// A kind of field.
        kind_flag: "Yes or no",
        /// A kind of field whose options are all in view.
        kind_choice: "Choice",
        /// A kind of field whose options are in a list that opens.
        kind_list: "List",
        /// Fields that repeat.
        kind_group: "Repeated group",
        /// A kind of a newer release; knows `{kind}`.
        kind_other: "Unknown kind “{kind}”",
        /// A page without a title; knows `{place}`.
        page: "Page {place}",
        /// A section without a title; knows `{place}`.
        section: "Section {place}",
        /// A field or group without a name.
        unnamed: "No name",
        /// The button that adds a page.
        add_page: "Add page",
        /// The button that adds a section to a page; knows `{page}`.
        add_section: "Add section to {page}",
        /// What that button shows.
        add_section_short: "Add section",
        /// The name of a new option; knows `{place}`.
        option: "Option {place}",
        /// What a row of a new group is called.
        item: "Entry",
        /// Shown in an empty section or group.
        drop_here: "Drop a field here",
        /// Said of a field that needs an answer.
        required_mark: "Required",
        /// Said of a field or group that shows only sometimes.
        condition_mark: "Shown on a condition",
        /// How many answers a field has; knows `{count}`.
        answers_mark: "Answers: {count}",
        /// The button with what can be done with a part; knows `{label}`.
        more: "More for {label}",
        /// An entry of that menu.
        move_up: "Move up",
        /// An entry of that menu.
        move_down: "Move down",
        /// An entry of that menu, for a field with answers; knows `{group}`.
        move_into: "Move into {group}",
        /// An entry of that menu, for a field with answers.
        move_out: "Move out of the group",
        /// An entry of that menu.
        duplicate: "Duplicate",
        /// An entry of that menu, and the button that removes answered fields all the same.
        remove: "Remove",
        /// Said of each part: how it is moved and removed by keys.
        keys_hint: "Alt with an arrow key moves it, Delete removes it.",
        /// Said after something was added; knows `{label}`.
        added: "{label} added",
        /// Said after something was moved; knows `{label}`, `{place}` and `{inside}`.
        moved: "{label} is now {place} in {inside}",
        /// Said after something was removed; knows `{label}`.
        removed: "{label} removed",
        /// The title of the settings of what is chosen; knows `{label}`.
        settings: "Settings of {label}",
        /// The title of the settings while nothing is chosen.
        settings_form: "Settings of the form",
        /// A setting of the form, a page or a section.
        set_title: "Title",
        /// A setting of a field or group.
        set_label: "Name",
        /// A setting of a field.
        set_kind: "Kind",
        /// A setting of a field.
        set_help: "Help text",
        /// A setting of a field.
        set_required: "An answer is required",
        /// A setting of a field in a section with two columns.
        set_wide: "Takes the whole width",
        /// A setting of a section.
        set_columns: "Two columns where there is room",
        /// The fewest characters of a text.
        set_shortest: "Fewest characters",
        /// The most characters of a text.
        set_longest: "Most characters",
        /// The least number.
        set_least: "Smallest number",
        /// The greatest number.
        set_most: "Largest number",
        /// The first day.
        set_first: "First day",
        /// The last day.
        set_last: "Last day",
        /// The options of a field.
        set_options: "Options",
        /// What one of them is called, and the field for its name.
        set_option: "Option",
        /// The value that a field starts with.
        set_start: "Starting value",
        /// The same of a field for yes or no.
        set_start_flag: "Ticked at the start",
        /// What a row of a group is called.
        set_item: "Name of one entry",
        /// The fewest rows of a group.
        set_min: "Fewest entries",
        /// The most rows of a group.
        set_max: "Most entries",
        /// When a field or group is shown.
        set_condition: "Show only if",
        /// Shown where no field stands before this one.
        condition_first: "No field stands before this one, so there is nothing to ask for.",
        /// Shown when the numbers of rows do not fit.
        refused_rows: "Enter whole numbers from 0 to 500, the fewest first.",
        /// What is wrong with a part.
        fault_no_label: "A name is missing",
        /// What is wrong with a part.
        fault_no_options: "There are no options to choose from",
        /// What is wrong with a part.
        fault_empty_option: "An option has no name",
        /// What is wrong with a part.
        fault_same_option: "Two options have the same name",
        /// What is wrong with a part.
        fault_limit: "A limit cannot be read and has no effect",
        /// What is wrong with a part.
        fault_crossed: "The limits leave no answer that is right",
        /// What is wrong with a part.
        fault_start: "The starting value does not fit the field",
        /// What is wrong with a part.
        fault_condition: "The condition is not complete or asks for a field that does not stand before this one",
        /// What is wrong with a part.
        fault_setting: "A setting is from a newer version. It is kept but has no effect here.",
        /// What is wrong with a part.
        fault_kind: "This version does not know the kind. The field is kept, but the form leaves it out.",
        /// What is wrong with a part.
        fault_empty_group: "The group has no fields",
        /// The question before a change that costs answers.
        harm_title: "This field already has answers",
        /// What a change does; knows `{label}` and `{count}`.
        harm_removed: "“{label}” has answers ({count}). Without the field they belong to nothing any more.",
        /// What a change does; knows `{label}` and `{count}`.
        harm_kind: "“{label}” has answers ({count}) that the new kind cannot read.",
        /// What a change does; knows `{label}`, `{count}` and `{options}`.
        harm_options: "“{label}” has answers ({count}). Some may name what goes: {options}.",
        /// What a change does; knows `{label}` and `{count}`.
        harm_regrouped: "“{label}” has answers ({count}). In or out of a group they are no longer found.",
        /// What a change does; knows `{label}` and `{count}`.
        harm_stricter: "“{label}” already has answers ({count}). They stay, even if they break the new rule.",
        /// Further fields of the same question; knows `{count}`.
        harm_more: "Further fields with answers: {count}",
        /// The button that makes the change all the same.
        harm_go_on: "Change anyway",
        /// The button that leaves everything as it was.
        harm_keep: "Keep as it is",
        /// Shown when something does not fit into the form any more.
        full: "The form cannot hold any more.",
        /// The choice of no option to start with.
        start_none: "None",
        /// Said after the preview was filled in and submitted.
        preview_done: "The form is complete. The preview sends nothing.",
        /// Shown in the preview of a form without fields.
        preview_empty: "The form has no fields yet",
    }
}
