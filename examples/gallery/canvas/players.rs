//! Three colleagues who play planning poker with the user on the page `canvas`. In an application they
//! sit at their own places, and a server carries what everyone does.

use rune_kit_extended::model::base::{Id, People, Person};
use rune_kit_extended::model::canvas::{Poker, PokerCard, PokerChange, PokerRound};
use rune_kit_extended::view::canvas::CanvasState;

/// The user.
const ME: &str = "you";

/// The colleagues, each with the game as they see it.
pub struct Players(Vec<(Id, Poker)>);

/// Everyone on the page.
pub fn people() -> People {
    let names = [
        (ME, "Alex"),
        ("ines", "Ines"),
        ("tom", "Tom"),
        ("mara", "Mara"),
    ];
    let all = names.map(|(id, name)| Person::new(Id::new(id), name));
    People::new(Id::new(ME), all.to_vec()).unwrap_or_default()
}

/// The card of a colleague: near the middle of the deck, and the next one in the next round.
fn card(round: &PokerRound, at: usize) -> Option<PokerCard> {
    let cards = round.deck().estimates();
    let turn = usize::try_from(round.id().number).unwrap_or(0);
    let place = cards.len() / 2 + (turn * (at + 1)) % 3;
    cards.get(place.checked_sub(1)?).cloned()
}

impl Players {
    pub fn new() -> Players {
        let all = people();
        let others = all.others().map(|who| (who.id().clone(), Poker::new()));
        Players(others.collect())
    }

    /// Carries what the user did to the others, and what they do then to everyone.
    pub fn take(&mut self, change: PokerChange, state: &mut CanvasState) {
        let mut open = vec![(Id::new(ME), change)];
        while !open.is_empty() {
            let (from, change) = open.remove(0);
            for (at, (id, poker)) in self.0.iter_mut().enumerate() {
                if *id == from {
                    continue;
                }
                let answer = poker.apply(&change, &from, id).ok().flatten();
                // Two choose at once, the last one after the user.
                let now = match &change {
                    PokerChange::Began { .. } => at < 2,
                    PokerChange::Chose { ready, .. } => *ready && from == Id::new(ME),
                    _ => false,
                };
                let own = poker.round().filter(|_| now && poker.hand().is_none());
                let own = own.and_then(|round| card(round, at));
                let chose = own.and_then(|card| poker.choose(id, Some(card)));
                open.extend(answer.into_iter().chain(chose).map(|c| (id.clone(), c)));
            }
            if from != Id::new(ME) {
                let answer = state.apply_poker(&change, &from).ok().flatten();
                open.extend(answer.map(|answer| (Id::new(ME), answer)));
            }
        }
    }
}
