//! The changes of a session as JSON texts. They come from others, so nothing in them is trusted.

use serde_json::{Map, Value, json};

use super::votes::{Ballot, VOTED, VOTES, VoteChange, Voting};
use super::{SessionChange, Stamp, TimerChange, TimerRun, VeilChange};
use crate::model::base::{Id, ModelError, PEOPLE};

/// The most bytes of one change.
const BYTES: usize = 4_000_000;
/// The most values in it, so that a small text cannot take much memory.
const VALUES: usize = 200_000;
/// The most bytes of an identity.
const NAME: usize = 500;
/// The most notes in one change.
const NOTES: usize = 20_000;

fn stamp(stamp: &Stamp) -> Value {
    json!([stamp.number, stamp.by.as_str()])
}

fn ids(ids: &[Id]) -> Value {
    ids.iter().map(Id::as_str).collect()
}

fn ballot(ballot: &Ballot) -> Value {
    let votes = ballot.votes.iter();
    let votes: Vec<Value> = votes
        .map(|(id, count)| json!([id.as_str(), count]))
        .collect();
    json!({ "number": ballot.number, "votes": votes })
}

pub(super) fn write(change: &SessionChange) -> String {
    let value = match change {
        SessionChange::Timer(TimerChange { stamp: at, run }) => {
            let (run, time) = match run {
                TimerRun::Off => ("off", None),
                TimerRun::Until(end) => ("until", Some(end)),
                TimerRun::Paused(left) => ("paused", Some(left)),
            };
            json!({ "kind": "timer", "stamp": stamp(at), "run": run, "time": time })
        }
        SessionChange::Vote(VoteChange::Began(voting)) => {
            let Voting {
                stamp: at,
                elements,
                each,
                open,
                end,
            } = voting;
            json!({
                "kind": "voting",
                "stamp": stamp(at),
                "elements": ids(elements),
                "each": each,
                "open": open,
                "end": end,
            })
        }
        SessionChange::Vote(VoteChange::Cast {
            voting,
            ballot: own,
        }) => {
            json!({ "kind": "votes", "voting": stamp(voting), "ballot": ballot(own) })
        }
        SessionChange::Vote(VoteChange::Ended { voting, ballots }) => {
            let ballots = ballots.iter();
            let ballots: Vec<Value> = ballots
                .map(|(who, own)| json!([who.as_str(), ballot(own)]))
                .collect();
            json!({ "kind": "voted", "voting": stamp(voting), "ballots": ballots })
        }
        SessionChange::Veil(VeilChange::Drawn { stamp: at, open }) => {
            json!({ "kind": "hidden", "stamp": stamp(at), "open": ids(open) })
        }
        SessionChange::Veil(VeilChange::Lifted { stamp: at }) => {
            json!({ "kind": "shown", "stamp": stamp(at) })
        }
        SessionChange::Veil(VeilChange::Wrote { veil, notes }) => {
            json!({ "kind": "wrote", "veil": stamp(veil), "notes": ids(notes) })
        }
    };
    value.to_string()
}

pub(super) fn read(text: &str) -> Result<SessionChange, ModelError> {
    let many = text
        .bytes()
        .filter(|byte| matches!(byte, b',' | b'[' | b'{'));
    if text.len() > BYTES || many.take(VALUES + 1).count() > VALUES {
        return Err(ModelError::LimitExceeded {
            limit: "canvas_session",
        });
    }
    let value: Value = serde_json::from_str(text).map_err(|_| ModelError::InvalidDomain)?;
    let value = value.as_object();
    value.and_then(change).ok_or(ModelError::InvalidDomain)
}

fn read_id(value: &Value) -> Option<Id> {
    let text = value.as_str()?;
    (!text.is_empty() && text.len() <= NAME).then(|| Id::new(text))
}

fn read_stamp(value: Option<&Value>) -> Option<Stamp> {
    let [number, by] = value?.as_array()?.as_slice() else {
        return None;
    };
    Some(Stamp {
        number: number.as_u64()?,
        by: read_id(by)?,
    })
}

fn list<T>(
    value: Option<&Value>,
    most: usize,
    read: impl Fn(&Value) -> Option<T>,
) -> Option<Vec<T>> {
    let all = value?.as_array().filter(|all| all.len() <= most)?;
    all.iter().map(read).collect()
}

fn read_ballot(value: &Value) -> Option<Ballot> {
    let value = value.as_object()?;
    let vote = |vote: &Value| {
        let [id, count] = vote.as_array()?.as_slice() else {
            return None;
        };
        let count = u32::try_from(count.as_u64()?).ok()?;
        Some((read_id(id)?, count))
    };
    Some(Ballot {
        number: value.get("number")?.as_u64()?,
        votes: list(value.get("votes"), VOTES as usize, vote)?,
    })
}

fn change(value: &Map<String, Value>) -> Option<SessionChange> {
    let at = |name: &str| read_stamp(value.get(name));
    let time = |name: &str| value.get(name)?.as_i64();
    Some(match value.get("kind")?.as_str()? {
        "timer" => SessionChange::Timer(TimerChange {
            stamp: at("stamp")?,
            run: match value.get("run")?.as_str()? {
                "off" => TimerRun::Off,
                "until" => TimerRun::Until(time("time")?),
                "paused" => TimerRun::Paused(time("time")?),
                _ => return None,
            },
        }),
        "voting" => SessionChange::Vote(VoteChange::Began(Voting {
            stamp: at("stamp")?,
            elements: list(value.get("elements"), VOTED, read_id)?,
            each: u32::try_from(value.get("each")?.as_u64()?).ok()?,
            open: value.get("open")?.as_bool()?,
            end: match value.get("end")? {
                Value::Null => None,
                end => Some(end.as_i64()?),
            },
        })),
        "votes" => SessionChange::Vote(VoteChange::Cast {
            voting: at("voting")?,
            ballot: read_ballot(value.get("ballot")?)?,
        }),
        "voted" => SessionChange::Vote(VoteChange::Ended {
            voting: at("voting")?,
            ballots: list(value.get("ballots"), PEOPLE, |own| {
                let [who, ballot] = own.as_array()?.as_slice() else {
                    return None;
                };
                Some((read_id(who)?, read_ballot(ballot)?))
            })?,
        }),
        "hidden" => SessionChange::Veil(VeilChange::Drawn {
            stamp: at("stamp")?,
            open: list(value.get("open"), NOTES, read_id)?,
        }),
        "shown" => SessionChange::Veil(VeilChange::Lifted {
            stamp: at("stamp")?,
        }),
        "wrote" => SessionChange::Veil(VeilChange::Wrote {
            veil: at("veil")?,
            notes: list(value.get("notes"), NOTES, read_id)?,
        }),
        _ => return None,
    })
}
