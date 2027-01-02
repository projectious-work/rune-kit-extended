//! `Server`: runs the simulation and decides what happens in each step.

use std::collections::{BTreeMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;

use super::message::{Said, Ticks, ToClient, ToServer, Welcome};
use super::run::Run;
use super::{HISTORY, MAX_COMMANDS, MAX_LEAD, MAX_TURNS, MAX_WAITING, PER_STEP, PlayerId, Turn};
use crate::simulation::digest;
use crate::{Advance, Model, SimClock, SimError, Snapshot, Streams};

/// The most players of one server.
pub const MAX_PLAYERS: usize = 256;

/// What the server knows of a player.
#[derive(Clone, Debug)]
struct Seat<C> {
    waiting: VecDeque<Said<C>>,
    heard: u32,
    done: u32,
    confirmed: u64,
    /// The numbers of the first and of the last whole state for this player. No two of a server are the
    /// same, so that late messages from before the player left count for nothing.
    stay: u64,
    welcome: u64,
    /// Whether the player still has to confirm it.
    arriving: bool,
    /// When it was last sent.
    sent: Option<u64>,
    message: u32,
    /// The smallest since the last answer.
    margin: Option<i32>,
    last_margin: i32,
}

impl<C> Seat<C> {
    fn new(tick: u64, welcome: u64) -> Seat<C> {
        Seat {
            waiting: VecDeque::new(),
            heard: 0,
            done: 0,
            confirmed: tick,
            stay: welcome,
            welcome,
            arriving: true,
            sent: None,
            message: 0,
            margin: None,
            last_margin: 0,
        }
    }

    fn start_again(&mut self, welcomes: &mut u64) {
        *welcomes += 1;
        self.welcome = *welcomes;
        self.arriving = true;
    }
}

/// The steps that somebody may still have to hear of.
#[derive(Clone, Debug)]
struct Past<C> {
    tick: u64,
    turns: Vec<Turn<C>>,
}

/// Runs a [`Model`] for several players. What it computes counts.
#[derive(Clone, Debug)]
pub struct Server<M: Model, C> {
    run: Run<M>,
    clock: SimClock,
    seats: BTreeMap<PlayerId, Seat<C>>,
    /// Who came and went since the last step.
    news: Vec<Turn<C>>,
    /// How many whole states got a number.
    welcomes: u64,
    past: VecDeque<Past<C>>,
    latest: Arc<Snapshot<M::State>>,
    previous: Arc<Snapshot<M::State>>,
}

impl<C, M> Server<M, C>
where
    C: Clone,
    M: Model<Command = Turn<C>> + Clone,
{
    /// Starts a run of `model` with steps of `step`. Other than a
    /// [`Simulation`](crate::Simulation) it is not paused. All chance comes from `seed`.
    pub fn new(model: M, step: Duration, seed: u64) -> Result<Server<M, C>, SimError> {
        let mut clock = SimClock::new(step)?;
        clock.run();
        let run = Run {
            model,
            streams: Streams::new(seed),
            tick: 0,
            length: step,
        };
        let first = Arc::new(run.snapshot(digest(&run.model)));
        Ok(Server {
            run,
            clock,
            seats: BTreeMap::new(),
            news: Vec::new(),
            welcomes: 0,
            past: VecDeque::new(),
            latest: first.clone(),
            previous: first,
        })
    }

    /// Lets a player in, whom the host knows. The model hears of it with the next step. Somebody who
    /// lost the connection leaves and joins again.
    pub fn join(&mut self, player: PlayerId) -> Result<(), SimError> {
        if self.seats.contains_key(&player) {
            return Err(SimError::DuplicateId);
        }
        if self.seats.len() >= MAX_PLAYERS {
            return Err(SimError::LimitExceeded {
                what: "players",
                limit: MAX_PLAYERS as u64,
            });
        }
        self.welcomes += 1;
        let seat = Seat::new(self.run.tick, self.welcomes);
        self.seats.insert(player, seat);
        self.news.push(Turn::Joined(player));
        Ok(())
    }

    /// Takes a player out. What they sent and what is not done yet is dropped.
    pub fn leave(&mut self, player: PlayerId) -> Result<(), SimError> {
        self.seats.remove(&player).ok_or(SimError::UnknownId)?;
        self.news.push(Turn::Left(player));
        Ok(())
    }

    /// The players, in the order of their numbers.
    pub fn players(&self) -> impl Iterator<Item = PlayerId> {
        self.seats.keys().copied()
    }

    /// The step that a player confirmed last, to find out who is gone.
    pub fn confirmed(&self, player: PlayerId) -> Option<u64> {
        self.seats.get(&player).map(|seat| seat.confirmed)
    }

    /// The model.
    pub fn model(&self) -> &M {
        &self.run.model
    }

    /// The clock, to pause or to change the speed for everybody.
    pub fn clock_mut(&mut self) -> &mut SimClock {
        &mut self.clock
    }

    /// The state after the last step.
    pub fn latest(&self) -> &Arc<Snapshot<M::State>> {
        &self.latest
    }

    /// The state one step before.
    pub fn previous(&self) -> &Arc<Snapshot<M::State>> {
        &self.previous
    }

    /// Takes a message of a player. The host vouches for who sent it; nothing in it is trusted. On an
    /// error nothing of it counts, and the host may take the player out.
    pub fn receive(&mut self, player: PlayerId, message: ToServer<C>) -> Result<(), SimError> {
        let now = self.run.tick;
        let seat = self.seats.get_mut(&player).ok_or(SimError::UnknownId)?;
        if message.commands.len() > MAX_COMMANDS {
            return Err(SimError::LimitExceeded {
                what: "commands in a message",
                limit: MAX_COMMANDS as u64,
            });
        }
        if message.confirmed > now {
            return Err(SimError::InvalidMessage {
                reason: "it confirms a step that was not made",
            });
        }
        // From before the last whole state, or older than one that came already.
        if message.welcome != seat.welcome || message.number <= seat.message {
            return Ok(());
        }
        seat.message = message.number;
        seat.confirmed = seat.confirmed.max(message.confirmed);
        // A whole state is sent once a second at most, whatever a client asks for.
        if message.lost {
            seat.start_again(&mut self.welcomes);
        } else {
            seat.arriving = false;
        }
        let early = i128::from(message.tick) - i128::from(now);
        let early = i32::try_from(early).unwrap_or(if early < 0 { i32::MIN } else { i32::MAX });
        seat.margin = Some(seat.margin.map_or(early, |m| m.min(early)));
        for (at, said) in (0_u32..).zip(message.commands) {
            let Some(number) = message.first.checked_add(at) else {
                break;
            };
            if number <= seat.heard {
                continue;
            }
            if Some(number) != seat.heard.checked_add(1) || seat.waiting.len() >= MAX_WAITING {
                break;
            }
            seat.heard = number;
            let after = seat.waiting.back().map_or(now + 1, |last| last.tick);
            let latest = (now + MAX_LEAD).max(after);
            let tick = said.tick.clamp(after, latest);
            seat.waiting.push_back(Said { tick, ..said });
        }
        Ok(())
    }

    /// Counts `real` time and makes the steps that are due.
    pub fn advance(&mut self, real: Duration) -> Advance {
        let advance = self.clock.advance(real);
        for _ in 0..advance.steps {
            self.step();
        }
        advance
    }

    /// Makes one step at once.
    pub fn step(&mut self) {
        let tick = self.run.tick + 1;
        let mut turns = std::mem::take(&mut self.news);
        for (player, seat) in &mut self.seats {
            for _ in 0..PER_STEP {
                let Some(said) = seat.waiting.pop_front_if(|said| said.tick <= tick) else {
                    break;
                };
                seat.done += 1;
                turns.push(Turn::Does(*player, said.command));
            }
        }
        let digest = self.run.step(&turns);
        if self.past.len() >= HISTORY {
            self.past.pop_front();
        }
        self.past.push_back(Past { tick, turns });
        let next = Arc::new(self.run.snapshot(digest));
        self.previous = std::mem::replace(&mut self.latest, next);
    }

    /// What to send to a player now, such as 20 or 30 times a second. Each message repeats what the
    /// player has not confirmed, so none has to arrive.
    pub fn outgoing(&mut self, player: PlayerId) -> Option<ToClient<M, C>> {
        let now = self.run.tick;
        let seat = self.seats.get_mut(&player)?;
        let known = self
            .past
            .partition_point(|past| past.tick <= seat.confirmed);
        let missed = self.past.range(known..).map(|past| past.turns.len());
        // Who fell far behind gets the whole state, as that is less.
        let far =
            now - seat.confirmed > self.past.len() as u64 || missed.sum::<usize>() > MAX_TURNS;
        if far && !seat.arriving {
            seat.start_again(&mut self.welcomes);
        }
        if seat.arriving {
            let second = (1.0 / self.run.length.as_secs_f64()).ceil() as u64;
            if seat.sent.is_some_and(|sent| now - sent < second) {
                return None;
            }
            seat.sent = Some(now);
            return Some(ToClient::Welcome(Box::new(Welcome {
                number: seat.welcome,
                stay: seat.stay,
                tick: now,
                step_nanos: u64::try_from(self.run.length.as_nanos()).unwrap_or(u64::MAX),
                streams: self.run.streams.clone(),
                digest: self.latest.digest,
                heard: seat.heard,
                done: seat.done,
                model: self.run.model.clone(),
            })));
        }
        let after = seat.confirmed;
        let margin = seat.margin.take().unwrap_or(seat.last_margin);
        seat.last_margin = margin;
        let turns = self
            .past
            .range(known..)
            .flat_map(|past| past.turns.iter().map(|turn| (past.tick, turn.clone())))
            .collect();
        Some(ToClient::Ticks(Ticks {
            after,
            until: now,
            turns,
            digest: self.latest.digest,
            heard: seat.heard,
            done: seat.done,
            message: seat.message,
            margin,
        }))
    }
}
