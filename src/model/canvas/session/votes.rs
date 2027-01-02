//! Votings: each person has some votes and gives them to elements of the canvas.

use std::collections::{BTreeMap, HashSet};

use super::Stamp;
use crate::model::base::{Id, ModelError, PEOPLE};

/// The most elements in one voting.
pub const VOTED: usize = 1_000;
/// The most votes of one person.
pub const VOTES: u32 = 99;

/// What a voting is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Voting {
    /// When it began, and by whom. It names the voting.
    pub stamp: Stamp,
    /// The elements that can get votes.
    pub elements: Vec<Id>,
    /// How many votes each person has.
    pub each: u32,
    /// Whether all see who votes for what.
    pub open: bool,
    /// The time at which it ends by itself, in milliseconds.
    pub end: Option<i64>,
}

/// All votes of one person.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ballot {
    /// How often the person has changed them.
    pub number: u64,
    /// How many votes each element got from them.
    pub votes: Vec<(Id, u32)>,
}

impl Ballot {
    /// How many votes an element got.
    pub fn of(&self, element: &Id) -> u32 {
        let found = self.votes.iter().find(|(id, _)| id == element);
        found.map_or(0, |(_, count)| *count)
    }

    /// How many votes were given.
    pub fn given(&self) -> u32 {
        self.votes
            .iter()
            .fold(0, |sum, (_, count)| sum.saturating_add(*count))
    }

    fn fits(&self, voting: &Voting, elements: &HashSet<&Id>) -> bool {
        let mut seen = HashSet::new();
        let good = |(id, count): &(Id, u32)| *count > 0 && elements.contains(id);
        self.votes.len() <= VOTES as usize
            && self.given() <= voting.each
            && self.votes.iter().all(good)
            && self.votes.iter().all(|(id, _)| seen.insert(id))
    }
}

impl Voting {
    fn known(&self) -> HashSet<&Id> {
        self.elements.iter().collect()
    }
}

/// A change of a voting.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VoteChange {
    /// It begins, and takes the place of the one before.
    Began(Voting),
    /// Someone changed their votes. It holds all of them.
    Cast {
        /// Which voting.
        voting: Stamp,
        /// The votes.
        ballot: Ballot,
    },
    /// The one who began it ends it. Only the votes that they had count.
    Ended {
        /// Which voting.
        voting: Stamp,
        /// The votes of each person.
        ballots: Vec<(Id, Ballot)>,
    },
}

/// An element with its votes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// The element.
    pub element: Id,
    /// All votes for it.
    pub votes: u32,
    /// Its place, from 1. Those with as many votes have the same.
    pub rank: usize,
    /// Who voted for it how often, in the order of their identities.
    pub voters: Vec<(Id, u32)>,
}

/// The voting of now, or the last one, with its votes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Votes {
    voting: Option<Voting>,
    ballots: BTreeMap<Id, Ballot>,
    ended: bool,
    /// Votes for a voting that this person has not heard of yet, one for each person.
    early: BTreeMap<Id, (Stamp, Ballot)>,
}

impl Votes {
    /// The voting of now, or the last one.
    pub fn voting(&self) -> Option<&Voting> {
        self.voting.as_ref()
    }

    /// Whether votes count at a time, which the host gives if it has one.
    pub fn is_open(&self, now: Option<i64>) -> bool {
        let end = self.voting.as_ref().map(|voting| voting.end);
        match (end, now) {
            (None, _) => false,
            (Some(Some(end)), Some(now)) => !self.ended && now < end,
            _ => !self.ended,
        }
    }

    /// Whether the one who began it has ended it.
    pub fn is_ended(&self) -> bool {
        self.ended
    }

    /// The votes of one person.
    pub fn ballot(&self, who: &Id) -> Option<&Ballot> {
        self.ballots.get(who)
    }

    /// Begins a voting.
    ///
    /// # Errors
    ///
    /// No elements, more than [`VOTED`], or a number of votes that is not from 1 to [`VOTES`].
    pub fn begin(
        &self,
        me: &Id,
        elements: Vec<Id>,
        each: u32,
        open: bool,
        end: Option<i64>,
    ) -> Result<VoteChange, ModelError> {
        let voting = Voting {
            stamp: Stamp::after(self.stamp(), me),
            elements,
            each,
            open,
            end,
        };
        if voting.elements.is_empty() || voting.each == 0 {
            return Err(ModelError::InvalidDomain);
        }
        if !within(&voting) {
            return Err(ModelError::LimitExceeded {
                limit: "canvas_votes",
            });
        }
        Ok(VoteChange::Began(voting))
    }

    /// Gives one vote more to an element, or one less. Votes for elements that are not `there` any more
    /// come back to the person. `None` if there is no vote to give or to take.
    pub fn cast(
        &self,
        me: &Id,
        element: &Id,
        more: bool,
        there: impl Fn(&Id) -> bool,
    ) -> Option<VoteChange> {
        let voting = self.voting.as_ref().filter(|_| !self.ended)?;
        let mut ballot = self.ballots.get(me).cloned().unwrap_or_default();
        ballot.number = ballot.number.checked_add(1)?;
        ballot.votes.retain(|(id, _)| there(id));
        let at = ballot.votes.iter().position(|(id, _)| id == element);
        match (at, more) {
            (Some(at), true) => ballot.votes[at].1 += 1,
            (None, true) => ballot.votes.push((element.clone(), 1)),
            (Some(at), false) if ballot.votes[at].1 > 1 => ballot.votes[at].1 -= 1,
            (Some(at), false) => {
                ballot.votes.remove(at);
            }
            (None, false) => return None,
        }
        ballot
            .fits(voting, &voting.known())
            .then(|| VoteChange::Cast {
                voting: voting.stamp.clone(),
                ballot,
            })
    }

    /// How many votes a person still has, those for elements that are not `there` any more among them.
    pub fn left(&self, who: &Id, there: impl Fn(&Id) -> bool) -> u32 {
        let each = self.voting.as_ref().map_or(0, |voting| voting.each);
        let given = self.ballots.get(who).map_or(0, |ballot| {
            let there = ballot.votes.iter().filter(|(id, _)| there(id));
            there.map(|(_, count)| count).sum()
        });
        each.saturating_sub(given)
    }

    /// Ends the voting, if this person began it.
    pub fn end(&self, me: &Id) -> Option<VoteChange> {
        let voting = self.voting.as_ref().filter(|_| !self.ended)?;
        let ballots = self.ballots.iter();
        (voting.stamp.by == *me).then(|| VoteChange::Ended {
            voting: voting.stamp.clone(),
            ballots: ballots.map(|(who, b)| (who.clone(), b.clone())).collect(),
        })
    }

    /// Each element with its votes, the most first, otherwise in the order of the voting.
    pub fn result(&self) -> Vec<Choice> {
        let elements = self.voting.iter().flat_map(|voting| &voting.elements);
        let mut all: Vec<Choice> = elements
            .map(|element| Choice {
                element: element.clone(),
                votes: 0,
                rank: 1,
                voters: Vec::new(),
            })
            .collect();
        let places: BTreeMap<Id, usize> =
            (all.iter().map(|c| c.element.clone())).zip(0..).collect();
        for (who, ballot) in &self.ballots {
            for (element, count) in &ballot.votes {
                if let Some(at) = places.get(element) {
                    all[*at].votes += count;
                    all[*at].voters.push((who.clone(), *count));
                }
            }
        }
        all.sort_by_key(|choice| std::cmp::Reverse(choice.votes));
        for at in 1..all.len() {
            all[at].rank = if all[at].votes == all[at - 1].votes {
                all[at - 1].rank
            } else {
                at + 1
            };
        }
        all
    }

    fn stamp(&self) -> Option<&Stamp> {
        self.voting.as_ref().map(|voting| &voting.stamp)
    }

    pub(super) fn apply(&mut self, change: &VoteChange, who: &Id, leap: u64) -> bool {
        match change {
            VoteChange::Began(voting) => {
                let known = voting.stamp.by == *who && voting.stamp.follows(self.stamp(), leap);
                if !known || !within(voting) {
                    return false;
                }
                self.ended = false;
                self.ballots.clear();
                let elements = voting.known();
                let early = std::mem::take(&mut self.early);
                for (who, (of, ballot)) in early {
                    if of == voting.stamp && ballot.fits(voting, &elements) {
                        self.ballots.insert(who, ballot);
                    } else if of > voting.stamp {
                        self.early.insert(who, (of, ballot));
                    }
                }
                self.voting = Some(voting.clone());
                true
            }
            VoteChange::Cast { voting, ballot } => self.cast_by(voting, ballot, who, leap),
            VoteChange::Ended { voting, ballots } => {
                let Some(now) = &self.voting else {
                    return false;
                };
                let known = now.stamp == *voting && voting.by == *who && !self.ended;
                let elements = now.known();
                let fits =
                    ballots.len() <= PEOPLE && ballots.iter().all(|(_, b)| b.fits(now, &elements));
                if known && fits {
                    self.ballots = ballots.iter().cloned().collect();
                    self.ended = true;
                }
                known && fits
            }
        }
    }

    fn cast_by(&mut self, voting: &Stamp, ballot: &Ballot, who: &Id, leap: u64) -> bool {
        if ballot.votes.len() > VOTES as usize {
            return false;
        }
        if let Some(now) = &self.voting
            && now.stamp == *voting
        {
            let newer = self
                .ballots
                .get(who)
                .is_none_or(|old| old.number < ballot.number);
            let room = self.ballots.contains_key(who) || self.ballots.len() < PEOPLE;
            let takes = !self.ended && newer && room && ballot.fits(now, &now.known());
            if takes {
                self.ballots.insert(who.clone(), ballot.clone());
            }
            return takes;
        }
        // The one who began the next voting may be farther away than this voter.
        let later = |(of, old): &(Stamp, Ballot)| (voting, ballot.number) > (of, old.number);
        let known = self.early.get(who);
        if voting.follows(self.stamp(), leap)
            && known.is_none_or(later)
            && (known.is_some() || self.early.len() < PEOPLE)
        {
            let early = (voting.clone(), ballot.clone());
            self.early.insert(who.clone(), early);
        }
        false
    }

    pub(super) fn recap(&self) -> Vec<(Id, VoteChange)> {
        let Some(voting) = &self.voting else {
            return Vec::new();
        };
        let leader = &voting.stamp.by;
        let mut all = vec![(leader.clone(), VoteChange::Began(voting.clone()))];
        if self.ended {
            let ballots = self.ballots.iter();
            let ended = VoteChange::Ended {
                voting: voting.stamp.clone(),
                ballots: ballots.map(|(who, b)| (who.clone(), b.clone())).collect(),
            };
            all.push((leader.clone(), ended));
        } else {
            all.extend(self.ballots.iter().map(|(who, ballot)| {
                let cast = VoteChange::Cast {
                    voting: voting.stamp.clone(),
                    ballot: ballot.clone(),
                };
                (who.clone(), cast)
            }));
        }
        all
    }
}

fn within(voting: &Voting) -> bool {
    let distinct: HashSet<&Id> = voting.elements.iter().collect();
    (1..=VOTED).contains(&voting.elements.len())
        && distinct.len() == voting.elements.len()
        && (1..=VOTES).contains(&voting.each)
}
