//! The texts of the comments (`comments`).

use rune_kit::{Kit, KitExt};

use super::texts::texts;

texts! {
    /// The texts that the comments supply, in English by default. The `Kit` carries them, so a host
    /// replaces them once with `Kit::with_ext`.
    CommentMessages {
        /// The title of the comments.
        title: "Comments",
        /// The name of the choice of comments that show.
        filter: "Show",
        /// Conversations that go on.
        open: "Open",
        /// Conversations that are done.
        resolved: "Resolved",
        /// All conversations.
        all: "All",
        /// There is no open conversation.
        none_open: "No open comments",
        /// There is no conversation that is done.
        none_resolved: "No resolved comments",
        /// There is no conversation.
        none: "No comments yet",
        /// The field for a new comment, and the button that sends it.
        add: "Comment",
        /// The field for an answer, and the button that sends it.
        reply: "Reply",
        /// Closes a field without sending.
        cancel: "Cancel",
        /// Changes the text of a comment.
        edit: "Edit",
        /// Stores the changed text.
        save: "Save",
        /// Deletes a comment.
        delete: "Delete",
        /// Asks before a comment goes.
        delete_question: "Delete this comment?",
        /// Asks before the first comment goes and the answers with it.
        delete_all_question: "Delete the whole conversation?",
        /// Says that a conversation is done.
        resolve: "Resolve",
        /// Says that it goes on.
        reopen: "Reopen",
        /// Behind the time of a comment that was changed.
        edited: "edited",
        /// The words that a conversation is about are gone.
        lost: "The text of this comment is no longer in the document.",
        /// A text above the limit.
        too_long: "This comment is too long.",
        /// The host could not do it; `{reason}` comes from the host.
        failed: "Not done: {reason}",
        /// Takes away the reason why something was not done.
        dismiss: "Dismiss",
        /// The button with the number of comments of a record; `{count}` is the number.
        count: "Comments: {count}",
        /// The name of a conversation for assistive technology; `{name}` wrote the first comment.
        conversation: "Conversation started by {name}",
    }
}
