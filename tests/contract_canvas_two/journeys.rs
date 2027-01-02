//! The journeys of the contract that these requirements belong to, each in one window: `CJ5`, `CJ7` and
//! `CJ8`. The page `whiteboard` of the gallery is not tested here, only the canvas itself.

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::canvas::{
    Arrangement, Canvas, ClusterBy, Form, Hue, Object, Poker, PokerChange, RemarkAct, RemarkNote,
    Session, SessionChange, Template, TemplateWords, TimerRun, cluster_out,
};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::rune::{Key, Runtime};
use rune_kit_extended::view::canvas::{
    CanvasCommand, CanvasEvent, CanvasPanel, CanvasState, CreateItem,
};
use rune_kit_extended::view::messages::{
    CanvasPokerMessages, CanvasPresenceMessages, CanvasSlidesMessages, CanvasVoteMessages,
};

use crate::poker::value;
use crate::presence::{goes, spot_at};
use crate::rig::{
    App, CTRL, act, canvas, controls, drawing, edit, hold, id, middle, named, note, people,
    press_at, shows, spot, spots, with_toolbar,
};
use crate::sessions::MINUTE;
use crate::support::{press, press_with, settle, type_text};

/// `CNV-285`, `CNV-293`, `CNV-330`, `CJ5`: a template from the panel, another color, and its frame presented.
#[test]
fn cnv285_cnv293_cj5_from_a_template_to_a_presentation() {
    let mut state = CanvasState::new(Canvas::new());
    state.set_people(people("ada"));
    let mut rt = with_toolbar(state);
    edit(&mut rt, |s| {
        let item = CreateItem::Template(Template::Swot);
        s.create(item, &TemplateWords::default(), None).unwrap();
    });
    assert!(canvas(&rt).elements().len() > 1);
    assert!(!rt.state.state.chosen().is_empty());
    let filled = canvas(&rt)
        .elements()
        .find(|e| !matches!(e.form, Form::Frame(_)));
    let filled = filled.unwrap().id.clone();
    edit(&mut rt, |s| {
        s.choose([filled.clone()]);
        s.edit(|c| {
            c.change(std::slice::from_ref(&filled), |e| {
                e.look.fill = Some(named(Hue::Green))
            })
        });
    });
    let look = canvas(&rt).get(&filled).unwrap().look.fill;
    assert_eq!(look, Some(named(Hue::Green)));
    let has_frame = canvas(&rt)
        .elements()
        .any(|e| matches!(e.form, Form::Frame(_)));
    if !has_frame {
        edit(&mut rt, |s| {
            s.run(CanvasCommand::ChooseAll);
            s.run(CanvasCommand::FrameAround);
        });
    }
    let words = CanvasSlidesMessages::default();
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Slides, true));
    act(&mut rt, &words.present);
    assert!(shows(&mut rt, &words.laser) || !controls(&rt, &words.laser).is_empty());
    press(&mut rt, Key::Escape);
    assert!(
        controls(&rt, &words.laser).is_empty(),
        "the presentation is over"
    );
}

fn hears(rt: &mut Runtime<App>, who: &str, change: &PokerChange) {
    let who = id(who);
    edit(rt, |s| {
        s.apply_poker(change, &who).unwrap();
    });
}

fn sent(rt: &Runtime<App>) -> Vec<PokerChange> {
    let all = rt.state.events.iter().filter_map(|e| match e {
        CanvasEvent::Poker(change) => Some(change.clone()),
        _ => None,
    });
    all.collect()
}

/// `CNV-311`, `CNV-315`, `CNV-361`, `CNV-363`, `CNV-369`, `CJ7`: notes, a conversation with an answer, and an estimate.
#[test]
fn cnv311_cnv361_cj7_look_back_with_a_team() {
    let mut state = CanvasState::new(Canvas::new());
    state.set_people(people("ada"));
    assert!(state.put_lines("Good start\nLate tests\nNice team", false));
    let ids: Vec<Id> = state.canvas().elements().map(|e| e.id.clone()).collect();
    assert_eq!(ids.len(), 3);
    state.edit(|c| {
        cluster_out(c, &ids, ClusterBy::Color, Arrangement::Column, 20.0);
    });
    state.choose([ids[1].clone()]);
    let mut rt = with_toolbar(state);
    press(&mut rt, Key::Text("c".into()));
    type_text(&mut rt, "Why so late?");
    press_with(&mut rt, Key::Enter, CTRL);
    let remarks = rt.state.state.remarks();
    assert_eq!(remarks.threads().len(), 1);
    let thread = remarks.threads()[0].id().clone();
    let answer = RemarkAct::Answer(
        thread,
        RemarkNote {
            id: id("answer"),
            name: "Ben Okafor".into(),
            text: "The machine was broken".into(),
            when: None,
        },
    );
    let answer = remarks.change(answer);
    edit(&mut rt, |s| {
        assert!(s.apply_remark(&answer, &id("ben")).unwrap());
        s.set_panel(CanvasPanel::Remarks, true);
    });
    assert!(shows(&mut rt, "Why so late?") && shows(&mut rt, "The machine was broken"));

    let words = CanvasPokerMessages::default();
    edit(&mut rt, |s| {
        s.choose([ids[1].clone()]);
        s.set_panel(CanvasPanel::Poker, true);
    });
    act(&mut rt, &words.start);
    let mut ben = Poker::new();
    for change in sent(&rt) {
        ben.apply(&change, &id("ada"), &id("ben")).unwrap();
    }
    let chose = ben.choose(&id("ben"), Some(value("8"))).unwrap();
    hears(&mut rt, "ben", &chose);
    edit(&mut rt, |s| {
        assert!(s.poker().round().unwrap().has_chosen(&id("ben")))
    });
    let reveal: Vec<_> = ben.reveal(&id("ben"));
    for change in &reveal {
        hears(&mut rt, "ben", change);
    }
    let round = rt.state.state.poker().round().unwrap();
    assert!(round.is_revealed());
    assert_eq!(round.summary().middle, Some(value("8")));
    assert!(round.summary().agreed);
}

fn other(rt: &mut Runtime<App>, who: &str, f: impl Fn(&Session, &Id) -> Option<SessionChange>) {
    let who = id(who);
    let change = f(rt.state.state.session(), &who).expect("a change");
    edit(rt, |s| assert!(s.apply_session(&change, &who)));
}

/// `CNV-306` to `CNV-308`, `CNV-340` to `CNV-353`, `CNV-370` to `CNV-380`, `CJ8`: others on the board, a vote with a timer, and a card that lands on a Kanban board.
#[test]
fn cnv340_cnv370_cj8_work_on_one_board_together() {
    let notes = [
        note("n1", "Idea one", [3_000.0, 0.0]),
        note("n2", "Idea two", [3_000.0, 300.0]),
    ];
    let mut state = CanvasState::new(drawing(notes));
    state.share(id("one"));
    state.set_people(people("ada"));
    state.set_now(Instant::from_millis(MINUTE).unwrap());
    let mut rt = with_toolbar(state);
    goes(&mut rt, "ben", spot_at([3_100.0, 260.0]), 1.0);
    assert!(!spots(&rt, "Ben Okafor").is_empty());
    edit(&mut rt, |s| s.hide_others(true));
    assert!(rt.state.state.others_are_hidden());
    edit(&mut rt, |s| {
        s.hide_others(false);
        assert!(s.follow(Some(&id("ben"))));
    });
    assert!(!controls(&rt, &CanvasPresenceMessages::default().stop).is_empty());
    edit(&mut rt, |s| {
        s.follow(None);
        s.show_all();
        s.choose([]);
        s.set_panel(CanvasPanel::Session, true);
    });

    let words = CanvasVoteMessages::default();
    act_first(&mut rt, &words.start_minutes);
    assert!(matches!(
        rt.state.state.session().timer.run(),
        TimerRun::Until(_)
    ));
    act(&mut rt, &words.start);
    act_first(&mut rt, &words.vote);
    other(&mut rt, "ben", |s, who| {
        let change = s.votes.cast(who, &id("n2"), true, |_| true);
        change.map(SessionChange::Vote)
    });
    act(&mut rt, &words.end);
    let result = rt.state.state.session().votes.result();
    assert_eq!(result.iter().map(|c| c.votes).sum::<u32>(), 2);
    assert!(shows(&mut rt, &words.result));
    act(&mut rt, &words.close_result);
    edit(&mut rt, |s| s.set_panel(CanvasPanel::Session, false));

    land_on_a_kanban_board(&mut rt);
}

/// Presses the first button of this kind that is not off.
fn act_first(rt: &mut Runtime<App>, name: &str) {
    let all = controls(rt, name);
    let free = all.iter().find(|c| !c.disabled).expect(name);
    press_at(rt, free.middle());
}

fn land_on_a_kanban_board(rt: &mut Runtime<App>) {
    edit(rt, |s| {
        let item = CreateItem::Template(Template::Kanban);
        s.create(item, &TemplateWords::default(), Some([1_000.0, 500.0]))
            .unwrap();
        s.choose([]);
        s.show_all();
    });
    let count = |rt: &Runtime<App>| {
        let all = canvas(rt).elements().filter_map(|e| match &e.form {
            Form::Object(object) => match &**object {
                Object::Records(list) => {
                    let first = list.name_of(&list.records()[0]).to_owned();
                    Some((first, list.records().len()))
                }
                _ => None,
            },
            _ => None,
        });
        let mut found: Vec<_> = all.collect();
        assert_eq!(found.len(), 1, "the board");
        found.remove(0)
    };
    let (first, before) = count(rt);
    let (from, to) = (middle(spot(rt, "Idea one")), middle(spot(rt, &first)));
    hold(rt, from, to);
    assert_eq!(count(rt).1, before);
    rt.pointer_up(to.0, to.1);
    settle(rt);
    assert_eq!(count(rt).1, before + 1);
    assert!(canvas(rt).get(&id("n1")).is_none());
    assert!(
        !spots(rt, "Idea one").is_empty(),
        "the card shows on the board"
    );
}
