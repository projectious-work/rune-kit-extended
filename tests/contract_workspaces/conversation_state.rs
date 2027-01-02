//! `ai-conversation@v1`, the part without a view: questions, answers, their parts and their limits.

use rune_kit_extended::model::base::{Id, ModelError};
use rune_kit_extended::view::assistant::{
    AnswerEnd, AttachedFile, Author, ConversationEvent, ConversationLimits, ConversationState,
    Message, Source, Step, StepState,
};
use rune_kit_extended::view::document::LinkTarget;

use crate::helpers::id;

fn state(answer_bytes: usize, parts: usize) -> ConversationState {
    ConversationState::new(
        "c",
        ConversationLimits {
            answer_bytes,
            parts,
            ..ConversationLimits::default()
        },
    )
}

fn usual() -> ConversationState {
    ConversationState::new("c", ConversationLimits::default())
}

fn last(state: &ConversationState) -> &Message {
    state.messages().last().unwrap()
}

/// `AIC-001`, J1.1: questions and answers stand in their order; an identity that is there is refused
/// and changes nothing.
#[test]
fn aic001_an_identity_is_unique() {
    let mut state = usual();
    let file = AttachedFile::new("f", "plan.txt").detail("2 KB");
    state.ask("q1", "What is new?", vec![file.clone()]).unwrap();
    state.begin("a1").unwrap();
    state.append("Nothing").unwrap();
    for refused in [
        state.ask("a1", "Again", Vec::new()),
        state.ask("q1", "Again", Vec::new()),
    ] {
        assert_eq!(
            refused,
            Err(ModelError::DuplicateId {
                id: refused_id(&refused)
            })
        );
    }
    assert_eq!(state.begin("q1").unwrap_err().code(), "duplicate_id");
    assert_eq!(state.begin("a1").unwrap_err().code(), "duplicate_id");
    let all: Vec<_> = state
        .messages()
        .iter()
        .map(|m| (m.id().as_str(), m.author(), m.text()))
        .collect();
    assert_eq!(
        all,
        [
            ("q1", Author::User, "What is new?"),
            ("a1", Author::Assistant, "Nothing")
        ]
    );
    assert_eq!(state.messages()[0].files(), [file]);
    assert_eq!(state.answering().map(Message::id), Some(&id("a1")));
}

/// The identity that a refusal names.
fn refused_id(refused: &Result<(), ModelError>) -> Id {
    match refused {
        Err(ModelError::DuplicateId { id }) => id.clone(),
        other => panic!("not refused as a duplicate: {other:?}"),
    }
}

/// `AIC-002`, J1.1: parts go to the running answer in their order; another answer stops it; without
/// a running answer nothing changes.
#[test]
fn aic002_parts_belong_to_the_running_answer() {
    let mut state = usual();
    let parts = |state: &mut ConversationState| {
        let _ = state.append("lost");
        let _ = state.step(Step::new("s", "Lost"));
        let _ = state.source(Source::new("o", "Lost"));
    };
    parts(&mut state);
    assert!(state.messages().is_empty());
    state.begin("a1").unwrap();
    for part in ["One ", "two ", "three"] {
        state.append(part).unwrap();
    }
    assert_eq!(last(&state).text(), "One two three");
    assert_eq!(last(&state).end(), None);
    state.begin("a2").unwrap();
    assert_eq!(state.messages()[0].end(), Some(&AnswerEnd::Stopped));
    state.append("New").unwrap();
    assert_eq!(state.messages()[0].text(), "One two three");
    assert_eq!(state.messages()[1].text(), "New");
    state.finish(AnswerEnd::Done);
    assert!(state.answering().is_none());
    parts(&mut state);
    assert_eq!(last(&state).text(), "New");
    assert!(last(&state).steps().is_empty() && last(&state).sources().is_empty());
    assert_eq!(last(&state).end(), Some(&AnswerEnd::Done));
}

/// `AIC-003`, J2.3: a part above the bytes of an answer is refused, and so is every later one; the
/// answer keeps its text.
#[test]
fn aic003_an_answer_is_limited() {
    let mut state = state(10, 200);
    state.begin("a1").unwrap();
    state.append("12345").unwrap();
    // Five bytes more are exactly the limit: é has two.
    state.append("678é").unwrap();
    assert!(!last(&state).is_cut());
    assert_eq!(state.append("x").unwrap_err().code(), "limit_exceeded");
    assert_eq!(last(&state).text(), "12345678é");
    assert!(last(&state).is_cut());
    state.begin("a2").unwrap();
    state.append("123456789").unwrap();
    assert_eq!(state.append("ab").unwrap_err().code(), "limit_exceeded");
    // This one alone would fit, but something before it is missing.
    assert_eq!(state.append("a").unwrap_err().code(), "limit_exceeded");
    assert_eq!(last(&state).text(), "123456789");
    let usual = ConversationLimits::default();
    assert_eq!(
        (usual.answer_bytes, usual.question_letters, usual.parts),
        (262_144, 16_000, 200)
    );
}

/// `AIC-004`, J2.1: a known step or source is replaced, a new one above the limit is refused.
#[test]
fn aic004_steps_and_sources_are_replaced_and_limited() {
    let mut state = state(1_000, 2);
    state.begin("a").unwrap();
    for name in ["s1", "s2"] {
        state.step(Step::new(name, "Look")).unwrap();
        state.source(Source::new(name, "Book")).unwrap();
    }
    let done = Step::new("s1", "Looked").state(StepState::Done);
    state.step(done.clone()).unwrap();
    let source = Source::new("s2", "Another book").place("Page 3");
    state.source(source.clone()).unwrap();
    assert_eq!(
        state.step(Step::new("s3", "More")).unwrap_err().code(),
        "limit_exceeded"
    );
    assert_eq!(
        state.source(Source::new("s3", "More")).unwrap_err().code(),
        "limit_exceeded"
    );
    let steps = last(&state).steps();
    assert_eq!(
        (steps.len(), &steps[0], steps[1].title.as_str()),
        (2, &done, "Look")
    );
    assert_eq!(last(&state).sources()[1], source);
    assert_eq!(last(&state).sources().len(), 2);
}

/// `AIC-004`: steps that still run are skipped when the answer ends, or failed when it broke off.
#[test]
fn aic004_running_steps_end_with_the_answer() {
    for (end, expected) in [
        (AnswerEnd::Done, StepState::Skipped),
        (AnswerEnd::Stopped, StepState::Skipped),
        (AnswerEnd::Failed("line down".to_owned()), StepState::Failed),
    ] {
        let mut state = usual();
        state.begin("a").unwrap();
        for (name, step) in [
            ("run", StepState::Running),
            ("done", StepState::Done),
            ("rejected", StepState::Rejected),
        ] {
            state.step(Step::new(name, "Look").state(step)).unwrap();
        }
        state.finish(end.clone());
        let states: Vec<_> = last(&state).steps().iter().map(|s| s.state).collect();
        assert_eq!(
            states,
            [expected, StepState::Done, StepState::Rejected],
            "{end:?}"
        );
        assert_eq!(last(&state).end(), Some(&end));
    }
}

/// `AIC-022`: an answer that is asked for again runs in its place.
#[test]
fn aic022_an_answer_can_be_written_again() {
    let mut state = usual();
    state.begin("a1").unwrap();
    state.append("Half").unwrap();
    state.finish(AnswerEnd::Failed("line down".to_owned()));
    state.ask("q2", "Next", Vec::new()).unwrap();
    state.restart(&id("a1")).unwrap();
    assert_eq!(state.answering().map(Message::id), Some(&id("a1")));
    state.append("Whole").unwrap();
    assert!(state.messages()[0].text().ends_with("Whole"));
    assert_eq!(state.messages().len(), 2);
}

/// `AIC-070`: the debug output of an event holds no text of the user and no address.
#[test]
fn aic070_debug_output_of_an_event_holds_no_text() {
    let file = AttachedFile::new("f", "xyzzy.txt").detail("plugh");
    let events = [
        ConversationEvent::Send {
            text: "xyzzy".to_owned(),
            files: vec![file],
        },
        ConversationEvent::Link {
            answer: id("a"),
            target: LinkTarget::Address("https://xyzzy.example/plugh".to_owned()),
        },
        ConversationEvent::Link {
            answer: id("a"),
            target: LinkTarget::Relative("xyzzy/plugh".to_owned()),
        },
    ];
    for event in events {
        let all = format!("{event:?}");
        assert!(!all.contains("xyzzy") && !all.contains("plugh"), "{all}");
    }
}
