//! Headless tests of the timer, votings and hidden notes on a canvas. They also write pictures to
//! `target/gallery/canvas-votes/`.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "canvas")]

use std::path::Path;

use rune::render::cpu_boot::{CpuPainter, Scene, Target, attach_text};
use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, col};
use rune_kit_extended::model::base::{Id, People, Person};
use rune_kit_extended::model::canvas::{
    Canvas, CanvasColor, Element, Form, Hue, Note, Object, Session, SessionChange,
};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::canvas::{
    CanvasCommand, CanvasEvent, CanvasPanel, CanvasState, CanvasView,
};
use rune_kit_extended::view::messages::german;

const WIDE: (f32, f32) = (1200.0, 800.0);
const NARROW: (f32, f32) = (360.0, 760.0);
const START: i64 = 1_800_000_000_000;
const TEXTS: [&str; 4] = [
    "Answer customers on the same day",
    "Shorter meetings",
    "One list for all parcels",
    "A second printer",
];

struct App {
    canvas: CanvasState,
    sent: Vec<SessionChange>,
    kit: Kit,
    size: (f32, f32),
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let view = CanvasView::new(
        "c",
        "Retrospective",
        |a: &App| &a.canvas,
        |a: &mut App| &mut a.canvas,
    );
    let view = view
        .on_event(|a, event, _| {
            if let CanvasEvent::Session(change) = event {
                a.sent.push(change);
            }
        })
        .build(app, &app.kit);
    let (w, h) = app.size;
    col().size(w, h).fill(app.kit.c.page).child(view)
}

fn settle(rt: &mut Runtime<App>) {
    for dt in [1.0 / 60.0, 1.0 / 60.0, 1.0, 1.0, 1.0 / 60.0] {
        rt.frame(dt);
    }
}

fn id(name: &str) -> Id {
    Id::new(name)
}

fn note(name: &str, text: &str, at: [f32; 2], hue: Hue) -> Element {
    let form = Form::Object(Box::new(Object::Note(Note::new(text))));
    let mut element = Element::new(id(name), form, [at[0], at[1], 200.0, 200.0]);
    element.look.fill = Some(CanvasColor::Named(hue));
    element
}

fn wall() -> Canvas {
    let mut canvas = Canvas::new();
    let hues = [Hue::Yellow, Hue::Green, Hue::Blue, Hue::Violet];
    for (at, (text, hue)) in TEXTS.into_iter().zip(hues).enumerate() {
        let place = [(at % 2) as f32 * 260.0, (at / 2) as f32 * 260.0];
        let note = note(&format!("n{at}"), text, place, hue);
        canvas.add(note).unwrap();
    }
    canvas
}

fn open(kit: Kit, size: (f32, f32)) -> Runtime<App> {
    let mut canvas = CanvasState::new(wall());
    let people = [("ada", "Ada Brandt"), ("ben", "Ben"), ("cy", "Cy Okafor")];
    let people = people.map(|(name, long)| Person::new(id(name), long));
    canvas.set_people(People::new(id("ada"), people.into()).unwrap());
    canvas.set_now(Instant::from_millis(START).unwrap());
    let env = Env::new(kit.dark, 2.0);
    let sent = Vec::new();
    let app = App {
        canvas,
        sent,
        kit,
        size,
    };
    let mut rt = Runtime::new(app, view, size, env);
    rt.set_srgb_blend(true);
    attach_text(&mut rt.text.atlas);
    settle(&mut rt);
    rt.invalidate();
    settle(&mut rt);
    rt
}

fn light() -> Runtime<App> {
    open(Kit::neutral(false), WIDE)
}

fn tree(rt: &Runtime<App>) -> String {
    rt.accessibility_json().to_string()
}

fn click(rt: &mut Runtime<App>, key: &str) {
    assert!(rt.find(key).is_some(), "{key} is not there: {}", tree(rt));
    // The panel below a narrow drawing scrolls.
    if key.starts_with("c/session/") {
        rt.update(|_, tx| tx.scroll_into_view_in("c/session", key));
        settle(rt);
    }
    rt.click(key);
    settle(rt);
}

fn press(rt: &mut Runtime<App>, key: Key, shift: bool) {
    let mods = Mods {
        shift,
        ..Mods::default()
    };
    rt.key(KeyEvent { key, mods });
    settle(rt);
}

fn change(rt: &mut Runtime<App>, f: impl FnOnce(&mut CanvasState)) {
    f(&mut rt.state.canvas);
    rt.invalidate();
    settle(rt);
}

fn later(rt: &mut Runtime<App>, seconds: i64) {
    let now = rt.state.canvas.now().unwrap().millis() + seconds * 1_000;
    change(rt, |canvas| {
        canvas.set_now(Instant::from_millis(now).unwrap())
    });
}

fn panel(rt: &mut Runtime<App>) {
    change(rt, |canvas| {
        canvas.run(CanvasCommand::Panel(CanvasPanel::Session));
    });
}

/// Another person, who knows what was sent to them.
struct Other {
    who: Id,
    session: Session,
}

impl Other {
    fn of(who: &str, rt: &Runtime<App>) -> Other {
        let mut session = Session::default();
        for (who, change) in rt.state.canvas.session().recap() {
            session.apply(&change, &who);
        }
        Other {
            who: id(who),
            session,
        }
    }

    fn vote(&mut self, rt: &mut Runtime<App>, element: &str) {
        let cast = self
            .session
            .votes
            .cast(&self.who, &id(element), true, |_| true);
        let cast = SessionChange::Vote(cast.unwrap());
        self.session.apply(&cast, &self.who);
        // It goes through the network as a text.
        let cast = SessionChange::from_text(&cast.to_text()).unwrap();
        change(rt, |canvas| {
            assert!(canvas.apply_session(&cast, &self.who));
        });
    }
}

// The rule against file access protects the library; a test may write its pictures.
#[allow(clippy::disallowed_methods)]
fn save(rt: &mut Runtime<App>, name: &str) {
    let points = rt.state.size;
    let size = (points.0 as u32 * 2, points.1 as u32 * 2);
    let mut painter = CpuPainter::new(2);
    let _ = painter.fill_masks(&mut rt.text.atlas);
    let atlas = &rt.text.atlas;
    let scene = Scene::new(&rt.instances, atlas, &rt.images, size, rt.clear_color())
        .srgb_blend(true)
        .fade_stops(rt.fade_stops())
        .spatial_nodes(rt.spatial_nodes());
    let mut pixels = vec![0_u8; (size.0 * size.1 * 4) as usize];
    let _ = painter.paint(&scene, &mut Target::new(&mut pixels, size.0, size.1));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gallery/canvas-votes");
    let png = rune::image::encode_png_rgba8(size.0, size.1, &pixels).unwrap();
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("{name}.png")), png).unwrap();
}

fn story(kit: Kit, size: (f32, f32), name: &str) {
    let mut rt = open(kit, size);
    panel(&mut rt);
    save(&mut rt, &format!("{name}-1-begin"));
    click(&mut rt, "c/session/start/5");
    click(&mut rt, "c/session/open/1");
    click(&mut rt, "c/session/vote");
    later(&mut rt, 42);
    let [mut ben, mut cy] = ["ben", "cy"].map(|who| Other::of(who, &rt));
    for element in ["n0", "n0", "n2"] {
        ben.vote(&mut rt, element);
    }
    cy.vote(&mut rt, "n0");
    click(&mut rt, "c/session/votes/n2/more");
    click(&mut rt, "c/session/votes/n1/more");
    save(&mut rt, &format!("{name}-2-vote"));
    later(&mut rt, 300);
    click(&mut rt, "c/session/end");
    save(&mut rt, &format!("{name}-3-result"));
    click(&mut rt, "c/session/close");
    click(&mut rt, "c/session/veil");
    hidden_note(&mut rt);
    save(&mut rt, &format!("{name}-4-hidden"));
    panel(&mut rt);
    save(&mut rt, &format!("{name}-5-closed"));
}

/// Ben writes a note that Ada must not read yet, as it comes with the drawing.
fn hidden_note(rt: &mut Runtime<App>) {
    let mut ben = Other::of("ben", rt);
    let wrote = ben.session.veil.write(&ben.who, [id("secret")]).unwrap();
    let wrote = SessionChange::Veil(wrote);
    ben.session.apply(&wrote, &ben.who);
    let canvas = {
        let mut canvas = rt.state.canvas.canvas().clone();
        let secret = note("secret", "Too much work", [520.0, 0.0], Hue::Orange);
        canvas.add(secret).unwrap();
        canvas
    };
    change(rt, |state| {
        state.apply_session(&wrote, &ben.who);
        // Drawing together is another part; here the drawing of the others is opened.
        state.open(canvas);
    });
}

#[test]
fn cnv359_pictures_light_dark_german_and_narrow() {
    story(Kit::neutral(false), WIDE, "light");
    story(Kit::neutral(true), WIDE, "dark");
    story(german(Kit::neutral(false)), WIDE, "german");
    story(
        german(Kit::neutral(false)).with_touch_controls(true),
        NARROW,
        "narrow",
    );
}

#[test]
fn cnv345_the_time_is_seen_above_the_drawing_and_ends_with_words() {
    let mut rt = light();
    assert!(rt.find("c/session-line").is_none());
    press(&mut rt, Key::Escape, false);
    panel(&mut rt);
    click(&mut rt, "c/session/start/3");
    panel(&mut rt);
    later(&mut rt, 60);
    assert!(tree(&rt).contains("2:00 left"), "{}", tree(&rt));
    later(&mut rt, 120);
    assert!(tree(&rt).contains("Time is up"));
    click(&mut rt, "c/session-line");
    click(&mut rt, "c/session/more");
    assert!(tree(&rt).contains("1:00 left"));
    assert_eq!(rt.state.sent.len(), 2);
}

#[test]
fn cnv347_without_a_clock_there_is_no_timer() {
    let mut rt = light();
    let kit = Kit::neutral(false);
    rt.state = App {
        canvas: CanvasState::new(wall()),
        sent: Vec::new(),
        kit,
        size: WIDE,
    };
    panel(&mut rt);
    assert!(rt.find("c/session/start/3").is_none());
    assert!(rt.find("c/session/length").is_none());
    // Votings also work for someone alone, whom nobody has named.
    click(&mut rt, "c/session/vote");
    click(&mut rt, "c/votes/n1/more");
    assert_eq!(rt.state.canvas.session().votes.result()[0].votes, 1);
}

#[test]
fn cnv349_votes_are_given_at_the_element_and_in_the_panel() {
    let mut rt = light();
    panel(&mut rt);
    click(&mut rt, "c/session/vote");
    click(&mut rt, "c/votes/n0/more");
    click(&mut rt, "c/votes/n0/more");
    click(&mut rt, "c/session/votes/n1/more");
    assert!(tree(&rt).contains("0 of 3 votes left"));
    // There is none left to give.
    click(&mut rt, "c/votes/n2/more");
    click(&mut rt, "c/votes/n0/less");
    let votes = &rt.state.canvas.session().votes;
    let ballot = votes.ballot(&id("ada")).unwrap();
    assert_eq!(["n0", "n1", "n2"].map(|n| ballot.of(&id(n))), [1, 1, 0]);
    // Began, three votes, and one taken back.
    assert_eq!(rt.state.sent.len(), 5);
}

#[test]
fn cnv350_a_secret_voting_shows_only_ones_own_votes() {
    let mut rt = light();
    panel(&mut rt);
    click(&mut rt, "c/session/vote");
    let mut ben = Other::of("ben", &rt);
    ben.vote(&mut rt, "n3");
    let said = tree(&rt);
    assert!(said.contains("A second printer: your votes 0"), "{said}");
    assert!(said.contains("1 of 3"));
    assert!(!said.contains("Ben (1)"));
    click(&mut rt, "c/session/end");
    let said = tree(&rt);
    assert!(
        said.contains("Place 1: A second printer, votes 1"),
        "{said}"
    );
    assert!(!said.contains("Ben (1)"));
}

#[test]
fn cnv351_a_voting_of_the_user_ends_when_its_time_is_up() {
    let mut rt = light();
    panel(&mut rt);
    click(&mut rt, "c/session/length/1");
    click(&mut rt, "c/session/vote");
    click(&mut rt, "c/votes/n0/more");
    later(&mut rt, 181);
    assert!(rt.state.canvas.session().votes.is_ended());
    let last = rt.state.sent.last().unwrap();
    assert!(matches!(last, SessionChange::Vote(_)));
    assert!(tree(&rt).contains("Voting is over"));
}

#[test]
fn cnv353_votings_are_no_steps_and_work_where_one_can_only_read() {
    let mut rt = light();
    change(&mut rt, |canvas| canvas.set_read_only(true));
    panel(&mut rt);
    click(&mut rt, "c/session/vote");
    click(&mut rt, "c/votes/n0/more");
    assert_eq!(rt.state.canvas.session().votes.result()[0].votes, 1);
    assert_eq!(rt.state.canvas.revision(), 0);
    assert!(!rt.state.canvas.can_undo());
}

#[test]
fn cnv355_a_hidden_note_gives_its_text_nowhere() {
    let mut rt = light();
    panel(&mut rt);
    click(&mut rt, "c/session/veil");
    hidden_note(&mut rt);
    change(&mut rt, |canvas| {
        canvas.run(CanvasCommand::Panel(CanvasPanel::Contents));
    });
    let said = tree(&rt);
    assert!(!said.contains("Too much work"), "{said}");
    assert!(said.contains("Hidden note"));
    let canvas = &mut rt.state.canvas;
    canvas.choose([id("secret")]);
    assert_eq!(canvas.copied(), None);
    assert!(!canvas.can(CanvasCommand::Write));
    assert!(!canvas.run(CanvasCommand::Duplicate));
    assert!(!canvas.run(CanvasCommand::Write));
    rt.invalidate();
    settle(&mut rt);
    assert!(!tree(&rt).contains("Too much work"));
    let lifted = {
        let ben = Other::of("ben", &rt);
        SessionChange::Veil(ben.session.veil.lift(&ben.who).unwrap())
    };
    change(&mut rt, |canvas| {
        canvas.apply_session(&lifted, &id("ben"));
    });
    assert!(tree(&rt).contains("Too much work"));
}

#[test]
fn cnv354_the_notes_of_the_user_stay_readable_to_them() {
    let mut rt = light();
    panel(&mut rt);
    click(&mut rt, "c/session/veil");
    let own = {
        let note = Object::Note(Note::new("My own"));
        let put = rt.state.canvas.put_object(note, None);
        put.unwrap()
    };
    rt.state.canvas.run(CanvasCommand::Stop);
    rt.invalidate();
    settle(&mut rt);
    let canvas = &rt.state.canvas;
    assert!(!canvas.hides(canvas.canvas().get(&own).unwrap()));
    let there = Other::of("ben", &rt).session.veil;
    assert!(there.hides(&own, &id("ben")) && !there.hides(&own, &id("ada")));
}

#[test]
fn cnv358_the_panel_opens_and_starts_by_key() {
    let mut rt = light();
    click(&mut rt, "c/element/n0");
    press(&mut rt, Key::Text("T".into()), true);
    assert!(rt.find("c/session-panel").is_some());
    click(&mut rt, "c/session/start/3");
    // The button that was pressed is gone; the focus is on the one that pauses.
    press(&mut rt, Key::Enter, false);
    assert!(tree(&rt).contains("Paused at 3:00"), "{}", tree(&rt));
}
