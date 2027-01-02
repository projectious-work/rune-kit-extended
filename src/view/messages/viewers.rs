//! The texts of the feature `viewers`: the file manager, the page view, the image editor, the
//! carousel, the comparison of two images and the tree of structured data.

use rune_kit::{Kit, KitExt};

/// Makes a table of texts: the description of each, its field and its English default.
macro_rules! texts {
    ($(#[$about:meta])* $name:ident { $($(#[$doc:meta])+ $field:ident: $text:literal,)+ }) => {
        $(#[$about])*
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
    /// The texts of the viewers, in English by default. The `Kit` carries them.
    ViewerMessages {
        /// The name of the search field of structured data.
        data_search: "Search names and values",
        /// The place among the matches.
        data_found: "{at} of {count}",
        /// A search without a match.
        data_none: "No match",
        /// The button that goes to the match before.
        data_previous: "Previous match",
        /// The button that goes to the next match.
        data_next: "Next match",
        /// The button that opens every list and object.
        data_open_all: "Expand all",
        /// The button that closes all but the first level.
        data_close_all: "Collapse all",
        /// The button that copies the current value.
        data_copy: "Copy value",
        /// The button that copies the path to the current value.
        data_copy_path: "Copy path",
        /// What is said when something was copied.
        data_copied: "Copied",
        /// The name of the whole document.
        data_whole: "Document",
        /// An object with its number of values.
        data_object: "Object, {count}",
        /// A list with its number of values.
        data_list: "List, {count}",
        /// The place of a value in a list.
        data_item: "Item {place}",
        /// The place of a page, for assistive technology.
        page_name: "Page {page} of {count}",
        /// The button that goes to the page before.
        page_previous: "Previous page",
        /// The button that goes to the next page.
        page_next: "Next page",
        /// The field for the page to go to.
        page_field: "Go to page",
        /// The number of pages after that field.
        page_count: "of {count}",
        /// The button that shows the pages smaller.
        page_smaller: "Zoom out",
        /// The button that shows the pages larger.
        page_larger: "Zoom in",
        /// The size of the pages.
        page_share: "{percent} %",
        /// The choice between the two buttons that follow.
        page_size: "Page size",
        /// The button that fits the pages to the width.
        page_fit_width: "Fit width",
        /// The button that shows a whole page.
        page_fit: "Fit page",
        /// The search field of a document.
        page_search: "Search the document",
        /// A search that the host still does.
        page_searching: "Searching…",
        /// The choice between the pages and their text.
        page_layout: "View",
        /// The pages as they look.
        page_layout_pages: "Pages",
        /// The text of the current page alone.
        page_layout_text: "Text",
        /// A page without text.
        page_no_text: "This page has no text.",
        /// The list of the named parts of a document.
        page_parts: "Parts of the document",
        /// The button that asks for a page again.
        page_again: "Try again",
        /// The button that takes the last edit back.
        image_undo: "Undo",
        /// The button that does it again.
        image_redo: "Redo",
        /// The button that turns the image to the left.
        image_left: "Turn left",
        /// The button that turns the image to the right.
        image_right: "Turn right",
        /// The button that changes left and right.
        image_mirror: "Mirror",
        /// The choice of the tools.
        image_tool: "Tool",
        /// The tool that chooses and moves marks.
        image_select: "Select",
        /// The tool that cuts the image.
        image_crop: "Crop",
        /// The tool to draw by hand, and its marks.
        image_pen: "Pen",
        /// The tool for arrows, and its marks.
        image_arrow: "Arrow",
        /// The tool for boxes, and its marks.
        image_rectangle: "Box",
        /// The tool for ellipses, and its marks.
        image_ellipse: "Ellipse",
        /// The tool that covers something for good, and its marks.
        image_cover: "Cover",
        /// The choice of the shape of the cut.
        image_shape: "Shape",
        /// A cut of any shape.
        image_free: "Free",
        /// The shape of the whole image.
        image_original: "Original",
        /// The choice of the color of a mark.
        image_color: "Color",
        /// The names of the colors, in the order of the tokens.
        image_red: "Red",
        /// The second color.
        image_orange: "Orange",
        /// The third color.
        image_blue: "Blue",
        /// The fourth color.
        image_black: "Black",
        /// The fifth color.
        image_white: "White",
        /// The choice of the width of a line.
        image_width: "Line",
        /// A thin line.
        image_thin: "Thin",
        /// A line of medium width.
        image_medium: "Medium",
        /// A thick line.
        image_thick: "Thick",
        /// The list of the marks.
        image_marks: "Marks",
        /// The name of one mark.
        image_mark: "{kind} {number}",
        /// The button that takes the chosen mark away.
        image_remove: "Remove mark",
        /// How to use a tool that draws.
        image_help_draw: "Drag on the image, or press Enter to add a mark in the middle.",
        /// How to use the tool that cuts.
        image_help_crop: "Drag an edge or a corner. Arrow keys move the frame, with Shift they change its size.",
        /// How to use the tool that chooses.
        image_help_select: "Choose a mark to move it. Arrow keys move it, with Shift they change its size.",
        /// Said when no further mark fits.
        image_full: "The image has {count} marks, and no more fit. Remove one to add another.",
        /// Said when a line drawn by hand cannot go on.
        image_long: "The line is as long as it can be. Start another one to go on.",
        /// The size of the new image.
        image_size: "{width} × {height}",
        /// The button that keeps the edits.
        image_save: "Save",
        /// The button that leaves the image as it was.
        image_cancel: "Cancel",
        /// The button that shows the image before.
        carousel_previous: "Previous image",
        /// The button that shows the next image.
        carousel_next: "Next image",
        /// The place among the images.
        carousel_place: "Image {at} of {count}",
        /// The name of the row of small images.
        carousel_strip: "All images",
        /// What kind of thing a carousel is, for assistive technology.
        carousel_role: "Image gallery",
        /// The name of the divider between two images.
        compare_divider: "Divider between {before} and {after}",
        /// Two images that cannot be laid over each other.
        compare_sizes: "The images have different shapes, so only parts of them can be compared.",
    }
}

texts! {
    /// The texts of the file manager, in English by default. The `Kit` carries them.
    FileManagerMessages {
        /// The name of the list of files.
        files: "Files",
        /// The button that makes a folder.
        new_folder: "New folder",
        /// The button that opens the chosen entry.
        open: "Open",
        /// The button that gives the chosen entry another name.
        rename: "Rename",
        /// The button that takes the chosen entries along to another folder.
        take: "Move",
        /// The button that moves them into the folder that shows.
        put: "Move here",
        /// The button that deletes the chosen entries.
        delete: "Delete",
        /// The button that leaves a question or a move.
        cancel: "Cancel",
        /// The name of the choice between rows and tiles.
        layout: "Layout",
        /// Entries as rows.
        layout_rows: "List",
        /// Entries as tiles.
        layout_tiles: "Tiles",
        /// The column of names, and the order by them.
        name: "Name",
        /// The column of sizes, and the order by them.
        size: "Size",
        /// The column of times, and the order by them.
        changed: "Changed",
        /// The order by a column, for assistive technology.
        order_by: "Order by {column}",
        /// An order that grows.
        ascending: "ascending",
        /// An order that falls.
        descending: "descending",
        /// The kind of an entry that holds others.
        folder: "Folder",
        /// An entry that the user may only look at.
        read_only: "Read only",
        /// A folder with nothing in it.
        empty: "This folder is empty",
        /// The button that asks for a folder again.
        again: "Try again",
        /// How many entries the folder has.
        count: "{count} items",
        /// How many of them are chosen.
        chosen: "{chosen} of {count} chosen",
        /// Entries that wait for a folder.
        waiting: "{count} waiting. Open the folder that they shall move to.",
        /// The host works on a change.
        changing: "Working…",
        /// The heading of the question for a new name.
        rename_title: "New name",
        /// The heading of the question before deleting one entry.
        delete_one: "Delete “{name}”?",
        /// The heading of the question before deleting several entries.
        delete_many: "Delete {count} items?",
        /// What deleting means.
        delete_detail: "Folders are deleted with all that they hold.",
        /// The button that keeps the typed name.
        save: "Save",
        /// The button that makes the folder.
        create: "Create",
        /// A name of blanks.
        fault_empty: "Enter a name.",
        /// A name with a sign that no name may have.
        fault_sign: "A name must not contain / or \\ or hidden signs.",
        /// A name that is too long.
        fault_long: "This name is too long.",
        /// A name that another entry has.
        fault_taken: "Another item here has this name.",
        /// Sizes below 1,000 bytes.
        bytes: "{count} B",
        /// Sizes in thousands of bytes.
        kilobytes: "{count} kB",
        /// Sizes in millions of bytes.
        megabytes: "{count} MB",
        /// Sizes in thousands of millions of bytes.
        gigabytes: "{count} GB",
    }
}

texts! {
    /// The texts for changing structured data in its tree, in English by default. The `Kit` carries
    /// them.
    JsonEditMessages {
        /// The name of a new entry of an object.
        new_name: "name",
        /// The entry of the menu that opens the field of a value.
        edit_value: "Edit value",
        /// The entry of the menu that opens the field of a name.
        edit_name: "Rename",
        /// The button that adds an entry.
        add: "Add entry",
        /// The entry of the menu that adds inside of a list or an object.
        add_inside: "Add inside",
        /// The entry of the menu that adds after an entry.
        add_below: "Add below",
        /// The entry of the menu that adds the same once more.
        duplicate: "Duplicate",
        /// The entry of the menu that opens the kinds of values.
        kind: "Type",
        /// The kind of a text.
        kind_text: "Text",
        /// The kind of a number.
        kind_number: "Number",
        /// The kind of true and false.
        kind_bool: "True or false",
        /// The kind of nothing.
        kind_null: "Null",
        /// The kind of an object.
        kind_object: "Object",
        /// The kind of a list.
        kind_list: "List",
        /// The entry of the menu that swaps with the entry above.
        move_up: "Move up",
        /// The entry of the menu that swaps with the entry below.
        move_down: "Move down",
        /// The entry of the menu that takes an entry out of its list or object.
        move_out: "Move out",
        /// The entry of the menu that takes an entry into the one above.
        move_in: "Move into the entry above",
        /// The button and the entry of the menu that take an entry away.
        remove: "Remove",
        /// The button that takes back the last change.
        undo: "Undo",
        /// The button that makes a change again that was taken back.
        redo: "Redo",
        /// The name of the menu of a row.
        menu: "Actions for {name}",
        /// The name of the field for a name.
        name_field: "Name",
        /// The name of the field for a value.
        value_field: "Value of {name}",
        /// The button of the dialog that takes the text.
        save: "Save",
        /// The button of the dialog that leaves everything as it was.
        cancel: "Cancel",
        /// Why the tree cannot be changed now.
        locked: "The text has a mistake. Correct it, then the tree can be changed again.",
        /// A number that is none.
        bad_number: "This is no number. Write it like 12, -0.5 or 1e6.",
        /// A name that another entry of the object has.
        name_taken: "Another entry has this name.",
        /// A change above the limits of the data.
        too_large: "The data would become too large.",
        /// A text that is too long for a field.
        only_source: "This text is too long to change here. Change it in the source text.",
        /// What is said after a change.
        changed: "Changed",
        /// What is said after a new entry.
        added: "Added",
        /// What is said after an entry went.
        removed: "Removed",
        /// What is said after an entry moved.
        moved: "Moved",
    }
}
