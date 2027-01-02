//! `live-charts@v1`: the toggle, its key, events and announcements, and the readout (J1 to J5).

use rune_kit_extended::model::chart::{Live, Period};
use rune_kit_extended::rune::a11y::Role;
use rune_kit_extended::rune::{Cx, El, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::charts::{
    ChartEvent, ChartState, FinancialChart, FinancialEvent, FinancialState,
};
use rune_kit_extended::view::messages::Messages;
use rune_kit_extended::view::stories::stories;

use crate::common::{
    ChartHost, Host, announced, area, at, close, drag, fact, id, named, only, open_chart, open_kit,
    open_with, place_in, point_at, press_at, shown, shown_in, taken, there, turn, win,
};
use crate::financial_charts::{period, prices};
use crate::live_charts::{ramp, ramp_from};
use crate::support::{click, press, settle, tab_to, type_text};

const SIZE: (f32, f32) = (640.0, 400.0);
const FOLLOW: &str = "c/toolbar/follow";

fn texts() -> Messages {
    Messages::default()
}

/// A live chart of 101 samples that shows the last 20 units.
fn open() -> Runtime<ChartHost> {
    let mut rt = open_chart(ramp(100), SIZE);
    rt.state.chart.go_live(Live::new().span(20.0)).unwrap();
    settle(&mut rt);
    let _ = announced(&mut rt);
    rt
}

fn append(rt: &mut Runtime<ChartHost>, first: u32, last: u32) {
    rt.state
        .chart
        .append(&id("a"), &ramp_from(first, last))
        .unwrap();
    settle(rt);
}

fn paused_new(count: usize) -> String {
    texts()
        .live_paused_new
        .replace("{count}", &count.to_string())
}

/// How often a text was announced since the last call.
fn times<A: 'static>(rt: &mut Runtime<A>, text: &str) -> usize {
    announced(rt).iter().filter(|t| t.as_str() == text).count()
}

/// `LIV-050`, `LIV-010`, `LIV-051`, J1.1: batches arrive, the window follows, and nothing is announced.
#[test]
fn liv050_arriving_data_announce_nothing() {
    let mut rt = open();
    let about = named(&rt, "Sales").description;
    for first in [101, 111, 121] {
        append(&mut rt, first, first + 9);
        assert_eq!(announced(&mut rt), Vec::<String>::new());
    }
    close(rt.state.chart.plot().viewport().x.end(), 130.0, 1e-9);
    assert!(taken(&mut rt).is_empty());
    assert_eq!(
        named(&rt, "Sales").description,
        about,
        "it changes with an action only"
    );
    click(&mut rt, FOLLOW);
    assert_ne!(
        named(&rt, "Sales").description,
        about,
        "130 is the last value now"
    );
}

/// `LIV-013`, `LIV-015`, `LIV-052`, J2.2, J2.4: the toggle and `F` switch, with one event and one
/// announcement each, and say how many samples are new.
#[test]
fn liv013_the_toggle_and_its_key_switch_following() {
    let mut rt = open();
    let toggle = fact(&rt, FOLLOW);
    assert_eq!((toggle.role, toggle.toggled), (Role::Button, Some(true)));
    assert_eq!(toggle.name, texts().live_follow);
    click(&mut rt, FOLLOW);
    assert_eq!(only(&mut rt), ChartEvent::FollowChanged(false));
    assert!(!rt.state.chart.follows());
    assert_eq!(times(&mut rt, &texts().live_paused_said), 1);
    let toggle = fact(&rt, FOLLOW);
    assert_eq!(
        (toggle.toggled, toggle.name),
        (Some(false), texts().live_paused)
    );
    let view = rt.state.chart.plot().viewport();
    append(&mut rt, 101, 112);
    assert_eq!(rt.state.chart.plot().viewport(), view);
    assert_eq!(fact(&rt, FOLLOW).name, paused_new(12));
    assert!(shown(&rt).contains(&paused_new(12)));
    assert_eq!(announced(&mut rt), Vec::<String>::new());
    tab_to(&mut rt, "c/plot");
    let _ = announced(&mut rt);
    type_text(&mut rt, "f");
    assert_eq!(only(&mut rt), ChartEvent::FollowChanged(true));
    assert_eq!(times(&mut rt, &texts().live_following_said), 1);
    close(rt.state.chart.plot().viewport().x.end(), 112.0, 1e-9);
    type_text(&mut rt, "f");
    assert_eq!(only(&mut rt), ChartEvent::FollowChanged(false));
}

/// `LIV-013`: a chart that is not live has no toggle.
#[test]
fn liv013_only_a_live_chart_has_the_toggle() {
    let mut rt = open_chart(ramp(10), SIZE);
    assert!(!there(&rt, FOLLOW));
    append(&mut rt, 11, 12);
    assert!(there(&rt, FOLLOW));
}

/// `LIV-012`, `LIV-015`, `LIV-052`, J2.1: zooming into an old part pauses, with the event of the zoom only and
/// one announcement.
#[test]
fn liv012_zooming_away_from_the_end_pauses() {
    let mut rt = open();
    click(&mut rt, "c/toolbar/zoom-in");
    let view = rt.state.chart.plot().viewport();
    assert_eq!(only(&mut rt), ChartEvent::ViewportChanged(view));
    assert!(!rt.state.chart.follows());
    assert_eq!(times(&mut rt, &texts().live_paused_said), 1);
    // J2.4: back at the end with the width of the zoom.
    append(&mut rt, 101, 120);
    tab_to(&mut rt, "c/plot");
    type_text(&mut rt, "f");
    let x = rt.state.chart.plot().viewport().x;
    close(x.end(), 120.0, 1e-9);
    close(x.end() - x.start(), view.x.end() - view.x.start(), 1e-6);
}

/// `LIV-012`: pointing, selecting and steps within the window do not pause; a step out of it does.
#[test]
fn liv012_reading_at_the_end_does_not_pause() {
    let mut rt = open();
    let [x, y, width, height] = area(&rt);
    point_at(&mut rt, x + width / 2.0, y + height / 2.0);
    click(&mut rt, "c/toolbar/select");
    drag(
        &mut rt,
        (x + width * 0.3, y + height / 2.0),
        (x + width * 0.6, y + height / 2.0),
    );
    tab_to(&mut rt, "c/plot");
    press(&mut rt, Key::End);
    press(&mut rt, Key::Left);
    assert!(rt.state.chart.follows());
    let _ = taken(&mut rt);
    press(&mut rt, Key::Home);
    assert!(!rt.state.chart.follows());
    assert!(matches!(only(&mut rt), ChartEvent::ViewportChanged(_)));
}

/// `LIV-017`, `LIV-015`, J2.4: panning back to the end follows again, also after a pause by the toggle.
#[test]
fn liv017_returning_to_the_end_follows_again() {
    let mut rt = open();
    let [x, y, width, height] = area(&rt);
    let (near, far) = (
        (x + width * 0.3, y + height / 2.0),
        (x + width * 0.7, y + height / 2.0),
    );
    drag(&mut rt, near, far);
    assert!(!rt.state.chart.follows());
    assert!(matches!(only(&mut rt), ChartEvent::ViewportChanged(_)));
    let _ = announced(&mut rt);
    drag(&mut rt, far, (near.0 - 30.0, near.1));
    assert!(rt.state.chart.follows());
    assert!(matches!(only(&mut rt), ChartEvent::ViewportChanged(_)));
    assert_eq!(times(&mut rt, &texts().live_following_said), 1);

    click(&mut rt, FOLLOW);
    assert!(!rt.state.chart.follows());
    // Zooming out about the middle goes beyond the last sample.
    let _ = taken(&mut rt);
    click(&mut rt, "c/toolbar/zoom-out");
    assert!(rt.state.chart.follows());
    assert!(matches!(only(&mut rt), ChartEvent::ViewportChanged(_)));
}

/// `LIV-014`, `LIV-015`: "Show all" shows all and follows; with all in view already it reports the switch.
#[test]
fn liv014_show_all_follows() {
    let mut rt = open();
    click(&mut rt, "c/toolbar/zoom-in");
    let _ = taken(&mut rt);
    click(&mut rt, "c/toolbar/all");
    let view = rt.state.chart.plot().viewport();
    assert!(rt.state.chart.follows() && view.x.start() <= 0.0);
    assert_eq!(only(&mut rt), ChartEvent::ViewportChanged(view));
    click(&mut rt, FOLLOW);
    let _ = taken(&mut rt);
    click(&mut rt, "c/toolbar/all");
    assert!(rt.state.chart.follows());
    assert_eq!(rt.state.chart.plot().viewport(), view);
    assert_eq!(only(&mut rt), ChartEvent::FollowChanged(true));
}

/// `LIV-031`, J3.1: a readout stays on its sample while data arrive, and closes when that leaves the window.
#[test]
fn liv031_the_readout_stays_on_its_sample() {
    let mut rt = open();
    let view = rt.state.chart.plot().viewport();
    let (x, y) = place_in(area(&rt), view, 95.0, 95.0);
    point_at(&mut rt, x, y);
    assert!(shown_in(&rt, "c/tooltip").contains("95"));
    append(&mut rt, 101, 105);
    let words = shown_in(&rt, "c/tooltip");
    assert!(words.contains("95") && !words.contains("100"), "{words}");
    // The next move names what is there now. The window went on by 5, so this place is at 100.
    point_at(&mut rt, x + 1.0, y);
    let words = shown_in(&rt, "c/tooltip");
    assert!(words.contains("100") && !words.contains("95"), "{words}");
    append(&mut rt, 106, 140);
    assert!(!there(&rt, "c/tooltip"), "100 is before 120");
}

/// `LIV-030`, J3.1: the current item stays too, with its readout.
#[test]
fn liv030_the_current_item_of_the_view_stays() {
    let mut rt = open();
    tab_to(&mut rt, "c/plot");
    press(&mut rt, Key::End);
    press(&mut rt, Key::Left);
    append(&mut rt, 101, 103);
    let index = rt.state.chart.plot().current().unwrap().index;
    assert_eq!(
        rt.state.chart.spec().all_series()[0].samples[index],
        at(99.0, 99.0)
    );
    press(&mut rt, Key::Enter);
    let wanted = ChartEvent::Activated {
        series: id("a"),
        index: 99,
        sample: at(99.0, 99.0),
    };
    assert_eq!(only(&mut rt), wanted);
}

/// `LIV-053`: with German texts in the `Kit` the toggle and the announcements are German.
#[test]
fn liv053_all_texts_come_from_the_kit() {
    let german = Messages::german();
    let mut rt = open_kit(ramp(20), Kit::neutral(false).with_ext(german.clone()), SIZE);
    append(&mut rt, 21, 22);
    assert_eq!(fact(&rt, FOLLOW).name, german.live_follow);
    let _ = announced(&mut rt);
    click(&mut rt, FOLLOW);
    assert_eq!(times(&mut rt, &german.live_paused_said), 1);
    assert_eq!(fact(&rt, FOLLOW).name, german.live_paused);
    append(&mut rt, 23, 25);
    assert_eq!(
        fact(&rt, FOLLOW).name,
        german.live_paused_new.replace("{count}", "3")
    );
    click(&mut rt, FOLLOW);
    assert_eq!(times(&mut rt, &german.live_following_said), 1);
}

type F = Host<FinancialState, FinancialEvent>;

fn shares(s: &F, _: &mut Cx<F>) -> El {
    let chart = FinancialChart::new(|h: &F| &h.chart, |h: &mut F| &mut h.chart)
        .on_event(|h: &mut F, event, _| h.log.push(event))
        .build(s, &s.kit);
    col().w_full().h_full().child(chart)
}

fn day(n: i64) -> Period {
    period(n, [20.0, 21.0, 19.0, 20.0], Some(10.0))
}

/// `LIV-044`: periods are grouped as far as those held ask for it. 3,000 have no slot of 7 points each, the
/// last 30 have.
#[test]
fn liv044_the_grouping_is_that_of_the_periods_held() {
    let state = FinancialState::new("f", prices((0..3000).map(day).collect())).unwrap();
    let mut rt = open_with(Host::new(state), shares, SIZE);
    let _ = rt.state.chart.show_all();
    settle(&mut rt);
    assert!(rt.state.chart.grouping() > 1);
    rt.state.chart.set_history(Some(30)).unwrap();
    let _ = rt.state.chart.show_all();
    settle(&mut rt);
    assert_eq!(rt.state.chart.shown_periods(), Some((0, 29)));
    assert_eq!(rt.state.chart.grouping(), 1);
}

/// `LIV-042`, `LIV-041`, `LIV-052`, J5.1: the toggle and `F` of a financial chart, and a change of the window
/// that ends the pause.
#[test]
fn liv042_a_financial_chart_has_the_same_toggle() {
    let key = "f/toolbar/follow";
    let mut state = FinancialState::new("f", prices((0..40).map(day).collect())).unwrap();
    state.set_history(Some(100)).unwrap();
    let mut rt = open_with(Host::new(state), shares, SIZE);
    assert_eq!(fact(&rt, key).toggled, Some(true));
    let _ = announced(&mut rt);
    click(&mut rt, key);
    assert_eq!(only(&mut rt), FinancialEvent::FollowChanged(false));
    assert_eq!(times(&mut rt, &texts().live_paused_said), 1);
    let before = rt.state.chart.shown_periods();
    rt.state.chart.update(&[day(40), day(41), day(41)]).unwrap();
    settle(&mut rt);
    assert_eq!(rt.state.chart.shown_periods(), before);
    assert_eq!(fact(&rt, key).name, paused_new(2));
    assert_eq!(announced(&mut rt), Vec::<String>::new());
    tab_to(&mut rt, "f/plot");
    type_text(&mut rt, "f");
    assert_eq!(only(&mut rt), FinancialEvent::FollowChanged(true));
    assert_eq!(rt.state.chart.shown_periods().unwrap().1, 41);
    // Away from the end it pauses, with the event of the change only.
    assert!(rt.state.chart.show_periods(32, 41));
    settle(&mut rt);
    press(&mut rt, Key::PageUp);
    assert!(matches!(
        only(&mut rt),
        FinancialEvent::ViewportChanged { .. }
    ));
    assert!(!rt.state.chart.follows());
    // After a pause by the toggle, a change that ends at the last period follows again.
    press(&mut rt, Key::PageDown);
    let _ = taken(&mut rt);
    assert!(rt.state.chart.follows());
    type_text(&mut rt, "f");
    let _ = taken(&mut rt);
    assert!(!rt.state.chart.follows());
    type_text(&mut rt, "-");
    assert!(matches!(
        only(&mut rt),
        FinancialEvent::ViewportChanged { .. }
    ));
    assert!(rt.state.chart.follows());
}

/// `LIV-011`, `LIV-012`: the wheel away from the end pauses, and the window then stays exactly.
#[test]
fn liv011_the_window_of_the_user_stays() {
    let mut rt = open();
    let [x, y, width, height] = area(&rt);
    let place = (x + width * 0.2, y + height / 2.0);
    press_at(&mut rt, place.0, place.1);
    let _ = taken(&mut rt);
    turn(&mut rt, place, 100.0, Mods::default());
    assert!(matches!(only(&mut rt), ChartEvent::ViewportChanged(_)));
    assert!(!rt.state.chart.follows());
    let view = rt.state.chart.plot().viewport();
    append(&mut rt, 101, 150);
    assert_eq!(rt.state.chart.plot().viewport(), view);
    assert_eq!(rt.state.chart.unseen(), 50);
}

/// `LIV-010`: what the host changed before the first append is kept in the view as well.
#[test]
fn liv010_the_view_keeps_a_window_of_the_host() {
    let mut chart = ChartState::new("c", ramp(50)).unwrap();
    assert!(chart.plot_mut().set_x_window(win(10.0, 20.0)));
    let spec = chart.spec().clone();
    let mut rt = open_chart(spec, SIZE);
    rt.state.chart = chart;
    settle(&mut rt);
    append(&mut rt, 51, 60);
    assert_eq!(rt.state.chart.plot().viewport().x, win(10.0, 20.0));
    assert_eq!(fact(&rt, FOLLOW).name, paused_new(10));
}

/// `view_stories.ids`: the contract names this identity.
#[test]
fn liv013_the_story_has_its_identity() {
    assert!(stories().iter().any(|s| s.id == "charts.chart.live"));
}

/// `LIV-015`: the toggle and the key report one `FollowChanged`; a zoom that switches reports only itself.
#[test]
fn liv015_a_switch_reports_one_event() {
    let mut rt = open();
    tab_to(&mut rt, "c/plot");
    type_text(&mut rt, "f");
    assert_eq!(taken(&mut rt), [ChartEvent::FollowChanged(false)]);
    type_text(&mut rt, "f");
    assert_eq!(taken(&mut rt), [ChartEvent::FollowChanged(true)]);
    press(&mut rt, Key::PageUp);
    let view = rt.state.chart.plot().viewport();
    assert_eq!(taken(&mut rt), [ChartEvent::ViewportChanged(view)]);
    assert!(!rt.state.chart.follows());
    press(&mut rt, Key::PageDown);
    let view = rt.state.chart.plot().viewport();
    assert_eq!(taken(&mut rt), [ChartEvent::ViewportChanged(view)]);
    assert!(rt.state.chart.follows());
}

/// `LIV-051`: the description stays while data arrive, paused or not, and is up to date after a switch.
#[test]
fn liv051_the_description_changes_with_actions_only() {
    let mut rt = open();
    click(&mut rt, FOLLOW);
    let paused = named(&rt, "Sales").description;
    append(&mut rt, 101, 777);
    assert_eq!(named(&rt, "Sales").description, paused);
    click(&mut rt, FOLLOW);
    let now = named(&rt, "Sales").description;
    assert!(now.contains("777") && !paused.contains("777"), "{now}");
}

/// `LIV-052`: each switch is announced once, and the toggle is a button with its state.
#[test]
fn liv052_each_switch_is_announced_once() {
    let mut rt = open();
    for (on, text) in [
        (false, texts().live_paused_said),
        (true, texts().live_following_said),
    ] {
        click(&mut rt, FOLLOW);
        assert_eq!(times(&mut rt, &text), 1);
        let toggle = fact(&rt, FOLLOW);
        assert_eq!((toggle.role, toggle.toggled), (Role::Button, Some(on)));
        append(&mut rt, 200, 210);
        assert_eq!(times(&mut rt, &text), 0);
    }
}

/// `LIV-012`, `LIV-011`, `LIV-016`, `LIV-017`, J2 at a stretch: an old part stays in view until the history
/// drops it; then `F` and panning lead back to the end.
#[test]
fn liv016_journey_two_keeps_a_view() {
    let mut rt = open_chart(ramp(100), SIZE);
    rt.state.chart.go_live(Live::new().history(101)).unwrap();
    settle(&mut rt);
    let _ = announced(&mut rt);
    tab_to(&mut rt, "c/plot");
    press(&mut rt, Key::Home);
    for _ in 0..3 {
        type_text(&mut rt, "+");
    }
    assert!(!rt.state.chart.follows());
    assert_eq!(times(&mut rt, &texts().live_paused_said), 1);
    let view = rt.state.chart.plot().viewport();
    let width = view.x.end() - view.x.start();
    assert!(view.x.end() < 50.0, "{view:?}");
    // 200 to 300 are kept: nothing of the view is left.
    append(&mut rt, 101, 300);
    let x = rt.state.chart.plot().viewport().x;
    close(x.start(), 200.0, 1e-6);
    close(x.end() - x.start(), width, 1e-6);
    assert!(!rt.state.chart.follows());
    assert_eq!(fact(&rt, FOLLOW).name, paused_new(200));
    let _ = taken(&mut rt);
    type_text(&mut rt, "f");
    assert_eq!(only(&mut rt), ChartEvent::FollowChanged(true));
    let x = rt.state.chart.plot().viewport().x;
    close(x.end(), 300.0, 1e-6);
    close(x.end() - x.start(), width, 1e-6);
    press(&mut rt, Key::PageUp);
    assert!(!rt.state.chart.follows());
    press(&mut rt, Key::PageDown);
    assert!(rt.state.chart.follows());
}
