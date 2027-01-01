//! Everything that a component shows can be marked without any help of the component: each story gets
//! marks on its texts and a frame.

// Helpers of a test are test code too.
#![allow(clippy::unwrap_used)]
#![cfg(all(feature = "marks", feature = "stories"))]

use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::marks::{MarkBook, MarkKind};
use rune_kit_extended::model::time::Instant;
use rune_kit_extended::rune::{Cx, El, Env, Runtime, Tx, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::marks::{MarkEvent, MarkLayer, MarkStanding, MarksState};
use rune_kit_extended::view::stories::{Story, stories};

const SIZE: (f32, f32) = (1400.0, 900.0);
/// How many texts of a story get a mark.
const TEXTS: usize = 3;

struct Host {
    kit: Kit,
    story: Story,
    marks: MarksState,
}

fn view(s: &Host, _: &mut Cx<Host>) -> El {
    let mut layer = Vec::new();
    let marks = MarkLayer::new(|s: &Host| &s.marks, |s: &mut Host| &mut s.marks)
        .on_event(|s, event, _| {
            if let MarkEvent::Change { request, .. } = event {
                let _ = s.marks.done(request);
            }
        })
        .over(col().key("story").child((s.story.build)(&s.kit)))
        .build(s, &s.kit, &mut layer);
    col().w_full().h_full().child(marks).children(layer)
}

fn rest(rt: &mut Runtime<Host>) {
    for _ in 0..20 {
        rt.frame(0.05);
    }
}

fn drag(rt: &mut Runtime<Host>, tool: MarkKind, from: [f32; 2], to: [f32; 2]) {
    rt.update(move |s: &mut Host, _: &mut Tx| s.marks.set_tool(Some(tool)));
    rest(rt);
    rt.pointer_down(from[0], from[1]);
    rt.pointer_move(to[0], to[1]);
    rt.frame(0.02);
    rt.pointer_up(to[0], to[1]);
    rest(rt);
}

/// What is wrong with a story.
fn faults(story: Story, kit: &Kit) -> Vec<String> {
    let mut marks = MarksState::new("marks");
    marks.set_user(Id::new("ada"), "Ada");
    marks.set_now(Instant::parse("2027-01-01T09:30:00Z"));
    let host = Host {
        kit: kit.clone(),
        story,
        marks,
    };
    let mut rt = Runtime::new(host, view, SIZE, Env::new(false, 1.0));
    rest(&mut rt);
    let all = rt.elements();
    let root = all.iter().find(|e| e.key.as_deref() == Some("story"));
    let root = root.unwrap();
    let (head, room) = (format!("{}/", root.path), root.rect);
    let texts = all.iter().filter(|e| {
        let [x, y, w, h] = e.rect;
        let mut seen = x >= 0.0 && y >= 40.0 && x + w <= 1000.0 && y + h <= SIZE.1;
        let mut above = e.parent;
        while let Some(at) = above {
            let [left, top, wide, high] = all[at].rect;
            let out = x < left || y < top || x + w > left + wide || y + h > top + high;
            seen &= !(all[at].clips && out);
            above = all[at].parent;
        }
        let text = e
            .text
            .as_deref()
            .is_some_and(|text| !text.trim().is_empty());
        seen && text && w > 4.0 && h > 4.0 && e.path.starts_with(&head)
    });
    let texts: Vec<([f32; 4], String)> = texts
        .map(|e| (e.rect, e.text.clone().unwrap_or_default()))
        .collect();
    let step = texts.len().div_ceil(TEXTS).max(1);
    let mut out = Vec::new();
    for ([x, y, w, h], words) in texts.iter().step_by(step) {
        // The list of comments beside the content would move it, so each mark begins anew.
        rt.update(|s: &mut Host, _: &mut Tx| {
            s.marks.set_marks(MarkBook::new());
            s.marks.set_listed(false);
        });
        rest(&mut rt);
        drag(
            &mut rt,
            MarkKind::Circle,
            [x - 2.0, y - 2.0],
            [x + w + 2.0, y + h + 2.0],
        );
        let marks = rt.state.marks.marks().marks();
        let Some(mark) = marks.first() else {
            out.push(format!("{}: no mark on {words:?}", story.id));
            continue;
        };
        let about = mark.about();
        let start = words.trim().split_whitespace().next().unwrap_or_default();
        if !about.contains(start) {
            out.push(format!("{}: {words:?} gives {about:?}", story.id));
        }
        if rt.state.marks.standing(&mark.id) != Some(MarkStanding::Here) {
            out.push(format!("{}: the mark on {words:?} is not there", story.id));
        }
    }
    rt.update(|s: &mut Host, _: &mut Tx| s.marks.set_marks(MarkBook::new()));
    rest(&mut rt);
    let [x, y, w, h] = room;
    let (w, h) = (w.min(700.0), h.min(600.0));
    let (from, to) = ([x + w * 0.3, y + h * 0.3], [x + w * 0.7, y + h * 0.7]);
    drag(&mut rt, MarkKind::Frame, from, to);
    if rt.state.marks.marks().marks().len() != 1 {
        out.push(format!("{}: no frame", story.id));
    }
    out
}

/// Checks each fourth story, so that four programs of the test share the work.
fn check(part: usize) {
    let kit = Kit::neutral(false);
    let all = stories();
    assert!(all.len() > 4);
    let all = all.into_iter().skip(part).step_by(4);
    let faults: Vec<String> = all.flat_map(|story| faults(story, &kit)).collect();
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn every_text_of_every_story_can_be_marked_part_one() {
    check(0);
}

#[test]
fn every_text_of_every_story_can_be_marked_part_two() {
    check(1);
}

#[test]
fn every_text_of_every_story_can_be_marked_part_three() {
    check(2);
}

#[test]
fn every_text_of_every_story_can_be_marked_part_four() {
    check(3);
}
