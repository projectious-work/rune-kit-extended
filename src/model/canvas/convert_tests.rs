#![allow(clippy::unwrap_used)]

use super::*;
use crate::model::canvas::CardTask;

const RED: CanvasColor = CanvasColor::Named(Hue::Red);

fn element(form: Form) -> Element {
    let mut element = Element::new(Id::new("x"), form, [0.0, 0.0, 200.0, 100.0]);
    element.groups = vec![Id::new("g")];
    element.angle = 0.5;
    element
}

fn of(object: Object) -> Element {
    element(Form::Object(Box::new(object)))
}

fn note(element: &Element) -> &Note {
    match &element.form {
        Form::Object(object) => match &**object {
            Object::Note(note) => note,
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

fn card_of(element: &Element) -> &Card {
    match &element.form {
        Form::Object(object) => match &**object {
            Object::Card(card) => card,
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    }
}

#[test]
fn cnv216_text_and_color_stay_when_the_kind_changes() {
    let mut start = of(Object::Note(Note {
        tags: vec![Tag::named("late")],
        author: Some("Ada".into()),
        ..Note::new("Call them\nbefore noon")
    }));
    start.look.fill = Some(RED);
    let as_card = converted(&start, Kind::Card).unwrap();
    let card = card_of(&as_card);
    assert_eq!(
        (card.title.as_str(), card.text.as_str()),
        ("Call them", "before noon")
    );
    assert_eq!((card.tags.len(), card.person.as_deref()), (1, Some("Ada")));
    let as_shape = converted(&as_card, Kind::Ellipse).unwrap();
    assert_eq!(
        as_shape.label.as_ref().unwrap().text,
        "Call them\nbefore noon"
    );
    let as_text = converted(&as_shape, Kind::Text).unwrap();
    assert!(as_text.label.is_none() && as_text.words().unwrap().wraps);
    let back = converted(&as_text, Kind::Note(Paper::Wide)).unwrap();
    assert_eq!(note(&back).text, "Call them\nbefore noon");
    for new in [&as_card, &as_shape, &as_text, &back] {
        assert_eq!(new.look.fill, Some(RED));
        assert_eq!(
            (&new.id, &new.groups, new.angle),
            (&start.id, &start.groups, 0.5)
        );
        let middle = |e: &Element| [0, 1].map(|i| e.area[i] + e.area[i + 2] / 2.0);
        assert_eq!(middle(new), middle(&start));
        assert!(new.check().is_ok());
    }
}

#[test]
fn cnv217_a_kind_without_a_color_of_its_own_gets_the_one_it_had() {
    // The paper is yellow without a color.
    let shape = converted(&of(Object::Note(Note::new("x"))), Kind::Rectangle).unwrap();
    assert_eq!(shape.look.fill, Some(CanvasColor::Named(Hue::Yellow)));
    assert_eq!(shape.look.hatch, Hatch::Solid);
    let mut text = element(Form::Text(Words::new("x")));
    text.look.ink = RED;
    assert_eq!(converted(&text, Kind::Card).unwrap().look.fill, Some(RED));
    text.look.ink = CanvasColor::default();
    assert_eq!(converted(&text, Kind::Card).unwrap().look.fill, None);
}

#[test]
fn cnv218_steps_become_lines_and_other_paper_keeps_everything() {
    let step = |text: &str, done| CardTask {
        text: text.into(),
        done,
    };
    let card = Card {
        title: "Move".into(),
        tasks: vec![step("Boxes", true), step("Van", false)],
        ..Card::default()
    };
    let new = converted(&of(Object::Card(card)), Kind::Note(Paper::Square)).unwrap();
    assert_eq!(note(&new).text, "Move\n- Boxes\n- Van");
    let mut old = Note::new("x");
    old.react(crate::model::canvas::ReactionSign::Love);
    let round = converted(&of(Object::Note(old.clone())), Kind::Note(Paper::Round)).unwrap();
    assert_eq!(note(&round).reactions, old.reactions);
    assert_eq!(note(&round).paper, Paper::Round);
}

#[test]
fn cnv219_only_what_can_change_changes() {
    let line = Element::line(Id::new("line"), &[[0.0; 2], [9.0; 2]], Default::default());
    let mut locked = of(Object::Note(Note::new("x")));
    locked.id = Id::new("locked");
    locked.locked = true;
    let free = of(Object::Note(Note::new("x")));
    let mut canvas = Canvas::new();
    canvas.add_all([line, locked, free]).unwrap();
    let ids: Vec<Id> = canvas.elements().map(|e| e.id.clone()).collect();
    assert_eq!(convert(&mut canvas, &ids, Kind::Card), [Id::new("x")]);
    assert_eq!(convert(&mut canvas, &ids, Kind::Card), []);
}
