//! `MailMessages`: the texts of the mailbox.

use super::set::message_set;

message_set! {
    /// The texts of the feature `mailbox`, in English by default. A host replaces them with
    /// `Kit::with_ext`.
    MailMessages {
        /// The name of the list.
        messages: "Messages",
        /// The box that selects every message.
        select_all: "Select all messages",
        /// How many are selected; knows `{count}`.
        selected: "Selected: {count}",
        /// The button that selects none.
        select_none: "Clear the selection",
        /// The name of the actions for the selected messages.
        actions: "Actions for the selected messages",
        /// How many messages there are; knows `{count}`.
        count: "Messages: {count}",
        /// How many of them are not read; knows `{count}`.
        count_unread: "Unread: {count}",
        /// The day of today.
        today: "Today",
        /// The day before.
        yesterday: "Yesterday",
        /// A time of day; knows `{hour}` from 0 to 23 and `{minute}` with two digits.
        time: "{hour}:{minute}",
        /// Said of a message that was not read.
        unread: "unread",
        /// Said of a message with a flag.
        flagged: "flagged",
        /// Said of a message with files.
        attachments: "with attachments",
        /// Said of a thread; knows `{count}`.
        thread: "thread, messages: {count}",
        /// Shown for a message without a subject.
        no_subject: "No subject",
        /// Shown for a message without a sender.
        no_sender: "Unknown sender",
        /// The button that sets a flag.
        flag: "Flag",
        /// The button that takes it away.
        unflag: "Remove the flag",
        /// The button for a message that was read.
        mark_unread: "Mark as unread",
        /// The button for one that was not.
        mark_read: "Mark as read",
        /// Someone else reads the message; knows `{name}`.
        reading: "{name} is reading",
        /// Someone else writes an answer; knows `{name}`.
        answering: "{name} is answering",
        /// Shown in place of more labels or people; knows `{count}`.
        more: "+{count}",
        /// The labels for a screen reader; knows `{names}`.
        labels: "Labels: {names}",
        /// Shown while there are no messages.
        empty: "No messages",
        /// Shown beside the list until the user opens a message.
        nothing_open: "No message is open",
        /// What the user can do then.
        nothing_open_detail: "Choose a message in the list to read it here.",
        /// The button that leads from a message to the list on a phone.
        back: "Back to the messages",
        /// The name of the place where a message is read.
        letter: "Message",
        /// The name of the actions for the open message.
        letter_actions: "Actions for this message",
        /// Before the sender.
        from: "From",
        /// Before those who get a message.
        to: "To",
        /// Before those who get a copy.
        cc: "Cc",
        /// Before those who get a copy that the others do not see.
        bcc: "Bcc",
        /// The button that shows every recipient; knows `{count}`.
        recipients_more: "Show all recipients: {count}",
        /// The button that shows the first ones only.
        recipients_less: "Show fewer recipients",
        /// A warning about a sender whose name is an address; knows `{address}`.
        misleading: "The name holds another address. This message comes from {address}.",
        /// Shown above a message with blocked pictures; knows `{count}`.
        pictures_blocked: "Blocked pictures from outside: {count}",
        /// Shown above a message with pictures in a place where the view has no room for them; knows
        /// `{count}`.
        pictures_hidden: "Pictures in tables and headings that do not show here: {count}",
        /// Why they are blocked.
        pictures_why: "Loading them can tell the sender that you read this message.",
        /// The button that loads them.
        pictures_load: "Load pictures",
        /// The button that loads them for every message of the sender; knows `{address}`.
        pictures_always: "Always load from {address}",
        /// Shown while a message is on its way.
        loading: "The message is loading",
        /// Shown when it could not be loaded.
        failed: "The message could not be loaded",
        /// The button that loads it again.
        retry: "Try again",
        /// Shown above a text that is too long.
        cut: "This message is too long to show. You see its beginning.",
        /// Shown for a message without a text.
        no_text: "This message has no text.",
        /// The name of a message that the user writes.
        draft: "Write a message",
        /// The field for the subject.
        subject: "Subject",
        /// The button that adds the field for copies.
        add_cc: "Add Cc",
        /// The button that adds the field for hidden copies.
        add_bcc: "Add Bcc",
        /// The button that takes a recipient away; knows `{name}`.
        remove_recipient: "Remove {name}",
        /// Said of an address that cannot be right; knows `{address}`.
        invalid: "“{address}” is not a mail address",
        /// Shown when a field holds as many as it can; knows `{max}`.
        too_many: "No more than {max} recipients fit here",
        /// The name of the list of suggested addresses.
        suggestions: "Suggested recipients",
        /// The button that shows the quoted text.
        quote_show: "Show the quoted text",
        /// The button that hides it.
        quote_hide: "Hide the quoted text",
        /// The button that leaves it out.
        quote_remove: "Leave out the quoted text",
        /// The button that sends.
        send: "Send",
        /// The same button while the subject is missing.
        send_anyway: "Send without a subject",
        /// The button that adds a file.
        attach: "Attach a file",
        /// The button that throws the draft away.
        discard: "Discard the draft",
        /// The draft is not saved yet.
        unsaved: "Not saved yet",
        /// The draft is being saved.
        saving: "Saving the draft",
        /// The draft is saved.
        saved: "Draft saved",
        /// The draft is saved; knows `{time}`.
        saved_at: "Draft saved at {time}",
        /// Saving failed; knows `{reason}`.
        save_failed: "The draft is not saved: {reason}",
        /// The message is on its way.
        sending: "Sending the message",
        /// Sending failed; knows `{reason}`.
        send_failed: "The message was not sent: {reason}",
        /// What keeps a message without recipients from being sent.
        needs_recipient: "Add a recipient first.",
        /// What keeps one with a wrong address from being sent.
        needs_addresses: "Correct the marked addresses first.",
        /// What keeps one from being sent whose files are not ready.
        needs_files: "Wait until every file is ready, or remove it.",
        /// Said when the subject is missing.
        needs_subject: "This message has no subject.",
    }
}
