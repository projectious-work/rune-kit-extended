//! Several people change the same session, and what others send may be anything.
#![allow(clippy::unwrap_used)]

use super::*;

const MINUTE: i64 = 60_000;

fn id(name: &str) -> Id {
    Id::new(name)
}

fn ids(names: &[&str]) -> Vec<Id> {
    names.iter().map(|name| id(name)).collect()
}

/// Applies a change of a person to several sessions.
fn tell(all: &mut [&mut Session], who: &str, change: SessionChange) {
    for session in all {
        session.apply(&change, &id(who));
    }
}

fn voting(session: &mut Session, leader: &str, each: u32) {
    let change = session
        .votes
        .begin(&id(leader), ids(&["a", "b", "c"]), each, true, None)
        .unwrap();
    assert!(session.apply(&SessionChange::Vote(change), &id(leader)));
}

fn cast(session: &Session, who: &str, element: &str, more: bool) -> Option<SessionChange> {
    let change = session.votes.cast(&id(who), &id(element), more, |_| true);
    change.map(SessionChange::Vote)
}

/// Each order of the changes, where those of one person stay in their order.
fn orders(changes: &[(Id, SessionChange)]) -> Vec<Vec<(Id, SessionChange)>> {
    if changes.is_empty() {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for at in 0..changes.len() {
        if changes[..at].iter().any(|(who, _)| *who == changes[at].0) {
            continue;
        }
        let mut rest = changes.to_vec();
        let first = rest.remove(at);
        for mut order in orders(&rest) {
            order.insert(0, first.clone());
            out.push(order);
        }
    }
    out
}

#[test]
fn cnv340_the_order_in_which_changes_arrive_does_not_matter() {
    let mut here = Session::default();
    let mut all = Vec::new();
    let mut act = |here: &mut Session, who: &str, change: SessionChange| {
        assert!(here.apply(&change, &id(who)), "{change:?}");
        // Twice is as good as once.
        assert!(!here.apply(&change, &id(who)), "{change:?}");
        all.push((id(who), change));
    };
    let began = here
        .votes
        .begin(&id("ann"), ids(&["a", "b"]), 2, true, None);
    act(&mut here, "ann", SessionChange::Vote(began.unwrap()));
    for (who, element) in [("ben", "a"), ("cy", "b"), ("ben", "b")] {
        let change = cast(&here, who, element, true).unwrap();
        act(&mut here, who, change);
    }
    let timer = here.timer.start(&id("ben"), 0, MINUTE);
    act(&mut here, "ben", SessionChange::Timer(timer));
    let ended = here.votes.end(&id("ann")).unwrap();
    act(&mut here, "ann", SessionChange::Vote(ended));
    let orders = orders(&all);
    assert!(orders.len() > 50);
    for order in orders {
        let mut there = Session::default();
        for (who, change) in &order {
            there.apply(change, who);
        }
        assert_eq!(there.votes.result(), here.votes.result(), "{order:?}");
        assert_eq!(there.timer, here.timer);
        assert!(there.votes.is_ended());
    }
}

#[test]
fn cnv340_of_two_votings_at_once_everyone_keeps_the_same() {
    let [mut ann, mut ben] = [Session::default(), Session::default()];
    voting(&mut ann, "ann", 3);
    voting(&mut ben, "ben", 5);
    let [of_ann, of_ben] = [&ann, &ben].map(|s| s.recap().remove(0).1);
    ann.apply(&of_ben, &id("ben"));
    ben.apply(&of_ann, &id("ann"));
    assert_eq!(ann, ben);
    assert_eq!(ann.votes.voting().unwrap().each, 5);
}

#[test]
fn cnv341_a_change_counts_only_from_the_one_who_made_it() {
    let mut session = Session::default();
    voting(&mut session, "ann", 3);
    let recap = session.recap();
    let mut other = Session::default();
    assert!(!other.apply(&recap[0].1, &id("eve")));
    // Only the one who began the voting ends it.
    assert_eq!(session.votes.end(&id("eve")), None);
    let ended = SessionChange::Vote(session.votes.end(&id("ann")).unwrap());
    assert!(!session.apply(&ended, &id("eve")));
    assert!(session.votes.is_open(None));
}

#[test]
fn cnv341_what_is_beyond_the_limits_has_no_effect() {
    let mut session = Session::default();
    voting(&mut session, "ann", 2);
    let stamp = session.votes.voting().unwrap().stamp.clone();
    let mut votes = |votes: &[(&str, u32)]| {
        let votes = votes.iter().map(|(name, count)| (id(name), *count));
        let change = VoteChange::Cast {
            voting: stamp.clone(),
            ballot: Ballot {
                number: 1,
                votes: votes.collect(),
            },
        };
        session.apply(&SessionChange::Vote(change), &id("eve"))
    };
    assert!(!votes(&[("a", 3)]));
    assert!(!votes(&[("a", u32::MAX), ("b", 2)]));
    assert!(!votes(&[("a", 1), ("a", 1)]));
    assert!(!votes(&[("a", 0)]));
    assert!(!votes(&[("elsewhere", 1)]));
    assert!(votes(&[("a", 1), ("b", 1)]));
    let begin =
        |elements: Vec<Id>, each| session.votes.begin(&id("ann"), elements, each, true, None);
    assert!(begin(Vec::new(), 1).is_err());
    assert!(begin(ids(&["a"]), 0).is_err());
    assert!(begin(ids(&["a"]), VOTES + 1).is_err());
    assert!(begin(ids(&["a", "a"]), 1).is_err());
    assert!(begin((0..=VOTED).map(|n| id(&n.to_string())).collect(), 1).is_err());
    // Nobody takes the last number, after which no change could follow.
    let mut last = session.timer.start(&id("eve"), 0, 1);
    last.stamp.number = u64::MAX;
    assert!(!session.apply(&SessionChange::Timer(last), &id("eve")));
}

#[test]
fn cnv342_changes_go_through_text_and_broken_ones_are_refused() {
    let mut session = Session::default();
    voting(&mut session, "ann", 3);
    let change = cast(&session, "ben", "b", true).unwrap();
    session.apply(&change, &id("ben"));
    let timer = session.timer.start(&id("ann"), 5, MINUTE);
    session.apply(&SessionChange::Timer(timer), &id("ann"));
    let veil = session.veil.draw(&id("ann"), ids(&["old"])).unwrap();
    session.apply(&SessionChange::Veil(veil), &id("ann"));
    let wrote = session.veil.write(ids(&["new"])).unwrap();
    session.apply(&SessionChange::Veil(wrote), &id("ben"));
    let paused = session.timer.pause(&id("ann"), 10).unwrap();
    let mut all: Vec<SessionChange> = session.recap().into_iter().map(|(_, c)| c).collect();
    all.extend([
        SessionChange::Timer(paused),
        SessionChange::Timer(session.timer.stop(&id("ann")).unwrap()),
        SessionChange::Vote(session.votes.end(&id("ann")).unwrap()),
        SessionChange::Veil(session.veil.lift(&id("ann")).unwrap()),
    ]);
    assert_eq!(all.len(), 9);
    for change in all {
        let text = change.to_text();
        assert_eq!(SessionChange::from_text(&text), Ok(change));
        for end in (0..text.len()).step_by(7) {
            assert!(SessionChange::from_text(&text[..end]).is_err());
        }
    }
    for broken in [
        "",
        "[]",
        "null",
        r#"{"kind":"timer"}"#,
        r#"{"kind":"timer","stamp":[-1,"a"],"run":"off"}"#,
        r#"{"kind":"timer","stamp":[1,""],"run":"off"}"#,
        r#"{"kind":"shown","stamp":[1,"a","b"]}"#,
        r#"{"kind":"votes","voting":[1,"a"],"ballot":{"number":1,"votes":[["a",-1]]}}"#,
    ] {
        assert!(SessionChange::from_text(broken).is_err(), "{broken}");
    }
    let many = format!(r#"{{"kind":"shown","x":[{}1]}}"#, "1,".repeat(300_000));
    let error = SessionChange::from_text(&many);
    assert!(matches!(error, Err(ModelError::LimitExceeded { .. })));
}

#[test]
fn cnv343_someone_who_joins_gets_the_state_of_now() {
    let mut session = Session::default();
    voting(&mut session, "ann", 3);
    for who in ["ann", "ben"] {
        let change = cast(&session, who, "c", true).unwrap();
        session.apply(&change, &id(who));
    }
    let veil = session.veil.draw(&id("cy"), ids(&["old"])).unwrap();
    session.apply(&SessionChange::Veil(veil), &id("cy"));
    let wrote = session.veil.write(ids(&["n1", "n2"])).unwrap();
    session.apply(&SessionChange::Veil(wrote), &id("ben"));
    let joined = |session: &Session| {
        let mut new = Session::default();
        for (who, change) in session.recap() {
            assert!(new.apply(&change, &who), "{change:?}");
        }
        new
    };
    assert_eq!(joined(&session), session);
    let ended = SessionChange::Vote(session.votes.end(&id("ann")).unwrap());
    let lifted = SessionChange::Veil(session.veil.lift(&id("ben")).unwrap());
    tell(&mut [&mut session], "ann", ended);
    tell(&mut [&mut session], "ben", lifted);
    assert_eq!(joined(&session), session);
}

#[test]
fn cnv344_the_timer_runs_pauses_goes_on_and_gets_more() {
    let (me, mut timer) = (id("ann"), Timer::default());
    let mut now = 1_000_000;
    assert_eq!(timer.left(now), None);
    assert_eq!(timer.add(&me, now, MINUTE), None);
    assert!(timer.apply(&timer.start(&me, now, 3 * MINUTE), &me, LEAP));
    now += MINUTE;
    assert_eq!(timer.left(now), Some(2 * MINUTE));
    assert!(timer.apply(&timer.pause(&me, now).unwrap(), &me, LEAP));
    now += 10 * MINUTE;
    assert_eq!(timer.left(now), Some(2 * MINUTE));
    assert!(timer.apply(&timer.add(&me, now, MINUTE).unwrap(), &me, LEAP));
    assert!(timer.apply(&timer.go_on(&me, now).unwrap(), &me, LEAP));
    now += 4 * MINUTE;
    assert_eq!(timer.left(now), Some(0));
    assert_eq!(timer.pause(&me, now), None);
    // After its end the minute begins now.
    assert!(timer.apply(&timer.add(&me, now, MINUTE).unwrap(), &me, LEAP));
    assert_eq!(timer.left(now), Some(MINUTE));
    assert!(timer.apply(&timer.stop(&me).unwrap(), &me, LEAP));
    assert_eq!((timer.left(now), timer.stop(&me)), (None, None));
    // A clock that is far off gives no strange number.
    assert!(timer.apply(&timer.start(&me, i64::MAX, TIMER), &me, LEAP));
    assert_eq!(timer.left(i64::MIN), Some(TIMER));
}

#[test]
fn cnv349_votes_are_given_and_taken_back_up_to_the_number_of_each() {
    let mut session = Session::default();
    voting(&mut session, "ann", 2);
    let mut vote = |element: &str, more: bool, there: fn(&Id) -> bool| {
        let change = session.votes.cast(&id("ben"), &id(element), more, there);
        let change = change.map(SessionChange::Vote);
        change.is_some_and(|change| session.apply(&change, &id("ben")))
    };
    let all = |_: &Id| true;
    assert!(!vote("a", false, all));
    assert!(vote("a", true, all) && vote("a", true, all));
    assert!(!vote("b", true, all));
    assert!(vote("a", false, all) && vote("b", true, all));
    // The vote for an element that was removed comes back.
    let without_a = |id: &Id| id.as_str() != "a";
    assert!(vote("b", true, without_a));
    assert_eq!(session.votes.ballot(&id("ben")).unwrap().of(&id("b")), 2);
    assert_eq!(session.votes.left(&id("ben"), all), 0);
    assert_eq!(session.votes.left(&id("ben"), |id| id.as_str() != "b"), 2);
}

#[test]
fn cnv351_a_voting_ends_by_the_one_who_began_it_or_by_time() {
    let mut session = Session::default();
    let begin = session
        .votes
        .begin(&id("ann"), ids(&["a"]), 1, false, Some(100));
    session.apply(&SessionChange::Vote(begin.unwrap()), &id("ann"));
    assert!(session.votes.is_open(Some(99)) && !session.votes.is_open(Some(100)));
    let late = cast(&session, "ben", "a", true).unwrap();
    let mut other = session.clone();
    other.apply(&late, &id("ben"));
    // The vote did not reach the one who ends it, so it counts for nobody.
    let ended = SessionChange::Vote(session.votes.end(&id("ann")).unwrap());
    tell(&mut [&mut session, &mut other], "ann", ended);
    assert_eq!(session, other);
    assert!(!session.apply(&late, &id("ben")));
    assert_eq!(session.votes.result()[0].votes, 0);
    assert_eq!(
        session.votes.cast(&id("ben"), &id("a"), true, |_| true),
        None
    );
}

#[test]
fn cnv352_the_result_is_in_the_order_of_the_votes() {
    let mut session = Session::default();
    voting(&mut session, "ann", 3);
    for (who, element) in [("ann", "c"), ("ben", "c"), ("ben", "b"), ("cy", "a")] {
        let change = cast(&session, who, element, true).unwrap();
        session.apply(&change, &id(who));
    }
    let result = session.votes.result();
    let short: Vec<_> = result
        .iter()
        .map(|c| (c.element.as_str(), c.votes, c.rank))
        .collect();
    assert_eq!(short, [("c", 2, 1), ("a", 1, 2), ("b", 1, 2)]);
    assert_eq!(result[0].voters, [(id("ann"), 1), (id("ben"), 1)]);
}

#[test]
fn cnv354_new_notes_are_read_only_by_who_wrote_them_until_all_are_shown() {
    let [ann, ben] = ["ann", "ben"].map(id);
    let mut veil = Veil::default();
    let drawn = veil.draw(&ann, ids(&["old"])).unwrap();
    assert!(veil.apply(&drawn, &ann, LEAP));
    assert_eq!(veil.draw(&ben, None), None);
    let wrote = veil.write(ids(&["old", "new"])).unwrap();
    assert!(veil.apply(&wrote, &ben, LEAP));
    assert_eq!(veil.write(ids(&["new"])), None);
    let hides = |note: &str, who: &Id| veil.hides(&id(note), who);
    assert!(!hides("old", &ann) && hides("new", &ann) && !hides("new", &ben));
    assert_eq!(veil.wrote(&ben).count(), 1);
    let lifted = veil.lift(&ben).unwrap();
    assert!(veil.apply(&lifted, &ben, LEAP));
    assert!(!veil.hides(&id("new"), &ann));
    // What comes afterwards belongs to the time that is over.
    assert!(!veil.apply(&wrote, &ben, LEAP));
}

/// The number in front of the changes, for one of each kind that begins something.
fn numbered(number: u64, who: &str) -> [SessionChange; 3] {
    let stamp = Stamp {
        number,
        by: id(who),
    };
    let voting = Voting {
        stamp: stamp.clone(),
        elements: ids(&["a"]),
        each: 3,
        open: true,
        end: None,
    };
    let timer = TimerChange {
        stamp: stamp.clone(),
        run: TimerRun::Paused(MINUTE),
    };
    let open = Vec::new();
    [
        SessionChange::Timer(timer),
        SessionChange::Vote(VoteChange::Began(voting)),
        SessionChange::Veil(VeilChange::Drawn { stamp, open }),
    ]
}

#[test]
fn cnv341_a_single_change_cannot_shut_out_the_later_ones() {
    let mut session = Session::default();
    for number in [u64::MAX, LAST, LEAP + 1] {
        for change in numbered(number, "eve") {
            assert!(!session.apply(&change, &id("eve")), "{change:?}");
        }
    }
    assert_eq!(session, Session::default());
    // The highest that counts leaves room for all others.
    for change in numbered(LEAP, "eve") {
        assert!(session.apply(&change, &id("eve")));
    }
    let timer = session.timer.start(&id("ann"), 0, MINUTE);
    assert!(session.apply(&SessionChange::Timer(timer), &id("ann")));
    voting(&mut session, "ann", 3);
    let lift = session.veil.lift(&id("ann")).unwrap();
    assert!(session.apply(&SessionChange::Veil(lift), &id("ann")));
    // Nor does the number of a ballot shut out anyone but the one who sent it.
    let ballot = Ballot {
        number: u64::MAX,
        votes: vec![(id("a"), 1)],
    };
    let stamp = session.votes.voting().unwrap().stamp.clone();
    let cast_it = VoteChange::Cast {
        voting: stamp,
        ballot,
    };
    assert!(session.apply(&SessionChange::Vote(cast_it), &id("eve")));
    assert_eq!(cast(&session, "eve", "a", true), None);
    let change = cast(&session, "ben", "a", true).unwrap();
    assert!(session.apply(&change, &id("ben")));
}

#[test]
fn cnv343_the_whole_state_is_taken_after_a_jump_too() {
    let mut old = Session::default();
    for number in [LEAP, 2 * LEAP] {
        for change in numbered(number, "ann") {
            old.apply(&change, &id("ann"));
        }
    }
    let change = cast(&old, "ben", "a", true).unwrap();
    assert!(old.apply(&change, &id("ben")));
    let recap = old.recap();
    let mut new = Session::default();
    assert!(new.catch_up(&recap));
    assert_eq!(new, old);
    assert!(!new.catch_up(&recap));
    // The fixed limits hold there as well.
    for change in numbered(LAST + 1, "ann") {
        assert!(!new.catch_up(&[(id("ann"), change)]));
    }
    assert_eq!(new, old);
}

#[test]
fn cnv340_notes_may_come_before_the_beginning_of_hidden_writing() {
    let [ann, ben, note] = ["ann", "ben", "x"].map(Id::new);
    let [mut first, mut second, mut third] = [(); 3].map(|()| Session::default());
    let drawn = SessionChange::Veil(first.veil.draw(&ann, []).unwrap());
    assert!(first.apply(&drawn, &ann) && second.apply(&drawn, &ann));
    let wrote = SessionChange::Veil(second.veil.write([note.clone()]).unwrap());
    assert!(second.apply(&wrote, &ben) && first.apply(&wrote, &ben));
    assert!(!third.apply(&wrote, &ben));
    assert!(third.apply(&drawn, &ann));
    assert_eq!(third, first);
    let mut back = Session::default();
    back.catch_up(&third.recap());
    assert!(!back.veil.hides(&note, &ben) && back.veil.hides(&note, &ann));
}
