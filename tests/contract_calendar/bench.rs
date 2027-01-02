//! What the tests of this package share: marked texts, parts of the window found by what they are
//! called, and the hands of a user.

use rune_kit_extended::model::time::{DAY_MS, Date, Instant, Zone};
use rune_kit_extended::rune::{ElementInfo, Key, Runtime};

use crate::support::{press, settle};

/// Adds a mark to texts, so that a test sees which text of the public type the view shows.
macro_rules! marked {
    ($texts:expr, $($field:ident)+) => {{
        let mut texts = $texts;
        $(texts.$field = format!("{}~{}~", texts.$field, stringify!($field));)+
        texts
    }};
}
pub(crate) use marked;

/// The mark of a text, as `marked` writes it.
pub fn mark(field: &str) -> String {
    format!("~{field}~")
}

pub fn day(text: &str) -> Date {
    Date::parse(text).unwrap()
}

/// The date `by` days later.
pub fn later(date: Date, by: i64) -> Date {
    Date::from_day_number(date.day_number() + by).unwrap()
}

/// The first or the last date that the calendar has.
pub fn end_of_time(last: bool) -> Date {
    let (mut inside, mut outside) = (0_i64, if last { 10_000_000_i64 } else { -10_000_000 });
    while (inside - outside).abs() > 1 {
        let between = i64::midpoint(inside, outside);
        match Date::from_day_number(between) {
            Some(_) => inside = between,
            None => outside = between,
        }
    }
    Date::from_day_number(inside).unwrap()
}

/// How the host of the tests writes a date and a time: unlike any other text.
pub fn day_text(date: Date) -> String {
    format!("<{}-{:02}-{:02}>", date.year(), date.month(), date.day())
}

pub fn time_text(minute: u16) -> String {
    format!("[{:02}:{:02}]", minute / 60, minute % 60)
}

pub fn berlin() -> Zone {
    Zone::new("Europe/Berlin").unwrap()
}

/// The instant at which the clocks of `zone` show this date and minute.
pub fn wall(zone: &Zone, date: &str, minute: i64) -> Instant {
    let wall = day(date).day_number() * DAY_MS + minute * 60_000;
    zone.instant_of_wall(wall).unwrap()
}

pub fn instant(text: &str) -> Instant {
    Instant::parse(text).unwrap()
}

pub fn middle(rect: [f32; 4]) -> (f32, f32) {
    (rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0)
}

pub fn is_seen(part: &ElementInfo) -> bool {
    !part.exiting && part.visible[2] > 1.0 && part.visible[3] > 1.0
}

/// The name of a part as a screen reader gets it.
pub fn name(part: &ElementInfo) -> &str {
    part.accessible_name.as_deref().unwrap_or("")
}

/// Every part that is no bare text and whose name holds all these words.
pub fn named<A: 'static>(rt: &Runtime<A>, words: &[&str]) -> Vec<ElementInfo> {
    let all = rt.elements().into_iter();
    all.filter(|e| !e.exiting && e.role != "text")
        .filter(|e| words.iter().all(|w| name(e).contains(w)))
        .collect()
}

fn smallest(all: Vec<ElementInfo>) -> Option<ElementInfo> {
    let area = |e: &ElementInfo| e.rect[2] * e.rect[3];
    all.into_iter()
        .filter(|e| area(e) > 0.0)
        .min_by(|a, b| area(a).total_cmp(&area(b)))
}

/// The smallest part of this name.
pub fn part<A: 'static>(rt: &Runtime<A>, words: &[&str]) -> ElementInfo {
    smallest(named(rt, words))
        .unwrap_or_else(|| panic!("nothing is called {words:?}, only {:#?}", texts(rt)))
}

/// Every text and name that the window shows.
pub fn texts<A: 'static>(rt: &Runtime<A>) -> Vec<String> {
    let mut all = Vec::new();
    for one in rt.elements().iter().filter(|e| is_seen(e)) {
        all.extend(one.text.clone());
        all.extend(one.accessible_name.clone());
    }
    all.sort();
    all.dedup();
    all
}

/// How many parts show this text or have it in their name.
pub fn count<A: 'static>(rt: &Runtime<A>, words: &str) -> usize {
    let all = rt.elements().into_iter().filter(is_seen);
    all.filter(|e| name(e).contains(words) || e.text.as_deref().is_some_and(|t| t.contains(words)))
        .count()
}

pub fn shows<A: 'static>(rt: &Runtime<A>, words: &str) -> bool {
    count(rt, words) > 0
}

/// The window shows one of these marked texts.
pub fn shows_mark<A: 'static>(rt: &Runtime<A>, fields: &[&str]) -> bool {
    fields.iter().any(|field| shows(rt, &mark(field)))
}

pub fn press_at<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

pub fn press_on<A: 'static>(rt: &mut Runtime<A>, part: &ElementInfo) {
    press_at(rt, middle(part.visible));
}

/// The button, box or entry whose text is this field, if it is there.
pub fn control<A: 'static>(rt: &Runtime<A>, field: &str) -> Option<ElementInfo> {
    let all = named(rt, &[&mark(field)]).into_iter();
    smallest(all.filter(is_seen).collect())
}

/// Presses the button, box or entry whose text is one of these fields.
pub fn use_control<A: 'static>(rt: &mut Runtime<A>, fields: &[&str]) {
    let found = fields.iter().find_map(|field| control(rt, field));
    let found = found.unwrap_or_else(|| panic!("no {fields:?} in {:#?}", texts(rt)));
    press_on(rt, &found);
}

pub fn can_use<A: 'static>(rt: &Runtime<A>, field: &str) -> bool {
    control(rt, field).is_some_and(|e| !e.disabled)
}

/// Takes hold at one place and goes to another with the button of the mouse down.
pub fn hold<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    rt.pointer_move(from.0, from.1);
    rt.pointer_down(from.0, from.1);
    rt.frame(1.0 / 60.0);
    carry(rt, from, to);
}

/// Goes on from one place to another with what is held.
pub fn carry<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    for step in 1..=12_u8 {
        let part = f32::from(step) / 12.0;
        let x = from.0 + (to.0 - from.0) * part;
        let y = from.1 + (to.1 - from.1) * part;
        rt.pointer_move(x, y);
        rt.frame(1.0 / 60.0);
    }
    settle(rt);
}

pub fn drag<A: 'static>(rt: &mut Runtime<A>, from: (f32, f32), to: (f32, f32)) {
    hold(rt, from, to);
    rt.pointer_up(to.0, to.1);
    settle(rt);
}

pub fn letter<A: 'static>(rt: &mut Runtime<A>, sign: &str) {
    press(rt, Key::Text(sign.to_owned()));
}

pub fn secondary<A: 'static>(rt: &mut Runtime<A>, (x, y): (f32, f32)) {
    rt.pointer_move(x, y);
    rt.secondary_down(x, y);
    rt.secondary_up(x, y);
    settle(rt);
}

/// All that was said to a screen reader since the last question.
pub fn said<A: 'static>(rt: &mut Runtime<A>) -> String {
    let all = rt.take_announcements();
    all.into_iter().map(|(words, _)| words + "\n").collect()
}

/// Everything about a part but its colors: a mark that is told by color alone does not change it.
pub fn look_without_color<A: 'static>(rt: &Runtime<A>, [x, y, w, h]: [f32; 4]) -> Vec<String> {
    let inside = |e: &ElementInfo| {
        let (left, top) = middle(e.rect);
        left >= x && left <= x + w && top >= y && top <= y + h && e.rect[2] <= w + 2.0
    };
    let all = rt
        .elements()
        .into_iter()
        .filter(|e| is_seen(e) && inside(e));
    all.map(|e| {
        let weight = e.text_style.as_ref().map(|s| format!("{s:?}"));
        let border = e.border_color.is_some();
        let filled = e.effective_fill.is_some();
        let [_, _, w, h] = e.rect.map(f32::round);
        format!(
            "{} {:?} {:?} {w} {h} {} {border} {filled} {weight:?}",
            e.role, e.text, e.accessible_name, e.radius
        )
    })
    .collect()
}

/// Every button that is seen is large enough for a finger.
pub fn assert_fingers_fit<A: 'static>(rt: &Runtime<A>) {
    let all = rt
        .elements()
        .into_iter()
        .filter(|e| e.role == "button" && is_seen(e));
    let mut count = 0;
    for button in all {
        let [_, _, width, height] = button.rect;
        assert!(
            width >= 43.9 && height >= 43.9,
            "{} is {width} by {height}",
            name(&button)
        );
        count += 1;
    }
    assert!(count > 0, "no button is there");
}
