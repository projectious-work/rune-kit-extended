//! An application with one network view. The contract names no keys for the boxes and tools of the
//! network, so they are found as a user finds them: by their names.

use rune_kit_extended::model::base::{Id, Loadable};
use rune_kit_extended::model::plan::{Critical, Plan, PlanChange};
use rune_kit_extended::model::time::{Date, Zone};
use rune_kit_extended::rune::{Cx, El, Env, Key, Mods, Runtime, col};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::messages::{Messages, PlanEditMessages};
use rune_kit_extended::view::planning::{
    NetworkEvent, NetworkItem, NetworkState, NetworkView, PlanProposal,
};

use crate::common::{announced, id, ids, link, middle, plan, press_at, seen, task, title};
use crate::support::{press, settle};

pub struct Host {
    pub net: NetworkState,
    pub events: Vec<NetworkEvent>,
    pub proposals: Vec<PlanProposal>,
    pub kit: Kit,
    pub editable: bool,
    pub structure: bool,
    pub locked: Vec<Id>,
    pub data: Loadable<()>,
    pub dates: Option<fn(Date) -> String>,
}

pub type Window = Runtime<Host>;

pub const WIDE: (f32, f32) = (1300.0, 700.0);

fn view(host: &Host, cx: &mut Cx<Host>) -> El {
    let [_, _, width, height] = cx.visible_viewport();
    let mut view = NetworkView::new("The net", |s: &Host| &s.net, |s: &mut Host| &mut s.net)
        .editable(host.editable)
        .structure(host.structure)
        .locked(host.locked.iter().cloned())
        .data(host.data.clone())
        .on_event(|s: &mut Host, event, _| s.events.push(event))
        .on_proposal(|s: &mut Host, proposal, _| s.proposals.push(proposal));
    if let Some(format) = host.dates {
        view = view.format_date(format);
    }
    col().size(width, height).child(view.build(host, &host.kit))
}

/// The reasons are marks with the names of their fields, so no test has to guess the wording.
pub fn host(plan: Plan) -> Host {
    let why = |name: &str| format!("[[{name}]]");
    let words = Messages {
        gantt_no_cycle: why("no_cycle"),
        gantt_no_locked: why("no_locked"),
        gantt_no_twice: why("no_twice"),
        gantt_no_waiting: why("no_waiting"),
        gantt_pending: why("pending"),
        gantt_milestone: why("milestone"),
        network_critical: why("critical"),
        loading: why("loading"),
        empty: why("empty"),
        network_fit: "Tool fit".into(),
        network_only: "Tool only".into(),
        network_list: "Tool list".into(),
        network_next: "Tool next".into(),
        network_previous: "Tool previous".into(),
        network_zoom_in: "Tool in".into(),
        network_zoom_out: "Tool out".into(),
        gantt_apply: "Tool apply".into(),
        gantt_cancel: "Tool cancel".into(),
        gantt_link: "Tool link".into(),
        gantt_type: "Tool type".into(),
        gantt_unlink: "Tool unlink".into(),
        gantt_dismiss: "Tool dismiss".into(),
        ..Messages::default()
    };
    let tree = PlanEditMessages {
        new_task: "Tool new".into(),
        rename: "Tool rename".into(),
        delete: "Tool delete".into(),
        ..PlanEditMessages::default()
    };
    Host {
        net: NetworkState::new("net", plan, Zone::utc()).unwrap(),
        events: Vec::new(),
        proposals: Vec::new(),
        kit: Kit::neutral(false).with_ext(words).with_ext(tree),
        editable: false,
        structure: false,
        locked: Vec::new(),
        data: Loadable::Ready(()),
        dates: None,
    }
}

pub fn open(host: Host, size: (f32, f32)) -> Window {
    let mut rt = Runtime::new(host, view, size, Env::new(false, 1.0));
    settle(&mut rt);
    settle(&mut rt);
    rt.state.events.clear();
    rt
}

/// `a` leads to `b` and `c`, both to `d`; `z` stands alone.
pub fn fork() -> Plan {
    plan(
        vec![
            task("a", 2, 5).progress(0.4),
            task("b", 9, 12),
            task("c", 9, 14),
            task("d", 16, 19),
            task("z", 2, 4),
        ],
        vec![
            link("a-b", "a", "b"),
            link("a-c", "a", "c"),
            link("b-d", "b", "d"),
            link("c-d", "c", "d"),
        ],
    )
}

pub fn critical(tasks: &[&str], links: &[&str]) -> Critical {
    Critical {
        tasks: ids(tasks).into_iter().collect(),
        links: ids(links).into_iter().collect(),
    }
}

pub fn of_task(name: &str) -> NetworkItem {
    NetworkItem::Task(id(name))
}

pub fn of_link(name: &str) -> NetworkItem {
    NetworkItem::Link(id(name))
}

/// The element of a task: among those whose name has the title the one whose key ends with the
/// identity, else the one whose name begins with the title, else the smallest.
pub fn find_box(rt: &Window, name: &str) -> Option<(String, [f32; 4])> {
    let want = title(name);
    let all = rt.elements();
    let mut named: Vec<_> = all
        .iter()
        .filter(|one| !one.exiting && one.rect[2] > 0.0)
        .filter_map(|one| {
            let words = one.accessible_name.as_deref()?;
            words.contains(&want).then_some((one, words))
        })
        .collect();
    named.sort_by(|(a, _), (b, _)| (a.rect[2] * a.rect[3]).total_cmp(&(b.rect[2] * b.rect[3])));
    let by_key = named.iter().find(|(one, _)| {
        let key = one.key.as_deref().unwrap_or("");
        key.rsplit('/').next() == Some(name)
    });
    let found = by_key
        .or_else(|| named.iter().find(|(_, words)| words.starts_with(&want)))
        .or_else(|| named.first());
    found.map(|(one, words)| ((*words).to_owned(), one.rect))
}

pub fn box_of(rt: &Window, name: &str) -> [f32; 4] {
    find_box(rt, name)
        .unwrap_or_else(|| panic!("no box of {name}"))
        .1
}

pub fn box_words(rt: &Window, name: &str) -> String {
    find_box(rt, name)
        .unwrap_or_else(|| panic!("no box of {name}"))
        .0
}

/// Presses the button with this name.
pub fn push(rt: &mut Window, label: &str) {
    let all = rt.elements();
    let found = all
        .iter()
        .filter(|one| {
            let name = one.accessible_name.as_deref().unwrap_or("");
            !one.exiting && one.visible[2] > 0.0 && name.starts_with(label)
        })
        .min_by(|a, b| (a.rect[2] * a.rect[3]).total_cmp(&(b.rect[2] * b.rect[3])));
    let place = found.unwrap_or_else(|| panic!("no button {label}")).rect;
    press_at(rt, middle(place));
}

pub fn offers(rt: &Window, label: &str) -> bool {
    rt.elements().iter().any(|one| {
        !one.exiting
            && one
                .accessible_name
                .as_deref()
                .is_some_and(|name| name.starts_with(label))
    })
}

/// Goes by Tab to the picture of the network, the element with the name that the host gave.
pub fn focus_net(rt: &mut Window) {
    for _ in 0..40 {
        let here = rt.elements().into_iter().find(|one| one.focused);
        let named = here.and_then(|one| one.accessible_name);
        if named.is_some_and(|name| name.contains("The net")) {
            rt.state.events.clear();
            return;
        }
        press(rt, Key::Tab);
    }
    panic!("Tab does not reach the network");
}

/// What a screen reader says now: announcements, and the part that the network points to.
pub fn spoken(rt: &mut Window) -> String {
    let heard = announced(rt);
    let all = seen(rt);
    let parts = all.iter().filter(|node| !node.active.is_empty());
    let named = parts.filter_map(|node| all.iter().find(|one| one.key == node.active));
    named.fold(heard, |words, node| words + "\n" + &node.name)
}

/// Replaces what the focused field holds.
pub fn rewrite(rt: &mut Window, text: &str) {
    press(rt, Key::End);
    for _ in 0..40 {
        rt.key(rune_kit_extended::rune::KeyEvent {
            key: Key::Backspace,
            mods: Mods::default(),
        });
    }
    crate::support::type_text(rt, text);
    settle(rt);
}

pub fn the_change(rt: &Window) -> PlanChange {
    let all = &rt.state.proposals;
    assert_eq!(all.len(), 1, "exactly one proposal: {all:?}");
    all[0].change.clone()
}
