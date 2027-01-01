//! `Client`: the copy of one player, a little ahead of the server.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use super::message::{Said, Ticks, ToClient, ToServer, Welcome};
use super::run::Run;
use super::{MAX_COMMANDS, MAX_LEAD, MAX_WAITING, PER_STEP, PlayerId, Turn};
use crate::simulation::digest;
use crate::{Model, SimClock, SimError, Snapshot};

/// How many steps before its time a message should reach the server.
const MARGIN: i32 = 3;
/// From this many steps on, a client jumps instead of running faster or slower.
const JUMP: i32 = 10;
/// A later step than any run reaches, and far enough from the end of the numbers to count on.
const LAST_TICK: u64 = u64::MAX / 2;

/// A command of this player that the server has not carried out yet.
#[derive(Clone, Debug)]
struct Own<C> {
    number: u32,
    said: Said<C>,
    /// Whether it took part in the steps made ahead.
    used: bool,
}

impl<C> Own<C> {
    /// Lets it take part once more, from a step on. If it came too late for its own step, the server
    /// takes it as soon as it has it.
    fn take_again(&mut self, from: u64) {
        self.used = false;
        self.said.tick = self.said.tick.max(from);
    }
}

/// How a client is doing, for a display and for tests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// How many steps it is ahead of what the server confirmed.
    pub lead: u64,
    /// How often it had to make steps again and came to another state.
    pub corrections: u64,
    /// Whether it waits, because nothing came from the server for too long.
    pub waiting: bool,
    /// Whether its copy differs from the server's and it waits for the whole state. If this happens
    /// again and again, the model does not repeat to the bit.
    pub lost: bool,
    /// How many times it got the whole state.
    pub welcomes: u64,
}

/// What was shown, and what should have been: both after the same step. A view can glide from one to the
/// other.
#[derive(Clone, Debug)]
pub struct Correction<S> {
    /// What the client had made ahead.
    pub before: Arc<Snapshot<S>>,
    /// What it is after all.
    pub after: Arc<Snapshot<S>>,
}

#[derive(Clone, Debug)]
struct Live<M: Model, C> {
    welcome: u64,
    /// The state that the server confirmed.
    confirmed: Run<M>,
    /// The state that is shown.
    ahead: Run<M>,
    /// What took part in each step made ahead, the first after `confirmed`.
    guessed: VecDeque<Vec<Turn<C>>>,
    previous: Arc<Snapshot<M::State>>,
    latest: Arc<Snapshot<M::State>>,
    clock: SimClock,
    /// Steps to leave out, to get closer to the server.
    hold: u64,
    /// The margin counts again once a message after this one arrived.
    trust_after: u32,
}

/// The copy of one player. It shows their own commands at once.
#[derive(Clone, Debug)]
pub struct Client<M: Model, C> {
    player: PlayerId,
    live: Option<Live<M, C>>,
    own: VecDeque<Own<C>>,
    /// Which stay with the server the numbers of the commands belong to.
    stay: u64,
    /// The number of the last command.
    last: u32,
    /// How many commands the server heard.
    heard: u32,
    /// The number of the last message.
    sent: u32,
    status: Status,
    correction: Option<Correction<M::State>>,
}

impl<C, M> Client<M, C>
where
    C: Clone + PartialEq,
    M: Model<Command = Turn<C>> + Clone,
{
    /// A client that waits for the whole state from the server.
    pub fn new(player: PlayerId) -> Client<M, C> {
        Client {
            player,
            live: None,
            own: VecDeque::new(),
            stay: 0,
            last: 0,
            heard: 0,
            sent: 0,
            status: Status::default(),
            correction: None,
        }
    }

    /// The player.
    pub fn player(&self) -> PlayerId {
        self.player
    }

    /// Whether the whole state has come.
    pub fn is_ready(&self) -> bool {
        self.live.is_some()
    }

    /// The state to show, ahead of the server.
    pub fn latest(&self) -> Option<&Arc<Snapshot<M::State>>> {
        self.live.as_ref().map(|live| &live.latest)
    }

    /// The state one step before [`latest`](Self::latest).
    pub fn previous(&self) -> Option<&Arc<Snapshot<M::State>>> {
        self.live.as_ref().map(|live| &live.previous)
    }

    /// How far time is between the last step and the next, from 0 up to 1.
    pub fn blend(&self) -> f64 {
        self.live.as_ref().map_or(0.0, |live| live.clock.blend())
    }

    /// The model as the server confirmed it, and the number of its step. What decides over something
    /// final, such as the end of a game, is read here.
    pub fn confirmed(&self) -> Option<(u64, &M)> {
        let live = self.live.as_ref()?;
        Some((live.confirmed.tick, &live.confirmed.model))
    }

    /// How it is doing.
    pub fn status(&self) -> Status {
        self.status
    }

    /// The last correction that changed the state, once.
    pub fn take_correction(&mut self) -> Option<Correction<M::State>> {
        self.correction.take()
    }

    /// The player does something, in the next step. Commands say what begins and what ends, such as the
    /// press and the release of a key, so that others can go on with it in the meantime.
    pub fn send(&mut self, command: C) -> Result<(), SimError> {
        let live = self.live.as_ref().ok_or(SimError::NotJoined)?;
        if self.own.len() >= MAX_WAITING {
            return Err(SimError::LimitExceeded {
                what: "commands that wait for the server",
                limit: MAX_WAITING as u64,
            });
        }
        let Some(number) = self.last.checked_add(1) else {
            return Err(SimError::LimitExceeded {
                what: "commands of a player",
                limit: u64::from(u32::MAX),
            });
        };
        self.last = number;
        let tick = live.ahead.tick + 1;
        self.own.push_back(Own {
            number,
            said: Said { tick, command },
            used: false,
        });
        Ok(())
    }

    /// What to send to the server now, such as 30 times a second.
    pub fn outgoing(&mut self) -> Option<ToServer<C>> {
        let live = self.live.as_ref()?;
        self.sent = self.sent.wrapping_add(1);
        let heard = self.heard;
        let new = self.own.iter().filter(|own| own.number > heard);
        Some(ToServer {
            welcome: live.welcome,
            number: self.sent,
            confirmed: live.confirmed.tick,
            tick: live.ahead.tick,
            first: heard.saturating_add(1),
            commands: new.take(MAX_COMMANDS).map(|own| own.said.clone()).collect(),
            lost: self.status.lost,
        })
    }

    /// Takes a message of the server. Old ones and those that came twice do nothing.
    pub fn receive(&mut self, message: ToClient<M, C>) -> Result<(), SimError> {
        match message {
            ToClient::Welcome(welcome) => self.start(*welcome),
            ToClient::Ticks(ticks) => self.follow(ticks),
        }
    }

    fn start(&mut self, welcome: Welcome<M>) -> Result<(), SimError> {
        // The same number comes again until the server knows that it arrived.
        if self
            .live
            .as_ref()
            .is_some_and(|l| l.welcome >= welcome.number)
        {
            return Ok(());
        }
        let length = Duration::from_nanos(welcome.step_nanos);
        let mut clock = SimClock::new(length)?;
        clock.run();
        if welcome.tick > LAST_TICK {
            return Err(SimError::InvalidMessage {
                reason: "no run has that many steps",
            });
        }
        if digest(&welcome.model) != welcome.digest || welcome.done > welcome.heard {
            return Err(SimError::InvalidMessage {
                reason: "the state is not the one that the server sent",
            });
        }
        let confirmed = Run {
            model: welcome.model,
            streams: welcome.streams,
            tick: welcome.tick,
            length,
        };
        let first = Arc::new(confirmed.snapshot(welcome.digest));
        let target = self.live.as_ref().map_or(0, |live| live.ahead.tick);
        if self.stay != welcome.stay {
            // The server took the player out and in again, and dropped what was not done. Nobody knows
            // how much that was, and nothing may happen twice.
            self.own.clear();
            (self.stay, self.last) = (welcome.stay, 0);
        }
        self.heard = welcome.heard;
        self.last = self.last.max(welcome.heard);
        self.own.retain(|own| own.number > welcome.done);
        for own in &mut self.own {
            own.take_again(welcome.tick + 1);
        }
        self.live = Some(Live {
            welcome: welcome.number,
            ahead: confirmed.clone(),
            confirmed,
            guessed: VecDeque::new(),
            previous: first.clone(),
            latest: first,
            clock,
            hold: 0,
            trust_after: self.sent,
        });
        self.status.lost = false;
        self.status.welcomes += 1;
        // At first as far ahead as messages on a good line need; the margin tells the rest.
        let most = welcome.tick + MAX_LEAD;
        self.run_ahead(target.clamp(welcome.tick + MARGIN as u64, most));
        Ok(())
    }

    fn follow(&mut self, ticks: Ticks<C>) -> Result<(), SimError> {
        ticks.check()?;
        let Some(live) = &mut self.live else {
            return Ok(());
        };
        if ticks.after > live.confirmed.tick {
            // Meant for a later state, whose message has not arrived.
            return Ok(());
        }
        self.heard = self.heard.max(ticks.heard.min(self.last));
        if !self.status.lost && ticks.until > live.confirmed.tick {
            let mut turns = ticks.turns.into_iter().peekable();
            let mut as_guessed = true;
            let mut last = 0;
            while live.confirmed.tick < ticks.until {
                let tick = live.confirmed.tick + 1;
                let mut now = Vec::new();
                while let Some((at, turn)) = turns.next_if(|(at, _)| *at <= tick) {
                    if at == tick {
                        now.push(turn);
                    }
                }
                last = live.confirmed.step(&now);
                as_guessed &= live.guessed.pop_front().is_some_and(|guess| guess == now);
            }
            self.own.retain(|own| own.number > ticks.done);
            if last != ticks.digest {
                self.status.lost = true;
            }
            if !as_guessed {
                self.again();
            }
        }
        self.keep_pace(ticks.message, ticks.margin);
        self.count();
        Ok(())
    }

    /// Makes the steps ahead once more, from the confirmed state.
    fn again(&mut self) {
        let Some(live) = &mut self.live else { return };
        let before = live.latest.clone();
        let target = live.ahead.tick;
        live.ahead = live.confirmed.clone();
        live.guessed.clear();
        let now = Arc::new(live.ahead.snapshot(digest(&live.ahead.model)));
        (live.previous, live.latest) = (now.clone(), now);
        let tick = live.confirmed.tick;
        for own in &mut self.own {
            own.take_again(tick + 1);
        }
        self.run_ahead(target);
        let Some(live) = &self.live else { return };
        if before.tick == live.latest.tick && before.digest != live.latest.digest {
            self.status.corrections += 1;
            let after = live.latest.clone();
            self.correction = Some(Correction { before, after });
        }
    }

    /// Goes a little faster or slower, so that messages reach the server shortly before their time.
    fn keep_pace(&mut self, message: u32, margin: i32) {
        let Some(live) = &mut self.live else { return };
        if live.hold > 0 || message <= live.trust_after {
            return;
        }
        let missing = MARGIN.saturating_sub(margin);
        if missing > JUMP {
            live.trust_after = self.sent;
            let most = live.confirmed.tick + MAX_LEAD;
            let target = (live.ahead.tick + u64::from(missing.unsigned_abs())).min(most);
            self.run_ahead(target);
        } else if missing < -JUMP {
            live.hold = u64::from(missing.unsigned_abs()).min(MAX_LEAD);
        } else {
            let speed = 1.0 + (f64::from(missing) * 0.01).clamp(-0.1, 0.1);
            let _ = live.clock.set_speed(speed);
        }
    }

    /// Counts `real` time and makes the steps that are due. Returns how many it made.
    pub fn advance(&mut self, real: Duration) -> u32 {
        let Some(live) = &mut self.live else { return 0 };
        let mut due = u64::from(live.clock.advance(real).steps);
        if live.hold > 0 {
            let left_out = live.hold.min(due);
            live.hold -= left_out;
            due -= left_out;
            if live.hold == 0 {
                live.trust_after = self.sent;
            }
        }
        let from = live.ahead.tick;
        let most = live.confirmed.tick + MAX_LEAD;
        let target = (from + due).min(most).max(from);
        self.status.waiting = from + due > most;
        self.run_ahead(target);
        u32::try_from(target - from).unwrap_or(u32::MAX)
    }

    /// Makes steps ahead up to `target`, with the own commands and nothing from others.
    fn run_ahead(&mut self, target: u64) {
        let Some(live) = &mut self.live else { return };
        while live.ahead.tick < target {
            let tick = live.ahead.tick + 1;
            let mut turns = Vec::new();
            let waiting = self.own.iter_mut().filter(|own| !own.used);
            for own in waiting
                .take(PER_STEP)
                .take_while(|own| own.said.tick <= tick)
            {
                own.used = true;
                turns.push(Turn::Does(self.player, own.said.command.clone()));
            }
            let digest = live.ahead.step(&turns);
            live.guessed.push_back(turns);
            if target - live.ahead.tick < 2 {
                let next = Arc::new(live.ahead.snapshot(digest));
                live.previous = std::mem::replace(&mut live.latest, next);
            }
        }
        self.count();
    }

    fn count(&mut self) {
        if let Some(live) = &self.live {
            self.status.lead = live.ahead.tick.saturating_sub(live.confirmed.tick);
        }
    }
}
