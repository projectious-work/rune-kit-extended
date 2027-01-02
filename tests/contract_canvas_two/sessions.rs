//! Timer, votes and hidden writing as values, `CNV-340` to `CNV-357`.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Ballot, Session, SessionChange, Stamp, TimerChange, TimerRun, VeilChange, VoteChange,
};

use crate::rig::id;

/// A minute of the clock that the host gives, in thousandths of a second as in `Instant`.
pub const MINUTE: i64 = 60_000;

type Signed = (Id, SessionChange);

/// Does something in this session and gives it as the host gets it for the others.
fn act(session: &mut Session, who: &str, change: SessionChange) -> Signed {
    assert!(session.apply(&change, &id(who)), "{change:?}");
    (id(who), change)
}

fn begin(session: &Session, who: &str, each: u32, open: bool, end: Option<i64>) -> SessionChange {
    let elements = vec![id("a"), id("b"), id("c")];
    let change = session.votes.begin(&id(who), elements, each, open, end);
    SessionChange::Vote(change.unwrap())
}

fn vote(session: &mut Session, who: &str, element: &str, more: bool) -> Option<Signed> {
    let change = session.votes.cast(&id(who), &id(element), more, |_| true)?;
    Some(act(session, who, SessionChange::Vote(change)))
}

/// Everything that can be asked of a session.
fn seen(s: &Session) -> String {
    let who = ["ada", "ben", "cleo"].map(id);
    let ballots = who.each_ref().map(|w| s.votes.ballot(w).cloned());
    let wrote = who.each_ref().map(|w| {
        let mut all: Vec<_> = s.veil.wrote(w).cloned().collect();
        all.sort();
        all
    });
    let veil = (s.veil.by(), s.veil.is_drawn(), wrote);
    let votes = (s.votes.voting(), s.votes.is_ended(), s.votes.result());
    format!("{:?} {votes:?} {ballots:?} {veil:?}", s.timer.run())
}

/// What three people did in a session; the changes of each stand in the order in which they made them.
fn session() -> (Session, [Vec<Signed>; 3]) {
    let mut own = Session::default();
    let mut ada = Vec::new();
    let mut ben = Vec::new();
    let mut cleo = Vec::new();
    let start = own.timer.start(&id("ada"), 0, 5 * MINUTE);
    ada.push(act(&mut own, "ada", SessionChange::Timer(start)));
    let change = begin(&own, "ada", 3, true, None);
    ada.push(act(&mut own, "ada", change));
    ben.extend(vote(&mut own, "ben", "a", true));
    ben.extend(vote(&mut own, "ben", "a", true));
    cleo.extend(vote(&mut own, "cleo", "b", true));
    let pause = own.timer.pause(&id("ben"), MINUTE).unwrap();
    ben.push(act(&mut own, "ben", SessionChange::Timer(pause)));
    let veil = own.veil.draw(&id("cleo"), [id("a")]).unwrap();
    cleo.push(act(&mut own, "cleo", SessionChange::Veil(veil)));
    let wrote = own.veil.write([id("new")]).unwrap();
    ben.push(act(&mut own, "ben", SessionChange::Veil(wrote)));
    (own, [ada, ben, cleo])
}

/// `CNV-340`: whoever took the same changes has the same session, in any order of the people.
#[test]
fn cnv340_any_order_of_people_gives_the_same_session() {
    let (own, parts) = session();
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let mut other = Session::default();
        for part in order {
            for (who, change) in &parts[part] {
                other.apply(change, who);
            }
        }
        assert_eq!(seen(&other), seen(&own), "{order:?}");
    }
}

/// `CNV-340`: a change that comes twice or too late has no effect.
#[test]
fn cnv340_a_late_or_second_change_has_no_effect() {
    let (mut own, parts) = session();
    let before = seen(&own);
    for (who, change) in parts.iter().flatten() {
        assert!(!own.apply(change, who), "{change:?}");
        assert_eq!(seen(&own), before);
    }
}

/// `CNV-341`: a change counts only from the person who made it.
#[test]
fn cnv341_a_change_comes_from_the_one_who_made_it() {
    let own = Session::default();
    let id_ada = id("ada");
    let changes = [
        SessionChange::Timer(own.timer.start(&id_ada, 0, MINUTE)),
        begin(&own, "ada", 3, true, None),
        SessionChange::Veil(own.veil.draw(&id_ada, []).unwrap()),
    ];
    for change in changes {
        let mut other = own.clone();
        assert!(!other.apply(&change, &id("ben")), "{change:?}");
        assert_eq!(seen(&other), seen(&own));
        assert!(other.apply(&change, &id_ada));
    }
}

/// `CNV-341`: at most 1,000 elements and 99 votes for each person in a voting.
#[test]
fn cnv341_a_voting_has_limits() {
    let own = Session::default();
    let elements = |n: usize| (0..n).map(|n| id(&format!("e{n}"))).collect::<Vec<_>>();
    let begin = |n, each| own.votes.begin(&id("ada"), elements(n), each, true, None);
    assert!(begin(1_000, 99).is_ok());
    assert!(begin(1_001, 99).is_err());
    assert!(begin(3, 100).is_err());
    assert!(begin(3, 0).is_err());
    let VoteChange::Began(mut voting) = begin(1_000, 99).unwrap() else {
        panic!("a voting begins");
    };
    let mut other = own.clone();
    voting.elements.push(id("more"));
    let change = SessionChange::Vote(VoteChange::Began(voting.clone()));
    assert!(!other.apply(&change, &id("ada")));
    voting.elements.pop();
    voting.each = 100;
    let change = SessionChange::Vote(VoteChange::Began(voting));
    assert!(!other.apply(&change, &id("ada")));
    assert!(other.votes.voting().is_none());
}

/// `CNV-341`: nobody gives more votes than they have, also not with a change made by hand.
#[test]
fn cnv341_a_ballot_over_the_limit_does_not_count() {
    let mut own = Session::default();
    let change = begin(&own, "ada", 3, true, None);
    act(&mut own, "ada", change);
    let voting = own.votes.voting().unwrap().stamp.clone();
    let ballot = |votes| Ballot {
        number: 1,
        votes: vec![(id("a"), votes)],
    };
    let cast = |votes| {
        SessionChange::Vote(VoteChange::Cast {
            voting: voting.clone(),
            ballot: ballot(votes),
        })
    };
    own.apply(&cast(4), &id("ben"));
    let given = own.votes.ballot(&id("ben")).map_or(0, Ballot::given);
    assert!(given <= 3, "{given}");
    let mut fresh = Session::default();
    fresh.apply(&begin(&fresh, "ada", 3, true, None), &id("ada"));
    assert!(fresh.apply(&cast(3), &id("ben")));
}

/// `CNV-341`: at most 500 people in a voting.
#[test]
fn cnv341_at_most_500_people_vote() {
    let mut own = Session::default();
    let change = begin(&own, "p0", 1, true, None);
    act(&mut own, "p0", change);
    for n in 0..500 {
        assert!(vote(&mut own, &format!("p{n}"), "a", true).is_some());
    }
    if let Some(change) = own.votes.cast(&id("more"), &id("a"), true, |_| true) {
        assert!(!own.apply(&SessionChange::Vote(change), &id("more")));
    }
    assert_eq!(own.votes.result()[0].votes, 500);
}

/// `CNV-341`: a timer runs at most 24 hours, which are 1,440 minutes.
#[test]
fn cnv341_a_timer_has_at_most_a_day() {
    let day = 1_440 * MINUTE;
    let mut own = Session::default();
    let change = own.timer.start(&id("ada"), 0, day);
    act(&mut own, "ada", SessionChange::Timer(change));
    assert_eq!(own.timer.left(0), Some(day));
    let change = SessionChange::Timer(TimerChange {
        stamp: Stamp {
            by: id("ada"),
            number: 2,
        },
        run: TimerRun::Paused(day + 1),
    });
    assert!(!own.apply(&change, &id("ada")));
    assert_eq!(own.timer.left(0), Some(day));
}

/// `CNV-341`: a veil knows at most 20,000 notes.
#[test]
fn cnv341_a_veil_knows_at_most_20000_notes() {
    let own = Session::default();
    let drawn = |count: u32| {
        SessionChange::Veil(VeilChange::Drawn {
            stamp: Stamp {
                by: id("ada"),
                number: 1,
            },
            open: (0..count).map(|n| id(&format!("n{n}"))).collect(),
        })
    };
    assert!(own.clone().apply(&drawn(20_000), &id("ada")));
    assert!(!own.clone().apply(&drawn(20_001), &id("ada")));
}

/// `CNV-341`: a number more than 2^32 ahead has no effect, so that later changes still count.
#[test]
fn cnv341_a_number_far_ahead_has_no_effect() {
    let far = |number: u64| {
        SessionChange::Timer(TimerChange {
            stamp: Stamp {
                by: id("ben"),
                number,
            },
            run: TimerRun::Paused(MINUTE),
        })
    };
    // Nothing is known yet, which is the number 0.
    let limit = 1_u64 << 32;
    let mut own = Session::default();
    assert!(!own.apply(&far(limit + 1), &id("ben")));
    assert!(!own.apply(&far(u64::MAX), &id("ben")));
    assert_eq!(own.timer.run(), TimerRun::Off);
    let start = own.timer.start(&id("ada"), 0, MINUTE);
    assert!(own.apply(&SessionChange::Timer(start), &id("ada")));
    assert!(Session::default().apply(&far(limit), &id("ben")));
}

/// `CNV-342`: a change comes back from its text, and a broken text is refused without being repeated.
#[test]
fn cnv342_changes_are_written_and_read() {
    let (_, parts) = session();
    for (_, change) in parts.iter().flatten() {
        let text = change.to_text();
        assert_eq!(SessionChange::from_text(&text).unwrap(), *change);
        assert!(SessionChange::from_text(&text[..text.len() / 2]).is_err());
    }
    let error = SessionChange::from_text("{\"secretword\": 1").unwrap_err();
    assert!(!format!("{error} {error:?}").contains("secretword"));
    let error = SessionChange::from_text("secretword").unwrap_err();
    assert!(!format!("{error} {error:?}").contains("secretword"));
}

/// `CNV-343`: who joins gets the state of now, however far ahead its numbers are.
#[test]
fn cnv343_who_joins_gets_the_state_of_now() {
    let (own, _) = session();
    let recap = own.recap();
    let mut other = Session::default();
    assert!(other.catch_up(&recap));
    assert_eq!(seen(&other), seen(&own));
    let far = TimerChange {
        stamp: Stamp {
            by: id("ada"),
            number: 1 << 40,
        },
        run: TimerRun::Paused(MINUTE),
    };
    let mut third = Session::default();
    assert!(third.catch_up(&[(id("ada"), SessionChange::Timer(far.clone()))]));
    assert_eq!(third.timer.run(), TimerRun::Paused(MINUTE));
    // The fixed limits hold all the same.
    let mut long = far;
    long.stamp.number += 1;
    long.run = TimerRun::Paused(1_440 * MINUTE + 1);
    third.catch_up(&[(id("ada"), SessionChange::Timer(long))]);
    assert_eq!(third.timer.run(), TimerRun::Paused(MINUTE));
}

/// `CNV-344`: the timer starts, pauses, goes on, gets a minute more and stops.
#[test]
fn cnv344_the_timer_runs_by_the_time_of_the_host() {
    let mut own = Session::default();
    let me = id("ada");
    let now = 1_000 * MINUTE;
    let change = own.timer.start(&me, now, 5 * MINUTE);
    act(&mut own, "ada", SessionChange::Timer(change));
    assert_eq!(own.timer.run(), TimerRun::Until(now + 5 * MINUTE));
    assert_eq!(own.timer.left(now + 2 * MINUTE), Some(3 * MINUTE));
    let change = own.timer.pause(&me, now + 2 * MINUTE).unwrap();
    act(&mut own, "ada", SessionChange::Timer(change));
    assert_eq!(own.timer.left(now + 60 * MINUTE), Some(3 * MINUTE));
    let change = own.timer.go_on(&me, now + 60 * MINUTE).unwrap();
    act(&mut own, "ada", SessionChange::Timer(change));
    assert_eq!(own.timer.left(now + 61 * MINUTE), Some(2 * MINUTE));
    let change = own.timer.add(&me, now + 61 * MINUTE, MINUTE).unwrap();
    act(&mut own, "ada", SessionChange::Timer(change));
    assert_eq!(own.timer.left(now + 61 * MINUTE), Some(3 * MINUTE));
    // Ten minutes after the end, one more minute lasts from then on.
    let late = now + 74 * MINUTE;
    let change = own.timer.add(&me, late, MINUTE).unwrap();
    act(&mut own, "ada", SessionChange::Timer(change));
    assert_eq!(own.timer.left(late), Some(MINUTE));
    let change = own.timer.stop(&me).unwrap();
    act(&mut own, "ada", SessionChange::Timer(change));
    assert_eq!(
        (own.timer.run(), own.timer.left(late)),
        (TimerRun::Off, None)
    );
}

/// `CNV-349`: several votes for one element, taken back again, and never more than one has.
#[test]
fn cnv349_votes_are_given_and_taken_back() {
    let mut own = Session::default();
    let change = begin(&own, "ada", 3, true, None);
    act(&mut own, "ada", change);
    for _ in 0..3 {
        assert!(vote(&mut own, "ben", "a", true).is_some());
    }
    assert_eq!(own.votes.ballot(&id("ben")).unwrap().of(&id("a")), 3);
    assert_eq!(own.votes.left(&id("ben"), |_| true), 0);
    assert!(vote(&mut own, "ben", "b", true).is_none());
    assert!(vote(&mut own, "ben", "a", false).is_some());
    assert_eq!(own.votes.left(&id("ben"), |_| true), 1);
    assert!(
        vote(&mut own, "ben", "b", false).is_none(),
        "there is none to take back"
    );
}

/// `CNV-351`: who started the voting ends it with the votes that they have.
#[test]
fn cnv351_the_votes_of_who_started_it_count() {
    let mut own = Session::default();
    let start = begin(&own, "ada", 3, true, None);
    let start = act(&mut own, "ada", start);
    let mut ben = own.clone();
    let first = vote(&mut ben, "ben", "a", true).unwrap();
    own.apply(&first.1, &first.0);
    // This vote does not arrive in time.
    let late = vote(&mut ben, "ben", "b", true).unwrap();
    assert!(
        ben.votes.end(&id("ben")).is_none(),
        "only who started it ends it"
    );
    let end = own.votes.end(&id("ada")).unwrap();
    let end = act(&mut own, "ada", SessionChange::Vote(end));
    own.apply(&late.1, &late.0);
    ben.apply(&end.1, &end.0);
    let mut joined = Session::default();
    for (who, change) in [&start, &end, &late, &first] {
        joined.apply(change, who);
    }
    for all in [&own, &ben, &joined] {
        assert!(all.votes.is_ended());
        let counts: Vec<_> = all.votes.result().iter().map(|c| c.votes).collect();
        assert_eq!(counts.iter().sum::<u32>(), 1, "{counts:?}");
    }
}

/// `CNV-351`: a voting is over when its time is up.
#[test]
fn cnv351_a_voting_ends_by_time() {
    let mut own = Session::default();
    let change = begin(&own, "ada", 3, true, Some(10 * MINUTE));
    act(&mut own, "ada", change);
    assert!(own.votes.is_open(Some(10 * MINUTE - 1)));
    assert!(!own.votes.is_open(Some(10 * MINUTE)));
}

/// `CNV-352`: the result goes by votes, with the same rank for the same number.
#[test]
fn cnv352_the_same_number_has_the_same_rank() {
    let mut own = Session::default();
    let change = begin(&own, "ada", 3, true, None);
    act(&mut own, "ada", change);
    for (who, element) in [
        ("ada", "b"),
        ("ben", "b"),
        ("ben", "c"),
        ("cleo", "c"),
        ("cleo", "a"),
    ] {
        vote(&mut own, who, element, true).unwrap();
    }
    let end = own.votes.end(&id("ada")).unwrap();
    act(&mut own, "ada", SessionChange::Vote(end));
    // "b" and "c" have two votes each, "a" has one.
    let result = own.votes.result();
    let votes: Vec<_> = result.iter().map(|c| c.votes).collect();
    assert_eq!(votes, [2, 2, 1]);
    assert_eq!(result[0].rank, result[1].rank);
    assert!(result[2].rank > result[1].rank);
    assert_eq!(result[2].element, id("a"));
    assert_eq!(result[2].voters, [(id("cleo"), 1)]);
}

/// `CNV-354`, `CNV-356`, `CNV-357`: a veil hides what others write until somebody shows it.
#[test]
fn cnv354_cnv356_cnv357_a_veil_hides_the_notes_of_others() {
    let mut own = Session::default();
    let veil = own.veil.draw(&id("ada"), [id("old")]).unwrap();
    act(&mut own, "ada", SessionChange::Veil(veil));
    let wrote = own.veil.write([id("n1"), id("n2")]).unwrap();
    act(&mut own, "ben", SessionChange::Veil(wrote));
    let hides = |own: &Session, note: &str, who: &str| own.veil.hides(&id(note), &id(who));
    for who in ["ada", "ben", "cleo"] {
        assert!(!hides(&own, "old", who));
    }
    assert!(hides(&own, "n1", "ada") && hides(&own, "n1", "cleo"));
    assert!(!hides(&own, "n1", "ben"));
    assert_eq!(own.veil.wrote(&id("ben")).count(), 2);
    assert_eq!(own.veil.wrote(&id("cleo")).count(), 0);
    let lift = own.veil.lift(&id("cleo")).unwrap();
    act(&mut own, "cleo", SessionChange::Veil(lift));
    assert!(!own.veil.is_drawn());
    for who in ["ada", "ben", "cleo"] {
        assert!(!hides(&own, "n1", who));
    }
}

/// `CNV-341`: the names of 20,000 notes may have 3,000,000 bytes together, but not 5,000,000.
#[test]
fn cnv341_a_veil_has_at_most_4000000_bytes_of_text() {
    let drawn = |bytes: usize| {
        SessionChange::Veil(VeilChange::Drawn {
            stamp: Stamp {
                by: id("ada"),
                number: 1,
            },
            open: (0..20_000).map(|n| id(&format!("{n:0bytes$}"))).collect(),
        })
    };
    assert!(Session::default().apply(&drawn(150), &id("ada")));
    assert!(!Session::default().apply(&drawn(250), &id("ada")));
}
