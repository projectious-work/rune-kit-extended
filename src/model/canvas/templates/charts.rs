//! Templates of things that hang together.

use super::TemplateWords;
use super::build::{EDGE, Sheet, TOP, outline};
use crate::model::canvas::{Form, Head, Hue, Mind, Object, Outline, Topic};

const LEFT: [f32; 2] = [0.0, 0.5];
const RIGHT: [f32; 2] = [1.0, 0.5];
const ABOVE: [f32; 2] = [0.5, 0.0];
const BELOW: [f32; 2] = [0.5, 1.0];

pub(super) fn flowchart(words: &TemplateWords) -> Sheet {
    let [title, start, work, check, right, yes, no, correct, end] = &words.flowchart;
    let mut sheet = Sheet::new(title);
    let (wide, step) = (180.0, 260.0);
    let middle = TOP + 70.0;
    let place = |i: f32, w: f32, h: f32| {
        let x = EDGE + i * step + (wide - w) / 2.0;
        [x, middle - h / 2.0, w, h]
    };
    let terminator = || outline(Outline::Terminator);
    let start = sheet.shape(terminator(), place(0.0, wide, 60.0), start, Hue::Green);
    let work = sheet.shape(Form::Rectangle, place(1.0, wide, 80.0), work, Hue::Blue);
    let check = sheet.shape(
        outline(Outline::Document),
        place(2.0, wide, 90.0),
        check,
        Hue::Blue,
    );
    let right = sheet.shape(Form::Diamond, place(3.0, wide, 140.0), right, Hue::Yellow);
    let end = sheet.shape(terminator(), place(4.0, wide, 60.0), end, Hue::Green);
    let mut below = place(3.0, wide, 80.0);
    below[1] += 210.0;
    let correct = sheet.shape(Form::Rectangle, below, correct, Hue::Red);
    let mut to = |from, to, label| {
        sheet.join([from, to], Head::Arrow, label);
    };
    to((&start, RIGHT), (&work, LEFT), None);
    to((&work, RIGHT), (&check, LEFT), None);
    to((&check, RIGHT), (&right, LEFT), None);
    to((&right, RIGHT), (&end, LEFT), Some(yes));
    to((&right, BELOW), (&correct, ABOVE), Some(no));
    sheet.around([(&correct, LEFT), (&work, BELOW)]);
    sheet
}

pub(super) fn mind_map(words: &TemplateWords) -> Sheet {
    let [title, root, topics @ .., point] = &words.mind_map;
    let mut sheet = Sheet::new(title);
    let leaf = || Topic {
        text: point.clone(),
        ..Topic::default()
    };
    let topics = topics.iter().map(|topic| Topic {
        text: topic.clone(),
        topics: vec![leaf(), leaf()],
        ..Topic::default()
    });
    let root = Topic {
        text: root.clone(),
        topics: topics.collect(),
        ..Topic::default()
    };
    let area = [EDGE, TOP, 800.0, 480.0];
    sheet.object(Object::Mind(Mind::new(root)), area, None);
    sheet
}

pub(super) fn org_chart(words: &TemplateWords) -> Sheet {
    let [title, head, departments @ .., name] = &words.org_chart;
    let mut sheet = Sheet::new(title);
    let (wide, high, step) = (180.0, 70.0, 220.0);
    let top = [EDGE + step, TOP, wide, high];
    let top = sheet.shape(Form::Rectangle, top, head, Hue::Violet);
    for (i, department) in departments.iter().enumerate() {
        let x = EDGE + i as f32 * step;
        let y = TOP + high + 70.0;
        let own = sheet.shape(Form::Rectangle, [x, y, wide, high], department, Hue::Blue);
        sheet.join([(&top, BELOW), (&own, ABOVE)], Head::None, None);
        let below = [x, y + high + 40.0, wide, high];
        let one = sheet.shape(Form::Rectangle, below, name, Hue::Gray);
        sheet.join([(&own, BELOW), (&one, ABOVE)], Head::None, None);
    }
    sheet
}
