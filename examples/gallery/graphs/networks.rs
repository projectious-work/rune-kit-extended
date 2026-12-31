//! The page `networks`: made-up packages and what they need, arranged in five ways, to move,
//! link, rename, add and delete.

use rune::El;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{
    Arrangement, Direction, EditHistory, Network, NetworkChange, NetworkNode,
};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{GraphEdit, NetworkMapEvent, NetworkMapState, NetworkMapView};

use super::super::{Gallery, export, layout};
use super::{choice, edit, reset, some};

const WAYS: [(&str, Arrangement); 5] = [
    ("Forces", Arrangement::Forces),
    ("Right", Arrangement::Layers(Direction::Right)),
    ("Down", Arrangement::Layers(Direction::Down)),
    ("Rings", Arrangement::Rings),
    ("Circle", Arrangement::Circle),
];
const SIZES: [(&str, usize); 3] = [("120", 120), ("600", 600), ("2,500", 2_500)];

const AREAS: [&str; 6] = ["Core", "Text", "Drawing", "Data", "Network", "Tools"];
const THINGS: [&str; 20] = [
    "arena", "buffer", "cache", "color", "codec", "date", "event", "file", "font", "grid", "image",
    "index", "layout", "log", "parser", "path", "query", "shape", "stream", "table",
];

/// The state of the page.
pub struct Networks {
    history: EditHistory<Network>,
    state: NetworkMapState,
    /// The arrangement after every step, and which of them shows: undo brings it back too.
    ways: Vec<usize>,
    step: usize,
    size: usize,
    said: String,
}

/// So many packages; most need some of their own area, and all in the end the core.
fn network(count: usize, how: Arrangement) -> Option<Network> {
    // A fixed row of numbers that looks random.
    let mut seed = 7_u64;
    let mut next = move |most: usize| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(seed >> 33).unwrap_or(0) % most.max(1)
    };
    let id = |n: usize| Id::new(format!("p{n}"));
    let mut needs = vec![0_u16; count];
    let mut links = Vec::new();
    for n in 1..count {
        let area = n % AREAS.len();
        let others = 1 + next(5) / 3;
        for _ in 0..others {
            // One of the first of its area, or now and then any package before it.
            let to = if next(8) == 0 {
                next(n)
            } else {
                (next(n / 12 + 1) * AREAS.len() + area) % n
            };
            if to != n && !links.contains(&(id(n), id(to))) {
                needs[to] += 1;
                links.push((id(n), id(to)));
            }
        }
    }
    let nodes = (0..count).map(|n| {
        let area = AREAS[n % AREAS.len()];
        let thing = THINGS[n / AREAS.len() % THINGS.len()];
        let round = n / (AREAS.len() * THINGS.len());
        let name = if round == 0 {
            format!("{}-{thing}", area.to_lowercase())
        } else {
            format!("{}-{thing}-{}", area.to_lowercase(), round + 1)
        };
        NetworkNode::new(format!("p{n}"), name)
            .group(area)
            .weight(1.0 + f32::from(needs[n]))
    });
    Network::new(nodes.collect(), &links, how).ok()
}

impl Networks {
    /// The smallest network; `None` for data that the model refuses.
    pub fn new() -> Option<Networks> {
        let network = network(SIZES[0].1, WAYS[0].1)?;
        let mut state = NetworkMapState::new("networks");
        state.set_network(network.clone());
        Some(Networks {
            history: EditHistory::new(network),
            state,
            ways: vec![0],
            step: 0,
            size: 0,
            said: "Drag a dot to move it.".into(),
        })
    }

    fn way(&self) -> usize {
        self.ways.get(self.step).copied().unwrap_or(0)
    }

    /// Begins with the packages as they come.
    fn start(&mut self, size: usize) {
        let way = self.way();
        if let Some(network) = network(SIZES[size].1, WAYS[way].1) {
            self.size = size;
            self.state.set_network(network.clone());
            self.state.select(None);
            self.history = EditHistory::new(network);
            (self.ways, self.step) = (vec![way], 0);
            self.said = format!("{} packages, as at the start", SIZES[size].0);
        }
    }

    /// Another arrangement of the packages as they are now, as a step to undo.
    fn arrange(&mut self, way: usize) {
        let Ok(work) = self.history.now().rearrange(WAYS[way].1) else {
            return;
        };
        let change = NetworkChange::Arrange(work.finish().places());
        if self.history.apply(&change).is_ok() {
            self.stepped(way);
            self.said = format!("Arranged: {}", WAYS[way].0);
            self.state.show(&self.history);
        }
    }

    fn stepped(&mut self, way: usize) {
        self.ways.truncate(self.step + 1);
        self.ways.push(way);
        self.step += 1;
    }

    fn edit(&mut self, change: &GraphEdit<NetworkChange>) {
        let mut accepted = false;
        let (undoes, redoes) = (self.history.can_undo(), self.history.can_redo());
        let said = edit(&mut self.history, change, |change| {
            let packages = |count| some(count, "package", "packages");
            let links = |count| some(count, "link", "links");
            match change {
                NetworkChange::Add { nodes, links: new } if nodes.is_empty() => {
                    format!("Added {}", links(new.len()))
                }
                NetworkChange::Add { nodes, .. } => format!("Added {}", packages(nodes.len())),
                NetworkChange::Remove { nodes, links: old } if nodes.is_empty() => {
                    format!("Deleted {}", links(old.len()))
                }
                NetworkChange::Remove { nodes, .. } => {
                    format!("Deleted {}", packages(nodes.len()))
                }
                NetworkChange::Move { nodes, .. } => format!("Moved {}", packages(nodes.len())),
                NetworkChange::Rename { name, .. } => format!("Renamed to {name}"),
                NetworkChange::Arrange(_) => "Arranged".into(),
            }
        });
        match change {
            GraphEdit::Undo if undoes => self.step = self.step.saturating_sub(1),
            GraphEdit::Redo if redoes => self.step += 1,
            GraphEdit::Proposed(_) => {
                accepted = said
                    .as_ref()
                    .is_some_and(|said| !said.starts_with("Refused"));
            }
            _ => {}
        }
        if accepted {
            self.stepped(self.way());
        }
        if let Some(said) = said {
            self.said = said;
        }
        self.state.show(&self.history);
    }

    fn event(&mut self, event: &NetworkMapEvent) {
        let name = |id: &Id| {
            let network = self.state.network();
            let at = network.position(id);
            at.map_or_else(String::new, |at| network.nodes()[at].name().to_owned())
        };
        self.said = match event {
            NetworkMapEvent::Activated(id) => format!("Went to: {}", name(id)),
            // The view shows what is selected. Also what a later version adds.
            _ => return,
        };
    }
}

fn own(g: &Gallery) -> &NetworkMapState {
    &g.graphs
        .networks
        .as_ref()
        .unwrap_or_else(|| unreachable!())
        .state
}

fn own_mut(g: &mut Gallery) -> &mut NetworkMapState {
    &mut g
        .graphs
        .networks
        .as_mut()
        .unwrap_or_else(|| unreachable!())
        .state
}

fn change(g: &mut Gallery, f: impl FnOnce(&mut Networks)) {
    if let Some(networks) = &mut g.graphs.networks {
        f(networks);
    }
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> Option<El> {
    let networks = state.graphs.networks.as_ref()?;
    let ways = WAYS.map(|(name, _)| name);
    let sizes = SIZES.map(|(name, _)| name);
    let controls = [
        choice(
            k,
            "networks/way",
            ("Arrangement", 70.0),
            &ways,
            networks.way(),
            |g, at| {
                change(g, |n| n.arrange(at));
            },
        ),
        choice(
            k,
            "networks/size",
            ("Packages", 70.0),
            &sizes,
            networks.size,
            |g, at| {
                change(g, |n| n.start(at));
            },
        ),
        reset(k, "networks/reset", &networks.history, |g| {
            change(g, |n| n.start(n.size));
        }),
    ];
    let said = layout::status(k, "networks/said", &networks.said);
    let view = NetworkMapView::new("Packages and what they need", own, own_mut)
        .on_event(|g: &mut Gallery, event, _| {
            if let Some(networks) = &mut g.graphs.networks {
                networks.event(&event);
            }
        })
        .on_edit(|g: &mut Gallery, edit, _| change(g, |n| n.edit(&edit)))
        .build_in(state, k, &mut state.layers.borrow_mut());
    let view = export::on(state, k, "networks", own, view);
    Some(layout::told(
        k,
        Some(layout::controls(k, controls)),
        said,
        layout::panel(k, view),
        None,
    ))
}
