//! `TalkMessages`: the texts of conversations between people.

use super::set::message_set;

message_set! {
    /// Every text of the conversations between people. `{name}` and the like stand for values.
    TalkMessages {
        /// Name of the list of messages.
        conversation: "Messages",
        /// A conversation without messages.
        empty: "No messages yet",
        /// What to do in an empty conversation.
        empty_detail: "Write the first one.",
        /// A time of day.
        time: "{hour}:{minute}",
        /// The day of `set_now`.
        today: "Today",
        /// The day before it.
        yesterday: "Yesterday",
        /// A day that is not close, with its time.
        day_time: "{day}, {time}",
        /// Line before the first message that the user has not read.
        unread: "New messages",
        /// Name of a message for a screen reader.
        message: "{name}, {time}",
        /// The words of a message were changed.
        edited: "Edited",
        /// The message is gone.
        deleted: "This message was deleted.",
        /// The message is longer than the limit.
        cut: "The rest of this message is not shown.",
        /// The message is on its way.
        sending: "Sending",
        /// The message is with the service.
        sent: "Sent",
        /// Someone read the message.
        read: "Read",
        /// The message could not be sent.
        failed: "Not sent: {reason}",
        /// Sends a message again.
        retry: "Try again",
        /// Gives up a message that could not be sent.
        discard: "Discard",
        /// Older messages are on their way.
        older_loading: "Loading older messages",
        /// Older messages wait.
        older: "Load older messages",
        /// Older messages did not come.
        older_failed: "Older messages could not be loaded: {reason}",
        /// Goes to the newest message.
        newest: "Newest messages",
        /// Goes to the newest message; `{count}` came meanwhile.
        newest_count: "New messages: {count}",
        /// Name of a quote, a button that goes to its message.
        quote: "Quote from {name}",
        /// Button that opens a thread without answers.
        thread: "Answer in a thread",
        /// Button that opens a thread with answers.
        replies: "Answers: {count}",
        /// How many of them are new.
        replies_unread: "{count} new",
        /// When the last one was written.
        replies_last: "last {time}",
        /// Opens the menu of a message.
        actions: "More for the message from {name}",
        /// Answers with a quote.
        reply: "Reply",
        /// Opens the signs to choose from.
        react: "Add a reaction",
        /// Changes the words.
        edit: "Edit",
        /// Copies the words.
        copy: "Copy text",
        /// Said after copying.
        copied: "Copied",
        /// Deletes the message.
        delete: "Delete",
        /// Asks before it deletes.
        delete_ask: "Delete this message?",
        /// Does not delete.
        keep: "Keep",
        /// Shows who reacted and who has read.
        details: "Show who reacted and read",
        /// Hides it.
        details_close: "Hide the details",
        /// Name of the signs of a message.
        reactions: "Reactions",
        /// A sign, how often it was given and by whom.
        reaction: "{sign}, {count}: {names}",
        /// The user gave the sign too.
        reaction_own: "{sign}, {count}, also from you: {names}",
        /// Names, and how many more.
        and_more: "{names} and {count} more",
        /// Who has read up to here.
        read_by: "Read by {names}",
        /// One person is writing.
        typing: "{names} is typing",
        /// Several people are writing.
        typing_many: "{names} are typing",
        /// Many people are writing.
        typing_crowd: "Several people are typing",
        /// Name of the field for a message.
        write: "Message",
        /// Sends the message.
        send: "Send",
        /// Keeps the changed words.
        save: "Save",
        /// Lets the user choose a file.
        attach: "Attach file",
        /// The field is for an answer.
        replying: "Reply to {name}",
        /// The field is for changed words.
        editing: "Edit message",
        /// Ends either.
        cancel: "Cancel",
        /// The message is too long.
        too_long: "The message is too long by {count} characters.",
        /// What was pasted would stop the window, so the field has its text from before.
        refused: "This text cannot be shown here. Nothing was changed.",
        /// Files are not there yet.
        waiting: "The message can be sent when all files are ready.",
        /// Name of the list of people and things to mention.
        suggestions: "Suggestions",
        /// Goes back from a conversation or a thread.
        back: "Back",
        /// A reaction that the library has.
        sign_like: "Thumbs up",
        /// A reaction that the library has.
        sign_heart: "Heart",
        /// A reaction that the library has.
        sign_laugh: "Laugh",
        /// A reaction that the library has.
        sign_wow: "Surprised",
        /// A reaction that the library has.
        sign_sad: "Sad",
        /// A reaction that the library has.
        sign_done: "Done",
        /// Name of the list of channels and talks.
        talks: "Conversations",
        /// Name of the field that filters them.
        filter: "Find a conversation",
        /// No talk has the letters in the field.
        no_match: "No conversation found",
        /// The list is empty.
        no_talks: "No conversations yet",
        /// A talk with unread messages, for a screen reader.
        talk_unread: "{count} unread",
        /// Some of them name the user.
        talk_mentions: "{count} for you",
        /// The user hears nothing of it.
        talk_muted: "muted",
        /// A channel for some people only.
        talk_private: "private",
        /// The person is there.
        online: "online",
        /// The person is not there.
        offline: "offline",
        /// Name of the answers to a question.
        answers: "Answers: {count}",
        /// A question without answers.
        no_answers: "No answers yet",
        /// Order of the answers.
        order: "Order",
        /// The ones with the most votes first.
        order_votes: "Votes",
        /// The newest first.
        order_newest: "Newest",
        /// The oldest first.
        order_oldest: "Oldest",
        /// Votes for a question or an answer.
        vote_up: "Vote for it",
        /// Votes against it.
        vote_down: "Vote against it",
        /// How many votes it has.
        votes: "Votes: {count}",
        /// The answer that helped who asked.
        best: "Best answer",
        /// Marks an answer so.
        make_best: "Mark as best answer",
        /// Takes the mark away.
        not_best: "No longer the best answer",
        /// Name of the field for an answer.
        your_answer: "Your answer",
        /// Sends the answer.
        post_answer: "Post answer",
    }
}
