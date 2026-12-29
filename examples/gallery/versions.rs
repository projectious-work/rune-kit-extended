//! The page `versions`: the earlier versions of a made-up document and of a made-up order. The gallery is
//! the host: it keeps every version, compares the chosen one and makes a new version when one is restored.

use std::cell::Cell;

use rune::{El, col};
use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::form::{RecordField, Version};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::patterns::{
    VersionComparison, VersionHistory, VersionHistoryEvent, VersionHistoryState, VersionLimits,
};

use super::patterns::{section, words};
use super::{Gallery, space};

/// The height of an example, and with the list above the comparison.
const HEIGHT: f32 = 440.0;
const HEIGHT_NARROW: f32 = 680.0;

const PLAN: [&str; 3] = [
    "# Move to the new office\n\nWe move on 12 June.\n\n## Before the move\n\n- Order the van\n- Pack \
     the books\n- Tell the post office\n\n## On the day\n\nBen opens the door at eight. The lift is \
     ours until noon.\n\n## After the move\n\n- Hand over the old keys\n",
    "# Move to the new office\n\nWe move on 19 June.\n\n## Before the move\n\n- Order the van\n- Pack \
     the books\n- Tell the post office\n\n## On the day\n\nBen opens the door at eight. The lift is \
     ours until noon.\n\n## After the move\n\n- Hand over the old keys\n",
    "# Move to the new office\n\nWe move on 19 June.\n\n## Before the move\n\n- Order two vans\n- Pack \
     the books\n- Tell the post office\n- Label the boxes by room\n\n## On the day\n\nAda opens the \
     door at seven. The lift is ours until noon.\n\n## After the move\n\n- Hand over the old keys\n",
];

/// What the gallery keeps of a version. The oldest is gone, so that a failure can be seen.
#[derive(Clone)]
enum Content {
    Text(&'static str),
    Record(Vec<RecordField>),
    Gone,
}

struct Kept {
    /// The versions, the newest first, and the content of each.
    versions: Loadable<Vec<Version>>,
    contents: Vec<Content>,
    state: VersionHistoryState,
    restored: usize,
}

/// The state of the page.
pub struct Versions {
    document: Kept,
    order: Kept,
    /// The width beside the navigation, as the last view had it.
    pub(super) room: Cell<f32>,
}

fn order(wanted: &str, amount: &str, last: Option<(&str, &str, &str)>) -> Content {
    let field = |id: &str, label: &str, value: &str| RecordField::new(id, label, value);
    let mut out = vec![
        field("number", "Order", "O-2048"),
        field("customer", "Customer", "Hill Bakery"),
        field("wanted", "Wanted date", wanted),
        field("amount", "Amount", amount),
        field("delivery", "Delivery", "Send by courier"),
    ];
    out.extend(last.map(|(id, label, value)| field(id, label, value)));
    Content::Record(out)
}

impl Kept {
    fn new(key: &str, versions: Vec<Version>, contents: Vec<Content>) -> Kept {
        Kept {
            versions: Loadable::Ready(versions),
            contents,
            state: VersionHistoryState::new(key),
            restored: 0,
        }
    }

    fn place(&self, version: &Id) -> Option<usize> {
        let Loadable::Ready(versions) = &self.versions else {
            return None;
        };
        versions.iter().position(|v| v.id == *version)
    }

    fn compare(&self, version: &Id) -> Loadable<VersionComparison> {
        let earlier = self.place(version).and_then(|at| self.contents.get(at));
        let compared = match (earlier, self.contents.first()) {
            (Some(Content::Text(earlier)), Some(Content::Text(present))) => {
                VersionComparison::of_text(earlier, present, &VersionLimits::default())
            }
            (Some(Content::Record(earlier)), Some(Content::Record(present))) => {
                VersionComparison::of_record(earlier, present)
            }
            _ => {
                return Loadable::Failed("The content of this version is not kept any more".into());
            }
        };
        match compared {
            Ok(compared) => Loadable::Ready(compared),
            Err(error) => Loadable::Failed(error.to_string()),
        }
    }

    /// Puts the content of the version in front as a new one, so that none is lost.
    fn restore(&mut self, version: &Id) {
        let place = self.place(version);
        let content = place.and_then(|at| self.contents.get(at)).cloned();
        if let (Some(at), Some(content), Loadable::Ready(versions)) =
            (place, content, &mut self.versions)
        {
            let note = format!("Restored from {}", versions[at].time);
            for v in versions.iter_mut() {
                v.present = false;
            }
            self.restored += 1;
            // The gallery reads no clock.
            let made = Version::new(
                format!("restored-{}", self.restored),
                format!("Today, 10:{:02}", self.restored.min(59)),
            );
            versions.insert(0, made.author("You").note(note).present());
            self.contents.insert(0, content);
            let _ = self.state.restored();
        } else {
            let _ = self.state.restore_failed("It is not kept any more.");
        }
    }

    fn event(&mut self, event: VersionHistoryEvent) {
        match event {
            VersionHistoryEvent::Chosen { request, version } => {
                let compared = self.compare(&version);
                let _ = self.state.show(request, compared);
            }
            VersionHistoryEvent::Restore(version) => self.restore(&version),
            _ => {}
        }
    }
}

impl Versions {
    pub fn new() -> Versions {
        let oldest = || Version::new("1", "1 April, 11:30").author("Ada");
        let documents = vec![
            Version::new("4", "Today, 09:14").author("Ada").present(),
            Version::new("3", "Monday, 16:02")
                .author("Ben")
                .note("The lift is not free on the 12th"),
            Version::new("2", "3 May, 10:45")
                .author("Ada")
                .note("First full plan"),
            oldest(),
        ];
        let orders = vec![
            Version::new("4", "Today, 08:50").author("Chris").present(),
            Version::new("3", "Yesterday, 17:20")
                .author("Dora")
                .note("Customer called"),
            Version::new("2", "2 May, 13:05").author("Chris"),
            oldest(),
        ];
        let [second, third, present] = PLAN.map(Content::Text);
        let plan = vec![present, third, second, Content::Gone];
        let mut out = Versions {
            document: Kept::new("versions/document", documents, plan),
            order: Kept::new(
                "versions/record",
                orders,
                vec![
                    order("19 June", "1,480.00", Some(("door", "Door code", "4711"))),
                    order("19 June", "1,240.00", Some(("phone", "Call before", "Yes"))),
                    order("12 June", "1,240.00", None),
                    Content::Gone,
                ],
            ),
            room: Cell::new(f32::MAX),
        };
        // Something to see before the first press.
        for kept in [&mut out.document, &mut out.order] {
            let version = Id::new("3");
            let request = kept.state.choose(version.clone());
            kept.event(VersionHistoryEvent::Chosen { request, version });
        }
        out
    }
}

fn frame(state: &Gallery, k: &Kit, lead: &str, history: VersionHistory<Gallery>) -> El {
    let narrow = state.versions.room.get() < space::NARROW;
    // The question goes to the window, see `question`.
    let history = history.stacked(narrow).build(state, k, &mut Vec::new());
    let place = col()
        .self_stretch()
        .h(if narrow { HEIGHT_NARROW } else { HEIGHT })
        .child(history);
    section(k, vec![words(k, lead), place])
}

fn document_history() -> VersionHistory<Gallery> {
    VersionHistory::new(
        |s: &Gallery| &s.versions.document.state,
        |s: &mut Gallery| &mut s.versions.document.state,
        |s: &Gallery| &s.versions.document.versions,
    )
    .on_event(|s, event, _| s.versions.document.event(event))
}

fn order_history() -> VersionHistory<Gallery> {
    VersionHistory::new(
        |s: &Gallery| &s.versions.order.state,
        |s: &mut Gallery| &mut s.versions.order.state,
        |s: &Gallery| &s.versions.order.versions,
    )
    .on_event(|s, event, _| s.versions.order.event(event))
}

/// The example `document-versions`.
pub fn document(state: &Gallery, k: &Kit) -> El {
    let lead = "A Markdown plan, compared line by line. The content of the oldest version is gone.";
    frame(state, k, lead, document_history())
}

/// The example `record-versions`.
pub fn record(state: &Gallery, k: &Kit) -> El {
    let lead = "An order, compared field by field.";
    frame(state, k, lead, order_history())
}

/// The question before restoring, over the whole window, while one of the examples asks.
pub fn question(state: &Gallery, k: &Kit) -> Vec<El> {
    let mut layer = Vec::new();
    if state.page() == super::Page::Versions {
        for history in [document_history(), order_history()] {
            let _ = history.build(state, k, &mut layer);
        }
    }
    layer
}
