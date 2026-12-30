use super::*;
use crate::model::canvas::Form;

fn id(name: &str) -> Id {
    Id::new(name)
}

fn note(name: &str, text: &str) -> RemarkNote {
    RemarkNote {
        id: id(name),
        name: "Ada".into(),
        when: Instant::from_millis(1_767_000_000_000),
        text: text.into(),
    }
}

fn change(stamp: u64, act: RemarkAct) -> RemarkChange {
    RemarkChange { stamp, act }
}

/// A conversation of two people, with everything that can happen in it.
fn story() -> Vec<(Id, RemarkChange)> {
    let free = RemarkSpot::free;
    [
        (
            "ada",
            1,
            RemarkAct::Begin(id("t"), free([1.0, 2.0]), note("a", "First")),
        ),
        ("ben", 2, RemarkAct::Answer(id("t"), note("b", "Second"))),
        (
            "ada",
            2,
            RemarkAct::Answer(id("t"), note("c", "At the same time")),
        ),
        (
            "ben",
            3,
            RemarkAct::Rewrite(id("t"), id("b"), "Second, better".into()),
        ),
        ("ada", 4, RemarkAct::Resolve(id("t"), true)),
        ("ben", 4, RemarkAct::Resolve(id("t"), false)),
        ("ben", 5, RemarkAct::Move(id("t"), free([9.0, 9.0]))),
        ("ada", 6, RemarkAct::Remove(id("t"), id("c"))),
        (
            "ben",
            6,
            RemarkAct::Begin(id("u"), free([5.0, 5.0]), note("d", "Other")),
        ),
        ("ben", 7, RemarkAct::Remove(id("u"), id("d"))),
        ("ada", 7, RemarkAct::Answer(id("u"), note("e", "Too late"))),
    ]
    .map(|(by, stamp, act)| (id(by), change(stamp, act)))
    .into()
}

fn told(changes: &[(Id, RemarkChange)]) -> Remarks {
    let mut remarks = Remarks::new();
    for (by, change) in changes {
        remarks.apply(change, by).unwrap();
    }
    remarks
}

#[test]
fn cnv310_everyone_gets_the_same_conversations_in_whatever_order_the_changes_come() {
    let story = story();
    let all = told(&story);
    let texts = |r: &Remarks| -> Vec<String> {
        let notes = r.threads().iter().flat_map(RemarkThread::notes);
        notes.map(|n| n.note.text.clone()).collect()
    };
    assert_eq!(texts(&all), ["First", "Second, better"]);
    let thread = &all.threads()[0];
    assert!(
        !thread.is_resolved(),
        "of two at the same time the later name counts"
    );
    assert_eq!(thread.spot().at, [9.0, 9.0]);
    // Every rotation, forwards and backwards, and each change twice.
    for turn in 0..story.len() {
        let mut other = story.clone();
        other.rotate_left(turn);
        assert_eq!(told(&other), all, "turned by {turn}");
        other.reverse();
        assert_eq!(told(&other), all, "reversed, turned by {turn}");
        let twice: Vec<_> = other.iter().flat_map(|c| [c.clone(), c.clone()]).collect();
        assert_eq!(told(&twice), all);
    }
    let mut again = all.clone();
    for (by, change) in &story {
        assert_eq!(again.apply(change, by), Ok(false));
    }
}

#[test]
fn cnv311_only_who_wrote_a_comment_changes_or_removes_it() {
    let mut remarks = told(&story()[..2]);
    for act in [
        RemarkAct::Rewrite(id("t"), id("a"), "Not mine".into()),
        RemarkAct::Remove(id("t"), id("a")),
    ] {
        let change = remarks.change(act);
        assert_eq!(remarks.apply(&change, &id("ben")), Ok(false));
    }
    assert_eq!(remarks.threads()[0].notes()[0].note.text, "First");
    let change = remarks.change(RemarkAct::Remove(id("t"), id("a")));
    assert_eq!(remarks.apply(&change, &id("ada")), Ok(true));
    assert!(
        remarks.is_empty(),
        "the first comment takes the conversation with it"
    );
}

#[test]
fn cnv312_a_conversation_goes_along_with_its_element_and_stays_when_that_is_gone() {
    let mut canvas = Canvas::new();
    let area = [0.0, 0.0, 100.0, 50.0];
    canvas
        .add(Element::new(id("box"), Form::Rectangle, area))
        .unwrap();
    let element = canvas.get(&id("box")).unwrap();
    let spot = RemarkSpot::on(element, [100.0, 0.0]);
    let mut remarks = Remarks::new();
    let begin = remarks.change(RemarkAct::Begin(id("t"), spot, note("a", "Here")));
    remarks.apply(&begin, &id("ada")).unwrap();
    canvas.change(&[id("box")], |e| e.area = [200.0, 10.0, 50.0, 50.0]);
    assert_eq!(remarks.places(&canvas), [[250.0, 10.0]]);
    canvas.change(&[id("box")], |e| e.angle = std::f32::consts::PI);
    let [x, y] = remarks.places(&canvas)[0];
    assert!(
        (x - 200.0).abs() < 0.01 && (y - 60.0).abs() < 0.01,
        "{x} {y}"
    );
    let before = canvas.clone();
    canvas.remove(&[id("box")]);
    remarks.let_go(&before, &canvas);
    assert_eq!(remarks.places(&canvas), [[x, y]]);
    assert_eq!(remarks.places(&before), [[x, y]], "it goes along again");
}

#[test]
fn cnv313_what_is_written_can_be_read_and_makes_the_same_conversations() {
    let mut all = told(&story());
    let on = RemarkSpot {
        at: [0.1, -7.5],
        on: Some((id("box/1"), [0.25, 1.5])),
    };
    let quoted = RemarkNote {
        when: None,
        ..note("q", "\"Quoted\"\nand {broken}")
    };
    let begin = all.change(RemarkAct::Begin(id("v"), on, quoted));
    all.apply(&begin, &id("ben")).unwrap();
    let text = write_remarks(&all.log());
    let read = read_remarks(&text).unwrap();
    assert_eq!(read, all.log());
    let mut other = Remarks::new();
    assert_eq!(other.catch_up(&read), Ok(true));
    let shown = |r: &Remarks| -> Vec<(Id, RemarkSpot, bool, Vec<Remark>)> {
        let threads = r.threads().iter();
        let all = threads.map(|t| (t.id.clone(), t.spot.clone(), t.resolved, t.notes.clone()));
        all.collect()
    };
    assert_eq!(shown(&other), shown(&all));
    // What was removed before does not come back with a change that comes late.
    for (by, change) in story() {
        let _ = other.apply(&change, &by);
    }
    assert_eq!(other, all);
    for wrong in ["", "{}", "[1]", r#"{"remarks":2,"changes":[]}"#] {
        assert!(read_remarks(wrong).is_err(), "{wrong}");
    }
    let open = r#"{"remarks":1,"changes":[{"by":"a","stamp":1,"thread":"t","act":"dance"}]}"#;
    assert_eq!(read_remarks(open), Err(ModelError::InvalidDomain));
}

#[test]
fn cnv314_changes_beyond_the_limits_do_nothing() {
    let mut remarks = told(&story()[..1]);
    let before = remarks.clone();
    let long = "a".repeat(REMARK_TEXT + 1);
    let acts = [
        RemarkAct::Answer(id("t"), note("x", &long)),
        RemarkAct::Rewrite(id("t"), id("a"), long.clone()),
        RemarkAct::Answer(id("t"), note(&"i".repeat(NAME + 1), "")),
        RemarkAct::Move(id("t"), RemarkSpot::free([f32::NAN, 0.0])),
        RemarkAct::Move(id("t"), RemarkSpot::free([2.0 * FAR, 0.0])),
    ];
    for act in acts {
        assert!(remarks.apply(&change(9, act), &id("ada")).is_err());
    }
    let late = change(STAMPS + 1, RemarkAct::Resolve(id("t"), true));
    assert!(remarks.apply(&late, &id("ada")).is_err());
    assert_eq!(remarks, before);
    for at in 1..REMARK_NOTES {
        let answer = remarks.change(RemarkAct::Answer(id("t"), note(&at.to_string(), "")));
        assert_eq!(remarks.apply(&answer, &id("ada")), Ok(true));
    }
    let more = remarks.change(RemarkAct::Answer(id("t"), note("more", "")));
    assert!(remarks.apply(&more, &id("ada")).is_err());
    // What never finds its conversation does not pile up.
    for at in 0..EARLY + 10 {
        let lost = change(1, RemarkAct::Resolve(id(&format!("n{at}")), true));
        assert_eq!(
            remarks.apply(&lost, &id(&format!("p{}", at % 20))),
            Ok(false)
        );
    }
    assert_eq!(remarks.early.len(), EARLY);
    // One person keeps their own latest changes and pushes out none of the others.
    let mut one = Remarks::new();
    let other = change(1, RemarkAct::Resolve(id("later"), true));
    assert_eq!(one.apply(&other, &id("ada")), Ok(false));
    for at in 0..EARLY + 10 {
        let lost = change(1, RemarkAct::Resolve(id(&format!("n{at}")), true));
        assert_eq!(one.apply(&lost, &id("ben")), Ok(false));
    }
    assert_eq!(one.early.len(), EARLY_OF_ONE + 1);
    assert_eq!(one.early[0], (id("ada"), other));
}

#[test]
fn cnv310_new_things_get_an_identity_of_their_own() {
    let mut remarks = Remarks::new();
    let long = id(&"ä".repeat(NAME));
    let mut seen = HashSet::new();
    for by in [&id("ada"), &long, &id("ada")] {
        let own = remarks.free_id(by, None);
        assert!(
            own.as_str().len() <= NAME && seen.insert(own.clone()),
            "{own}"
        );
        let begin = RemarkAct::Begin(own, RemarkSpot::free([0.0; 2]), note("n", ""));
        remarks
            .apply(&remarks.change(begin), by)
            .unwrap_or_default();
    }
}

#[test]
fn cnv314_one_change_cannot_use_up_the_stamps_for_all() {
    let mut remarks = told(&story()[..1]);
    let far = change(STAMPS, RemarkAct::Resolve(id("nowhere"), true));
    assert!(remarks.apply(&far, &id("cleo")).is_err());
    for done in [true, false, true] {
        let next = remarks.change(RemarkAct::Resolve(id("t"), done));
        assert_eq!(remarks.apply(&next, &id("ben")), Ok(true));
    }
}

#[test]
fn cnv313_stamps_that_jumped_can_still_be_read() {
    let mut remarks = Remarks::new();
    let jump = change(AHEAD, RemarkAct::Resolve(id("nowhere"), true));
    assert_eq!(remarks.apply(&jump, &id("cleo")), Ok(false));
    for at in 0..2 {
        let name = format!("t{at}");
        let begin = remarks.change(RemarkAct::Begin(
            id(&name),
            RemarkSpot::free([0.0; 2]),
            note(&name, "Words"),
        ));
        assert_eq!(remarks.apply(&begin, &id("ann")), Ok(true));
    }
    let read = read_remarks(&write_remarks(&remarks.log())).unwrap();
    let mut other = Remarks::new();
    assert_eq!(other.catch_up(&read), Ok(true));
    assert_eq!(other, remarks);
    assert_eq!(other.catch_up(&read), Ok(false));
    // One change beyond the limits, and nothing of the rest is taken in.
    let mut wrong = read;
    wrong[1].1.stamp = STAMPS + 1;
    let mut none = Remarks::new();
    assert!(none.catch_up(&wrong).is_err());
    assert_eq!(none, Remarks::new());
}
