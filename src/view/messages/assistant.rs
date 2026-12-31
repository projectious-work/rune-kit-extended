//! `AssistantMessages`: the texts of the conversation with an AI service.

use super::set::message_set;

message_set! {
    /// Every text of the conversation. `{name}` stands for a value.
    AssistantMessages {
        /// Name of the list of messages.
        conversation: "Conversation",
        /// Who asks.
        you: "You",
        /// Who answers.
        assistant: "Assistant",
        /// An empty conversation.
        empty: "No messages yet",
        /// What to do in an empty conversation.
        empty_detail: "Ask a question to start.",
        /// Name of the field for a question.
        question: "Your question",
        /// Button that sends the question.
        send: "Send",
        /// Button that ends the running answer.
        stop: "Stop",
        /// Button that lets the user add files.
        attach: "Attach file",
        /// Name of the files that go with the question.
        files: "Attached files",
        /// Button that takes a file away again.
        remove_file: "Remove {name}",
        /// The question is longer than the limit; `{count}` letters too many.
        too_long: "The question is too long by {count} characters.",
        /// What was pasted would stop the window, so the field has its text from before.
        refused: "This text cannot be shown here. Nothing was changed.",
        /// An answer is on its way.
        answering: "Answering",
        /// An answer is there, without a word to show yet.
        waiting: "Waiting for the answer",
        /// The answer is whole.
        done: "Answer complete",
        /// The user ended the answer.
        stopped: "Answer stopped",
        /// The answer broke off; `{reason}`.
        failed: "The answer broke off: {reason}",
        /// The answer was longer than the limit or could not be drawn.
        cut: "The rest of the answer is not shown.",
        /// Copies the answer.
        copy: "Copy",
        /// Said after copying.
        copied: "Copied",
        /// Asks for the answer again.
        retry: "Try again",
        /// Goes to the end of the conversation.
        newest: "Newest message",
        /// What the assistant did; `{count}` steps.
        steps: "Steps: {count}",
        /// How many of the steps failed.
        steps_failed: "failed: {count}",
        /// The step runs.
        step_running: "Running",
        /// The step is done.
        step_done: "Done",
        /// The step failed.
        step_failed: "Failed",
        /// The user did not allow the step.
        step_rejected: "Rejected",
        /// The step was left out.
        step_skipped: "Skipped",
        /// What the answer is based on; `{count}` sources.
        sources: "Sources: {count}",
        /// Name of a source; `{number}` as the answer cites it, `{title}`.
        source: "Source {number}: {title}",
        /// Asks the host to open the source.
        open_source: "Open source",
        /// Hides the passage of the source.
        close_source: "Close",
        /// The source has no passage to show.
        no_passage: "No passage of this source is available here.",
    }
}
