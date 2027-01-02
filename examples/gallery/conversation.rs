//! The page `conversation`: a conversation with a made-up assistant (`ai-conversation@v1`). No AI
//! service is asked: the gallery is the host and plays a fixed answer, word by word, at the pace of
//! the frames that Rune draws.

use rune::El;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::form::{
    ActionCatalog, ActionField, ActionFieldKind, ActionSpec, ProposedAction, ProposedValue,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::assistant::{
    AnswerEnd, AttachedFile, Conversation, ConversationEvent, ConversationLimits,
    ConversationState, Source, Step, StepState,
};
use rune_kit_extended::view::document::LinkTarget;
use rune_kit_extended::view::patterns::{ActionApproval, ActionDecision, ApprovalState};

use super::patterns::button;
use super::{Gallery, layout};

/// How many words arrive in a second.
const RATE: f64 = 24.0;
/// The most time that one frame makes up for: a window that was hidden does not catch up.
const LONGEST_STEP: f64 = 0.25;
/// When the steps of an answer are done, in words that could have come by then.
const STEPS: [usize; 2] = [18, 40];

const LATE: &str = "Two of the **214** open orders are late [1](#source-1):\n\n\
    | Order | Customer | Days late |\n|---|---|---|\n| 4711 | Weber | 6 |\n| 4802 | Lange | 2 |\n\n\
    That is a share of $\\frac{2}{214} \\approx 0.9\\,\\%$. The carrier reports a closed road near Kassel [2](#source-2). See the \
    [tracking page](https://carrier.example/track?id=4711).";

const MAIL: &str = "I wrote an email to **Weber**, whose order has waited longest [1](#source-1). \
    The new day of delivery is *Monday*. Please check it below: nothing goes out before you \
    approve it.";

/// What plays while an answer runs.
struct Play {
    /// The rest of the answer.
    words: std::vec::IntoIter<&'static str>,
    /// How many words could have come so far.
    beats: usize,
    proposes: bool,
}

/// The state of the page.
pub struct Talk {
    chat: ConversationState,
    approval: ApprovalState,
    play: Option<Play>,
    clock: Option<f64>,
    due: f64,
    /// How many messages there were, for their identities.
    count: usize,
    files: usize,
    said: String,
}

impl Talk {
    pub fn new() -> Talk {
        let mut talk = Talk {
            chat: ConversationState::new("chat", ConversationLimits::default()),
            approval: ApprovalState::new("chat/approval"),
            play: None,
            clock: None,
            due: 0.0,
            count: 0,
            files: 0,
            said: "A made-up assistant: no AI service is asked.".into(),
        };
        let file = AttachedFile::new("orders", "orders.csv").detail("48 KB");
        talk.ask("Which orders are late, and why?", vec![file]);
        while talk.beat() {}
        talk
    }

    fn next(&mut self) -> String {
        self.count += 1;
        format!("m{}", self.count)
    }

    fn ask(&mut self, text: &str, files: Vec<AttachedFile>) {
        let question = self.next();
        // Every identity is new and every text short, so nothing is refused here.
        let _ = self.chat.ask(question, text, files);
        let answer = self.next();
        let _ = self.chat.begin(answer);
        self.start();
    }

    /// Plays the answer that has begun: every second one proposes an action.
    fn start(&mut self) {
        let proposes = self.count.is_multiple_of(4);
        let text = if proposes { MAIL } else { LATE };
        // Each part keeps its space.
        let words: Vec<_> = text.split_inclusive(' ').collect();
        self.play = Some(Play {
            words: words.into_iter(),
            beats: 0,
            proposes,
        });
        let _ = self.chat.step(Step::new("list", "Read the order list"));
    }

    /// The next word, or the next step. Whether anything is left.
    fn beat(&mut self) -> bool {
        let Some(play) = self.play.as_mut() else {
            return false;
        };
        play.beats += 1;
        let done = |id: &str, title: &str, detail: &str| {
            Step::new(id, title).detail(detail).state(StepState::Done)
        };
        if play.beats == STEPS[0] {
            let _ = self
                .chat
                .step(done("list", "Read the order list", "orders.csv, 214 rows"));
            let list = Source::new("list", "Order list").place("orders.csv, rows 17 and 63");
            let list = list.passage("4711;Weber;2026-12-23;open\n4802;Lange;2026-12-27;open");
            let _ = self.chat.source(list);
            let _ = self.chat.step(Step::new("carrier", "Ask the carrier"));
        } else if play.beats == STEPS[1] {
            let _ = self
                .chat
                .step(done("carrier", "Ask the carrier", "GET /track?id=4711"));
            let place = "https://carrier.example/track?id=4711";
            let _ = self
                .chat
                .source(Source::new("carrier", "Tracking page").place(place));
        } else if play.beats > STEPS[1] {
            if let Some(word) = play.words.next() {
                let _ = self.chat.append(word);
            } else {
                let proposes = play.proposes;
                self.play = None;
                self.chat.finish(AnswerEnd::Done);
                if proposes {
                    self.propose();
                }
                return false;
            }
        }
        true
    }

    fn propose(&mut self) {
        let words =
            |id: &str, label: &str, max| ActionField::new(id, label, ActionFieldKind::Text { max });
        let mail = ActionSpec::new("mail", "Send an email")
            .field(words("to", "To", 100))
            .field(words("text", "Text", 2_000));
        let text = |value: &str| ProposedValue::Text(value.into());
        let action = ProposedAction::new("mail", "mail")
            .argument("to", text("weber@example.org"))
            .argument("text", text("Your order 4711 arrives on Monday."));
        let checked = ActionCatalog::new(vec![mail]).map(|catalog| catalog.check(&[action]));
        if let Ok(Ok(list)) = checked {
            let _ = self.approval.open(list);
        }
    }

    fn decided(&mut self, decision: &ActionDecision) {
        self.said = if decision.approved.is_empty() {
            "Rejected: nothing would be sent.".into()
        } else {
            "The host would send the email now.".into()
        };
    }

    fn event(&mut self, event: ConversationEvent) {
        match event {
            ConversationEvent::Send { text, files } => {
                self.approval.withdraw();
                self.ask(&text, files);
            }
            ConversationEvent::Stop => {
                self.play = None;
                self.chat.finish(AnswerEnd::Stopped);
            }
            ConversationEvent::Retry(id) => {
                if self.chat.restart(&id).is_ok() {
                    self.start();
                }
            }
            ConversationEvent::Attach => {
                self.files += 1;
                let name = format!("notes-{}.txt", self.files);
                self.chat
                    .attach(AttachedFile::new(name.clone(), name).detail("made up"));
            }
            ConversationEvent::Link { target, .. } => {
                self.said = match target {
                    LinkTarget::Address(address) => {
                        format!("The host would ask before it opens {address}")
                    }
                    LinkTarget::Relative(place) | LinkTarget::Anchor(place) => {
                        format!("The host would look for {place}")
                    }
                    _ => "The host would not open this link".into(),
                };
            }
            ConversationEvent::Source { source, .. } => {
                self.said = format!("The host would show the source \u{201c}{source}\u{201d}.");
            }
            _ => {}
        }
    }

    /// Whether an answer plays, so that the page wants the next frame.
    pub fn running(&self) -> bool {
        self.play.is_some()
    }

    /// Forgets the time of the last frame, so that no time passes while nobody looks.
    pub fn rest(&mut self) {
        self.clock = None;
    }

    /// Plays what is due at the time of a frame. Whether anything came.
    pub fn frame(&mut self, clock: f64) -> bool {
        let passed = self.clock.map_or(0.0, |was| clock - was);
        self.clock = Some(clock);
        self.due += passed.clamp(0.0, LONGEST_STEP) * RATE;
        let mut came = false;
        while self.due >= 1.0 {
            self.due -= 1.0;
            came = true;
            self.beat();
        }
        came
    }

    fn break_off(&mut self) {
        self.play = None;
        self.chat
            .finish(AnswerEnd::Failed("the connection was lost".into()));
    }

    /// The identity of the newest message.
    #[allow(dead_code)] // Used by the tests.
    pub fn newest(&self) -> Option<&Id> {
        self.chat.messages().last().map(|message| message.id())
    }
}

/// The body of the page.
pub(super) fn page(state: &Gallery, k: &Kit) -> El {
    let talk = &state.talk;
    let example = button(k, "chat-example", "Write an example", |s| {
        s.talk
            .chat
            .set_draft("Tell the customer who waits longest.");
    });
    let fail = button(k, "chat-break", "Break off the answer", |s| {
        s.talk.break_off();
    });
    let running = talk.running();
    let controls = layout::controls(
        k,
        [
            example,
            fail.disabled(!running),
            layout::status(k, "chat-note", &talk.said),
        ],
    );
    let approval = talk.approval.waiting().map(|_| {
        ActionApproval::new(&talk.approval)
            .on_decide(
                |s: &mut Gallery| &mut s.talk.approval,
                |s, decision, _| s.talk.decided(&decision),
            )
            .build(k)
    });
    let main = Conversation::new(
        |s: &Gallery| &s.talk.chat,
        |s: &mut Gallery| &mut s.talk.chat,
    )
    .on_event(|s, event, _| s.talk.event(event))
    .attaches(true)
    .approval(approval)
    .build(state, k);
    layout::work(k, Some(controls), layout::panel(k, main), None)
}
