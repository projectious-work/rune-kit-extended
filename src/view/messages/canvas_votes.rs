//! `CanvasVoteMessages`: the texts of the timer, of votings and of hidden notes on a canvas.

super::set::message_set! {
    /// Every text that the timer, votings and hidden notes on a canvas supply, in English by default. The
    /// `Kit` carries it, as it does [`Messages`](super::Messages).
    CanvasVoteMessages {
        /// The panel with all of it, and the button that opens it.
        session: "Session",
        /// The heading of the timer.
        timer: "Timer",
        /// Starts the timer with so many minutes: `{count}`.
        minutes: "{count} min",
        /// The name of that button.
        start_minutes: "Start the timer with {count} min",
        /// Pauses the timer.
        pause: "Pause",
        /// Lets it go on.
        go_on: "Continue",
        /// One minute more.
        more: "+1 min",
        /// The name of that button.
        more_name: "Add one minute",
        /// Puts the timer away.
        stop: "Stop",
        /// The time that is left: `{time}`.
        left: "{time} left",
        /// The timer is paused: `{time}`.
        paused: "Paused at {time}",
        /// The timer has ended.
        time_up: "Time is up",
        /// The heading of votings.
        voting: "Voting",
        /// What the voting is about, when elements are chosen: `{count}`.
        about_chosen: "Chosen elements: {count}",
        /// What it is about without a choice: `{count}`.
        about_notes: "All notes: {count}",
        /// There is nothing to vote on.
        about_nothing: "Choose elements or add notes to vote on them.",
        /// How many votes each person has.
        each: "Votes for each person",
        /// One less of them.
        fewer: "Fewer votes",
        /// One more of them.
        many: "More votes",
        /// How long the voting is.
        length: "Time limit in minutes",
        /// It has no end by time.
        endless: "None",
        /// Whether all see who votes for what.
        who: "Who votes for what",
        /// Nobody sees it.
        secret: "Secret",
        /// All see it.
        open: "Everyone sees it",
        /// Starts the voting.
        start: "Start voting",
        /// The voting has begun, with so many votes for each: `{count}`.
        began: "Voting has started. Votes for you: {count}",
        /// How many votes the user still has: `{left}` and `{count}`.
        votes_left: "{left} of {count} votes left",
        /// How many votes a person has given: `{given}` and `{count}`.
        given: "{given} of {count}",
        /// The people with their votes.
        people: "People",
        /// Gives a vote: `{name}`.
        vote: "Vote for {name}",
        /// Takes a vote back: `{name}`.
        unvote: "Take back a vote for {name}",
        /// The votes for an element while it is secret who gets which: `{name}` and `{own}`.
        own_votes: "{name}: your votes {own}",
        /// The votes for an element: `{name}`, `{count}` and `{own}`.
        all_votes: "{name}: votes {count}, yours {own}",
        /// Who voted for it how often: `{name}` and `{count}`.
        voter: "{name} ({count})",
        /// Ends the voting.
        end: "End voting",
        /// The voting goes on until this person ends it: `{name}`.
        ends_by: "{name} ends the voting",
        /// The voting is over.
        over: "Voting is over",
        /// The result.
        result: "Result",
        /// An element in the result: `{rank}`, `{name}` and `{count}`.
        place: "Place {rank}: {name}, votes {count}",
        /// Takes the result from the panel and the drawing, for this user only.
        close_result: "Close result",
        /// The heading of hidden writing.
        hidden: "Hidden writing",
        /// What it does.
        hidden_help: "Each person sees only their own new notes until all are shown.",
        /// Begins it.
        hide: "Write hidden",
        /// Shows all notes.
        show: "Show all notes",
        /// New notes are hidden now.
        now_hidden: "New notes are hidden from the others",
        /// All notes can be read again.
        now_shown: "All notes are shown",
        /// How many notes each has written: `{count}`.
        wrote: "Notes: {count}",
        /// The name for the user in a list of people.
        me: "You",
        /// Someone whom the host no longer names.
        someone: "Someone",
        /// An element without a text: what it is, and its place in the voting.
        numbered: "{kind} {count}",
    }
}
