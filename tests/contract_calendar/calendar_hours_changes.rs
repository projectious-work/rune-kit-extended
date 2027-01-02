//! `calendar-hours@v2`: moving and resizing an appointment (J3, J4, J6).

use rune_kit_extended::model::base::{Applied, Id};
use rune_kit_extended::model::schedule::{
    Appointment, OccurrenceId, Schedule, ScheduleChange, When,
};
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::schedule::{ScheduleMode, ScheduleProposal};

use crate::bench::{
    day_text, drag, hold, letter, mark, middle, name, press_on, said, shows, shows_mark, texts,
    use_control,
};
use crate::desk::{
    Desk, MONDAY, THURSDAY, TUESDAY, WEDNESDAY, card, cards, choose, days, open, open_phone, slot,
    timed, times,
};
use crate::support::{press, settle, swipe, tap};

fn week(appointments: Vec<Appointment>) -> Desk {
    let mut desk = Desk::new(appointments);
    desk.state.set_mode(ScheduleMode::Week);
    desk
}

/// One appointment on Tuesday from 9:00 to 11:00.
fn one() -> Desk {
    week(vec![timed("a", "#One", TUESDAY, 540, 660)])
}

fn only(rt: &Runtime<Desk>) -> ScheduleProposal {
    let all = rt.state.proposals();
    assert_eq!(all.len(), 1, "{all:?}");
    all[0].clone()
}

/// The width of a day and the height of half an hour.
fn grid(rt: &Runtime<Desk>) -> (f32, f32) {
    let (here, next) = (slot(rt, TUESDAY, 720).rect, slot(rt, WEDNESDAY, 720).rect);
    let below = slot(rt, TUESDAY, 750).rect;
    (next[0] - here[0], below[1] - here[1])
}

/// Where the mouse takes hold of an appointment: in its upper half, away from its ends.
fn grab(rt: &Runtime<Desk>, title: &str) -> (f32, f32) {
    let [x, y, w, h] = card(rt, title).rect;
    (x + w * 0.5, y + h * 0.5)
}

fn drag_by(rt: &mut Runtime<Desk>, title: &str, days: f32, half_hours: f32) {
    let (width, height) = grid(rt);
    let (x, y) = grab(rt, title);
    drag(rt, (x, y), (x + days * width, y + half_hours * height));
}

/// `CHR-003`, J3: a day later the clocks have changed (29 March 2026 in Berlin). 10:00 stays 10:00,
/// which is 09:00 UTC before and 08:00 UTC after, and the length stays an hour.
#[test]
fn chr003_the_time_of_day_stays_when_the_clocks_change() {
    let mut desk = week(vec![timed("a", "#One", "2026-03-28", 600, 660)]);
    desk.state.show(crate::bench::day("2026-03-28"));
    let mut rt = open(desk);
    choose(&mut rt, "#One");
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let after = only(&rt).change.after;
    assert_eq!(after, times("2026-03-29", 600, 660));
    let When::Times { start, end } = after else {
        unreachable!()
    };
    assert_eq!(start, crate::bench::instant("2026-03-29T08:00:00Z"));
    assert_eq!(end.millis() - start.millis(), 3_600_000);
}

/// `CHR-003`: whole days stay whole days, and as many.
#[test]
fn chr003_whole_days_stay_whole_days() {
    let fair = Appointment::new("a", "#Fair", days(TUESDAY, THURSDAY));
    let mut rt = open(week(vec![fair]));
    choose(&mut rt, "#Fair");
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    assert_eq!(only(&rt).change.after, days(WEDNESDAY, "2026-03-06"));
}

/// `CHR-030`, J3.1: a drag by two days and a quarter of an hour gives one proposal. Until the host
/// answers, the appointment stays where it was and says that it waits.
#[test]
fn chr030_a_drag_gives_one_proposal_and_changes_nothing() {
    let mut rt = open(one());
    let before = (card(&rt, "#One").rect, name(&card(&rt, "#One")).to_owned());
    drag_by(&mut rt, "#One", 2.0, 0.5);
    let proposal = only(&rt);
    assert_eq!(proposal.change.occurrence, OccurrenceId::single("a"));
    assert_eq!(proposal.change.before, times(TUESDAY, 540, 660));
    assert_eq!(proposal.change.after, times(THURSDAY, 555, 675));
    let held = rt.state.state.schedule().appointments()[0].when();
    assert_eq!(held, times(TUESDAY, 540, 660));
    let there = card(&rt, "#One");
    assert_eq!(there.rect, before.0);
    let waits = [mark("waiting"), mark("is_waiting")];
    assert!(
        waits.iter().any(|w| name(&there).contains(w)),
        "{}",
        name(&there)
    );
    assert_eq!(rt.state.state.proposals().len(), 1);

    assert_eq!(rt.state.state.accept(proposal.number), Applied::Accepted);
    settle(&mut rt);
    assert!(rt.state.state.proposals().is_empty());
    assert_eq!(name(&card(&rt, "#One")), before.1);
    assert_eq!(rt.state.state.accept(proposal.number), Applied::Stale);
}

/// `CHR-030`: a refusal shows its reason and ends the waiting; another number changes nothing.
#[test]
fn chr030_a_refusal_shows_its_reason() {
    let mut rt = open(one());
    drag_by(&mut rt, "#One", 1.0, 0.0);
    let number = only(&rt).number;
    let other = number.wrapping_add(7);
    assert_eq!(
        rt.state.state.reject(other, "no such thing"),
        Applied::Stale
    );
    assert_eq!(rt.state.state.proposals().len(), 1);
    let answer = rt.state.state.reject(number, "The room is closed");
    assert_eq!(answer, Applied::Accepted);
    settle(&mut rt);
    assert!(shows(&rt, "The room is closed"), "{:#?}", texts(&rt));
    assert!(!shows(&rt, "no such thing"));
    assert!(rt.state.state.proposals().is_empty());
}

/// `CHR-030`: a drag that ends where it began proposes nothing, and without editing none does.
#[test]
fn chr030_no_proposal_without_another_place_or_without_editing() {
    let mut rt = open(one());
    let from = grab(&rt, "#One");
    hold(&mut rt, from, (from.0 + 300.0, from.1 + 60.0));
    for step in 0..=10_u8 {
        let rest = 1.0 - f32::from(step) / 10.0;
        rt.pointer_move(from.0 + 300.0 * rest, from.1 + 60.0 * rest);
        rt.frame(1.0 / 60.0);
    }
    rt.pointer_up(from.0, from.1);
    settle(&mut rt);
    assert!(rt.state.proposals().is_empty());

    rt.state.editable = false;
    settle(&mut rt);
    drag_by(&mut rt, "#One", 1.0, 2.0);
    assert!(rt.state.proposals().is_empty());
}

/// Drags an end of the chosen appointment; `at` is a part of its height.
fn drag_end(rt: &mut Runtime<Desk>, title: &str, top: bool, half_hours: f32) {
    let (_, height) = grid(rt);
    let [x, y, w, h] = card(rt, title).rect;
    let edge = if top { y + 2.0 } else { y + h - 2.0 };
    let from = (x + w / 2.0, edge);
    drag(rt, from, (from.0, from.1 + half_hours * height));
}

/// `CHR-031`, J3.2: a drag at the end of the chosen one changes its length, not below 15 minutes.
#[test]
fn chr031_a_drag_at_the_end_changes_the_length() {
    for (by, end) in [(1.0, 690), (-1.0, 630), (-8.0, 555)] {
        let mut rt = open(one());
        choose(&mut rt, "#One");
        drag_end(&mut rt, "#One", false, by);
        assert_eq!(only(&rt).change.after, times(TUESDAY, 540, end), "by {by}");
    }
}

/// `CHR-038`, J6.2: a drag at the start, the key S and the button change the start and keep the end.
#[test]
fn chr038_the_start_changes_and_the_end_stays() {
    for (by, start) in [(1.0, 570), (-1.0, 510), (8.0, 645)] {
        let mut rt = open(one());
        choose(&mut rt, "#One");
        drag_end(&mut rt, "#One", true, by);
        assert_eq!(
            only(&rt).change.after,
            times(TUESDAY, start, 660),
            "by {by}"
        );
    }
    let mut rt = open(one());
    choose(&mut rt, "#One");
    letter(&mut rt, "s");
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Enter);
    assert_eq!(only(&rt).change.after, times(TUESDAY, 525, 660));

    let mut rt = open(one());
    choose(&mut rt, "#One");
    use_control(&mut rt, &["change_start"]);
    use_control(&mut rt, &["earlier", "longer"]);
    use_control(&mut rt, &["apply"]);
    assert_eq!(only(&rt).change.after, times(TUESDAY, 525, 660));
}

/// `CHR-032`, J4.2: a finger on an appointment that is not chosen scrolls; on the chosen one it
/// moves it.
#[test]
fn chr032_a_finger_drags_only_the_chosen_appointment() {
    let mut rt = open_phone(one());
    let top = |rt: &Runtime<Desk>| card(rt, "#One").rect[1];
    let before = top(&rt);
    let (x, y) = grab(&rt, "#One");
    swipe(&mut rt, (x, y), (x, y - 90.0), 1.0);
    assert!(rt.state.proposals().is_empty());
    assert!(top(&rt) < before - 20.0, "it scrolls");
    swipe(&mut rt, (x, y), (x, y + 90.0), 3.0);

    let place = card(&rt, "#One").visible;
    tap(&mut rt, place, 5.0);
    assert!(rt.state.is_selected(&OccurrenceId::single("a")));
    let before = top(&rt);
    let height = slot(&rt, TUESDAY, 750).rect[1] - slot(&rt, TUESDAY, 720).rect[1];
    let (x, y) = grab(&rt, "#One");
    swipe(&mut rt, (x, y), (x, y + height), 7.0);
    assert!((top(&rt) - before).abs() < 1.0, "it does not scroll");
    assert_eq!(only(&rt).change.after, times(TUESDAY, 570, 690));
}

/// `CHR-033`, J3.2: M and E with the arrows do what a drag does; each step shows and says the time.
#[test]
fn chr033_keys_do_all_that_a_drag_does() {
    let mut rt = open(one());
    choose(&mut rt, "#One");
    letter(&mut rt, "m");
    assert!(rt.state.state.is_changing());
    let steps = [
        (Key::Right, WEDNESDAY, "[09:00]", "[11:00]"),
        (Key::Down, WEDNESDAY, "[09:15]", "[11:15]"),
        (Key::Left, TUESDAY, "[09:15]", "[11:15]"),
        (Key::Up, TUESDAY, "[09:00]", "[11:00]"),
        (Key::Down, TUESDAY, "[09:15]", "[11:15]"),
    ];
    for (key, date, start, end) in steps {
        rt.take_announcements();
        press(&mut rt, key);
        let words = said(&mut rt);
        let date = day_text(crate::bench::day(date));
        for part in [date.as_str(), start, end] {
            assert!(words.contains(part), "{words:?} lacks {part}");
        }
        let shown = texts(&rt);
        assert!(
            shown.iter().any(|t| t.contains(start) && t.contains(end)),
            "{shown:#?}"
        );
        assert!(rt.state.proposals().is_empty());
    }
    press(&mut rt, Key::Enter);
    assert_eq!(only(&rt).change.after, times(TUESDAY, 555, 675));
    assert!(!rt.state.state.is_changing());

    let mut rt = open(one());
    choose(&mut rt, "#One");
    letter(&mut rt, "e");
    press(&mut rt, Key::Up);
    press(&mut rt, Key::Enter);
    assert_eq!(only(&rt).change.after, times(TUESDAY, 540, 645));
}

/// `CHR-033`: the buttons below the view do the same by press only.
#[test]
fn chr033_buttons_do_all_that_a_drag_does() {
    let mut rt = open(one());
    choose(&mut rt, "#One");
    let button = crate::bench::control(&rt, "move_it").unwrap();
    let grid = slot(&rt, TUESDAY, 480).rect[1];
    assert!(button.rect[1] > grid, "below the view");
    press_on(&mut rt, &button);
    use_control(&mut rt, &["day_after"]);
    use_control(&mut rt, &["later"]);
    use_control(&mut rt, &["apply"]);
    assert_eq!(only(&rt).change.after, times(WEDNESDAY, 555, 675));

    let mut rt = open(one());
    choose(&mut rt, "#One");
    use_control(&mut rt, &["change_end"]);
    use_control(&mut rt, &["longer", "later"]);
    use_control(&mut rt, &["apply"]);
    assert_eq!(only(&rt).change.after, times(TUESDAY, 540, 675));
}

/// `CHR-034`, J3.2: Escape and a drag that the system ends leave no proposal.
#[test]
fn chr034_escape_and_an_ended_drag_give_up() {
    let mut rt = open(one());
    choose(&mut rt, "#One");
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Escape);
    assert!(!rt.state.state.is_changing());

    let from = grab(&rt, "#One");
    let to = (from.0 + grid(&rt).0, from.1);
    hold(&mut rt, from, to);
    assert!(rt.state.state.is_changing());
    press(&mut rt, Key::Escape);
    rt.pointer_up(to.0, to.1);
    settle(&mut rt);
    assert!(!rt.state.state.is_changing());

    hold(&mut rt, from, to);
    rt.cancel_pointer();
    settle(&mut rt);
    assert!(!rt.state.state.is_changing());
    assert!(rt.state.proposals().is_empty());
}

/// `CHR-035`, J3.3: a locked appointment and one that waits stay, and the view says why.
#[test]
fn chr035_a_locked_or_waiting_appointment_says_why_it_stays() {
    let mut desk = one();
    desk.locked = vec![Id::new("a")];
    let mut rt = open(desk);
    choose(&mut rt, "#One");
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let words = said(&mut rt);
    assert!(words.contains("locked~"), "{words:?}");
    drag_by(&mut rt, "#One", 1.0, 0.0);
    assert!(rt.state.proposals().is_empty());
    assert!(shows_mark(&rt, &["is_locked", "locked"]));

    let mut rt = open(one());
    drag_by(&mut rt, "#One", 1.0, 0.0);
    rt.state.events.clear();
    choose(&mut rt, "#One");
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let words = said(&mut rt);
    assert!(words.contains("waiting~"), "{words:?}");
    drag_by(&mut rt, "#One", 1.0, 1.0);
    assert!(rt.state.proposals().is_empty());
}

/// `CHR-036`: the change names what needs the same room at the new time, and so does its proposal.
/// What needs another room is not named.
#[test]
fn chr036_a_change_names_what_needs_the_same_resource() {
    let mut rt = open(week(vec![
        timed("a", "#One", TUESDAY, 540, 660).resources(["room"]),
        timed("b", "#Taken", WEDNESDAY, 600, 630).resources(["room"]),
        timed("c", "#Elsewhere", WEDNESDAY, 600, 630).resources(["hall"]),
    ]));
    choose(&mut rt, "#One");
    letter(&mut rt, "m");
    rt.take_announcements();
    press(&mut rt, Key::Right);
    let named = |title: &str| {
        let all = texts(&rt).into_iter();
        all.filter(|t| t.contains(title) && t.contains("[09:00]"))
            .count()
    };
    let beside = said_or_shown(&rt, "#Taken");
    assert!(named("#Taken") > 0 || beside, "{:#?}", texts(&rt));
    assert!(
        !said_or_shown(&rt, "#Elsewhere"),
        "another room: {:#?}",
        texts(&rt)
    );
    press(&mut rt, Key::Enter);
    assert_eq!(only(&rt).conflicts, [OccurrenceId::single("b")]);
}

/// The view shows this title in a text that is not the appointment itself: without its own time.
fn said_or_shown(rt: &Runtime<Desk>, title: &str) -> bool {
    let all = texts(rt).into_iter().filter(|t| t.contains(title));
    all.into_iter()
        .any(|t| t.trim() != title && !t.contains("[10:00]"))
}

fn with(rt: &Runtime<Desk>, change: impl Fn(Appointment) -> Option<Appointment>) -> Schedule {
    let all = rt.state.state.schedule().appointments().iter().cloned();
    Schedule::new(all.filter_map(change).collect()).unwrap()
}

fn month() -> Desk {
    let mut desk = one();
    desk.state.set_mode(ScheduleMode::Month);
    desk
}

/// The cell of a day in a month.
fn month_cell(rt: &Runtime<Desk>, date: &str) -> [f32; 4] {
    let all = crate::bench::named(rt, &[&day_text(crate::bench::day(date))]);
    let all = all.into_iter().filter(|e| !name(e).contains('#'));
    all.max_by(|a, b| a.rect[3].total_cmp(&b.rect[3]))
        .unwrap()
        .rect
}

/// `CHR-030`, `CHR-034`: in a month a drag goes by days: two to the right and a week down; the time of
/// day stays, and so does the appointment until the host answers. Escape gives up.
#[test]
fn chr030_a_drag_in_a_month_goes_by_days() {
    let mut rt = open(month());
    let (from, to) = (month_cell(&rt, TUESDAY), month_cell(&rt, "2026-03-12"));
    let (x, y) = middle(card(&rt, "#One").visible);
    let there = (x + to[0] - from[0], y + to[1] - from[1]);
    hold(&mut rt, (x, y), there);
    assert!(rt.state.state.is_changing());
    press(&mut rt, Key::Escape);
    rt.pointer_up(there.0, there.1);
    settle(&mut rt);
    assert!(rt.state.proposals().is_empty());

    let before = card(&rt, "#One").rect;
    drag(&mut rt, (x, y), there);
    assert_eq!(only(&rt).change.before, times(TUESDAY, 540, 660));
    assert_eq!(only(&rt).change.after, times("2026-03-12", 540, 660));
    let held = card(&rt, "#One");
    assert_eq!(held.rect, before);
    let waits = [mark("waiting"), mark("is_waiting")];
    assert!(
        waits.iter().any(|w| name(&held).contains(w)),
        "{}",
        name(&held)
    );
}

/// `CHR-033`, `CHR-035`: the keys do the same in a month, each step is said, and a locked appointment
/// stays and says why.
#[test]
fn chr033_the_keys_move_an_appointment_in_a_month() {
    let mut rt = open(month());
    choose(&mut rt, "#One");
    letter(&mut rt, "m");
    rt.take_announcements();
    press(&mut rt, Key::Right);
    let words = said(&mut rt);
    let date = day_text(crate::bench::day(WEDNESDAY));
    assert!(words.contains(&date), "{words:?}");
    press(&mut rt, Key::Enter);
    assert_eq!(only(&rt).change.after, times(WEDNESDAY, 540, 660));

    let mut desk = month();
    desk.locked = vec![Id::new("a")];
    let mut rt = open(desk);
    choose(&mut rt, "#One");
    letter(&mut rt, "m");
    press(&mut rt, Key::Right);
    press(&mut rt, Key::Enter);
    let words = said(&mut rt);
    assert!(words.contains("locked~"), "{words:?}");
    assert!(rt.state.proposals().is_empty());
}

/// `CHR-037`, J3.3: a schedule in which the held appointment has changed or is gone ends the change
/// with a message; any other leaves it.
#[test]
fn chr037_a_new_schedule_ends_the_change_only_where_it_concerns_it() {
    let desk = || {
        week(vec![
            timed("a", "#One", TUESDAY, 540, 660),
            timed("b", "#Two", THURSDAY, 540, 660),
        ])
    };
    let begin = || {
        let mut rt = open(desk());
        choose(&mut rt, "#One");
        letter(&mut rt, "m");
        press(&mut rt, Key::Right);
        rt
    };
    let is = |a: &Appointment, id: &str| a.id().as_str() == id;

    let mut rt = begin();
    let next = with(&rt, |a| (!is(&a, "b")).then_some(a));
    rt.state.state.set_schedule(next);
    settle(&mut rt);
    assert!(rt.state.state.is_changing());
    press(&mut rt, Key::Enter);
    assert_eq!(only(&rt).change.after, times(WEDNESDAY, 540, 660));

    for gone in [true, false] {
        let mut rt = begin();
        let next = with(&rt, |a| match (is(&a, "a"), gone) {
            (true, true) => None,
            (true, false) => Some(a.at(times(MONDAY, 540, 660))),
            _ => Some(a),
        });
        rt.state.state.set_schedule(next);
        settle(&mut rt);
        assert!(!rt.state.state.is_changing());
        assert!(shows_mark(&rt, &["changed"]), "{:#?}", texts(&rt));
        press(&mut rt, Key::Enter);
        assert!(rt.state.proposals().is_empty());
    }
}

/// J3 as a whole: a drag, the yes of the host with its new schedule, and the appointment stands at
/// its new time.
#[test]
fn chr_j3_an_accepted_change_stands_at_its_new_time() {
    let mut rt = open(one());
    drag_by(&mut rt, "#One", 1.0, 2.0);
    let proposal = only(&rt);
    let change: &ScheduleChange = &proposal.change;
    let next = rt.state.state.schedule().applied(change).unwrap();
    rt.state.state.set_schedule(next);
    assert_eq!(rt.state.state.accept(proposal.number), Applied::Accepted);
    settle(&mut rt);
    let there = card(&rt, "#One");
    assert!((there.rect[1] - slot(&rt, WEDNESDAY, 600).rect[1]).abs() < 4.0);
    let column = slot(&rt, WEDNESDAY, 600).rect;
    let x = middle(there.rect).0;
    assert!(x > column[0] && x < column[0] + column[2]);
    assert!(name(&there).contains("[10:00]") && name(&there).contains("[12:00]"));
    assert_eq!(
        cards(&rt, "#One").len(),
        cards(&rt, "#One")
            .iter()
            .filter(|c| name(c).contains("[10:00]"))
            .count()
    );
}
