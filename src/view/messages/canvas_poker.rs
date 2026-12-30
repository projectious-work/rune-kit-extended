//! `CanvasPokerMessages`: the texts of planning poker beside a canvas.

super::set::message_set! {
    /// Every text that planning poker on a canvas supplies, in English by default. The `Kit` carries it,
    /// as it does [`Messages`](super::Messages).
    CanvasPokerMessages {
        /// The name of the panel.
        title: "Planning poker",
        /// Above the title of what is estimated.
        subject: "What is estimated",
        /// Stands in the empty field for a title.
        subject_empty: "Title",
        /// Below that field.
        choose: "Or choose a note, a card or an entry of a list on the canvas.",
        /// Above the title of an element of the canvas.
        from_canvas: "Chosen on the canvas",
        /// Something without a title.
        untitled: "Without a title",
        /// The choice of the deck.
        cards: "Cards",
        /// The deck in which each number is the sum of the two before.
        set_fibonacci: "Fibonacci",
        /// The same with round numbers for large things.
        set_rounded: "Fibonacci, rounded",
        /// The deck with sizes of clothes.
        set_shirts: "T-shirt sizes",
        /// The deck in which each number is twice the one before.
        set_doubled: "Powers of two",
        /// A deck that the user types.
        set_own: "Own cards",
        /// The field for own cards.
        own: "Cards with spaces between them",
        /// Stands in that field.
        own_empty: "1 2 4 8",
        /// Below cards that cannot be used.
        own_wrong: "Write 2 to 30 short cards with spaces between them.",
        /// Begins a round.
        start: "Start round",
        /// The cards to choose from.
        hand: "Your card",
        /// The card of who cannot tell.
        unsure: "I cannot tell",
        /// The card of who needs a pause.
        pause: "I need a pause",
        /// Takes the choice back.
        take_back: "Take card back",
        /// The people at the round.
        people: "People",
        /// How many have chosen: `{count}` of `{all}`.
        progress: "{count} of {all} have chosen",
        /// All have chosen.
        everyone: "Everyone has chosen",
        /// Somebody who has chosen.
        ready: "Has chosen",
        /// Somebody who has not.
        choosing: "Still choosing",
        /// The user among the others: `{name}`.
        me: "{name} (you)",
        /// The user, if they have no name.
        you: "You",
        /// Somebody who is not there any more.
        left: "Someone who left",
        /// The rest of a long list: `{count}`.
        more: "and {count} more",
        /// Shows all cards.
        reveal: "Show cards",
        /// Ends a round.
        end: "End round",
        /// The outcome for numbers: `{value}`.
        median: "Median {value}",
        /// The outcome for cards without numbers: `{value}`.
        middle: "Middle: {value}",
        /// The outcome if all are the same: `{value}`.
        agreed: "Everyone says {value}",
        /// The outcome without an estimate.
        no_estimate: "Nobody gave an estimate",
        /// Advice for estimates that differ.
        talk: "Those with the lowest and the highest card explain first.",
        /// The smallest estimate.
        lowest: "lowest",
        /// The largest estimate.
        highest: "highest",
        /// One card for a screen reader: `{card}`, `{count}` and `{names}`.
        counted: "Card {card}, chosen by {count}: {names}",
        /// Those without a card: `{names}`.
        without: "No card: {names}",
        /// What the group agrees on. A new field of a list gets this name, too.
        estimate: "Estimate",
        /// The tag on a note or a card: `{value}`.
        tag: "Estimate: {value}",
        /// Agrees on `{value}`.
        take: "Agree on {value}",
        /// Agrees on `{value}` and puts it on the canvas.
        put: "Agree on {value} and note it",
        /// The choice of the field for an estimate.
        field: "Field in the list",
        /// A new field: `{name}`.
        new_field: "New field: {name}",
        /// What was agreed on: `{value}`.
        taken: "Agreed: {value}",
        /// The estimate did not get on the canvas.
        not_put: "The estimate could not be noted on the canvas.",
        /// Begins another round for the same.
        again: "Estimate again",
        /// Goes on to something else.
        next: "Next round",
        /// Goes to what is estimated.
        show: "Show on the canvas",
        /// The rounds before: `{count}`.
        past: "Earlier rounds ({count})",
        /// A round without an estimate.
        no_agreement: "Open",
        /// Asks to a round: `{name}` and `{title}`.
        invite: "{name} asks for estimates: {title}",
        /// Opens the panel.
        join: "Join",
        /// Closes the question.
        decline: "Not now",
    }
}
