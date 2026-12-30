//! `CanvasNoteMessages`: the texts of notes and cards on a canvas.

super::set::message_set! {
    /// Every text that notes and cards on a canvas supply, in English by default. The `Kit` carries it,
    /// as it does [`Messages`](super::Messages).
    CanvasNoteMessages {
        /// The text of a note.
        note_text: "Text of the note",
        /// Stands in an empty note.
        note_empty: "Write a note",
        /// Who wrote a note.
        author: "Written by {name}",
        /// The title of a card.
        title: "Title",
        /// The text of a card.
        text: "Description",
        /// Who does it.
        person: "Person",
        /// When it is due.
        due: "Due date",
        /// Under a date that cannot be read; `{example}` is one that can.
        due_wrong: "Write the date like {example}",
        /// A day that is over while the card is not done: `{day}`.
        overdue: "{day}, overdue",
        /// How far it is.
        progress: "State",
        /// Not begun.
        open: "Open",
        /// Someone works on it.
        doing: "In progress",
        /// Something else must happen first.
        blocked: "Blocked",
        /// Finished.
        done: "Done",
        /// A step of a card.
        task: "Step",
        /// Adds a step.
        task_add: "Add step",
        /// Takes a step away: `{text}`.
        task_remove: "Remove step {text}",
        /// How many steps are done: `{done}` and `{count}`.
        tasks_done: "{done} of {count} steps done",
        /// The tags of a note or a card: `{names}`.
        tags: "Tags: {names}",
        /// A new tag.
        tag: "Tag",
        /// Adds a tag.
        tag_add: "Add tag",
        /// Takes a tag away: `{name}`.
        tag_remove: "Remove tag {name}",
        /// A thumb.
        agree: "Agree",
        /// A heart.
        love: "Love it",
        /// A bulb.
        idea: "Good idea",
        /// A question mark.
        question: "Not clear",
        /// A reaction with the number of those who gave it: `{sign}` and `{count}`.
        reaction: "{sign}: {count}",
    }
}
