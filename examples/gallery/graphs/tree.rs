//! The page `tree-diagram`: the people of a made-up company, to move, rename, add and delete.

use rune::El;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{Direction, EditHistory, Tree, TreeChange, TreeItem};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{
    GraphEdit, TreeDiagramEvent, TreeDiagramState, TreeDiagramView,
};

use super::super::{Gallery, export, layout};
use super::{choice, edit, reset, some};

/// Identity, name, role and the person above.
const PEOPLE: [(&str, &str, &str, &str); 24] = [
    ("ada", "Ada Berg", "Management", ""),
    ("ben", "Ben Ali", "Product", "ada"),
    ("cleo", "Cleo Roth", "Technology", "ada"),
    ("dan", "Dan Weiss", "Operations", "ada"),
    ("eva", "Eva Lind", "Design", "ben"),
    ("finn", "Finn Maas", "Research", "ben"),
    ("gus", "Gus Tran", "Platform", "cleo"),
    ("hana", "Hana Ito", "Apps", "cleo"),
    ("ida", "Ida Novak", "Quality", "cleo"),
    ("jon", "Jon Bell", "Support", "dan"),
    ("kai", "Kai Wolf", "Finance", "dan"),
    ("mia", "Mia Yilmaz", "Interface design", "eva"),
    ("nils", "Nils Hart", "Writing", "eva"),
    ("lia", "Lia Sand", "Servers", "gus"),
    ("max", "Max Horn", "Databases", "gus"),
    ("noa", "Noa Fink", "Phones", "hana"),
    ("ole", "Ole Dahl", "Desktop", "hana"),
    ("uma", "Uma Patel", "Web", "hana"),
    ("vic", "Vic Moreau", "Tests", "ida"),
    ("pia", "Pia Kern", "First line", "jon"),
    ("rui", "Rui Costa", "Second line", "jon"),
    ("sam", "Sam Okoro", "Training", "jon"),
    ("tess", "Tess Blom", "Accounts", "kai"),
    ("yann", "Yann Petit", "Purchasing", "kai"),
];

/// The state of the page.
pub struct Organization {
    history: EditHistory<Tree>,
    state: TreeDiagramState,
    said: String,
}

fn company() -> Option<Tree> {
    let items = PEOPLE.iter().map(|(id, name, role, above)| {
        let item = TreeItem::new(*id, *name).detail(*role);
        if above.is_empty() {
            item
        } else {
            item.below(*above)
        }
    });
    Tree::new(items.collect()).ok()
}

impl Organization {
    /// The company, open down to the third level.
    pub fn new() -> Option<Organization> {
        let company = company()?;
        let mut state = TreeDiagramState::new("tree");
        state.set_tree(company.clone());
        state.fold_from(2);
        // To the right all three levels show at a size that can be read, on a phone downwards.
        state.set_directions(Direction::Right, Direction::Down);
        Some(Organization {
            history: EditHistory::new(company),
            state,
            said: "Drag a person to somebody else. F2 renames, Alt and an arrow key move.".into(),
        })
    }

    fn reset(&mut self) {
        if let Some(company) = company() {
            self.state.set_tree(company.clone());
            self.state.select(None);
            self.state.fold_from(2);
            self.history = EditHistory::new(company);
            self.said = "As at the start".into();
        }
    }

    fn name(&self, id: &Id) -> String {
        let tree = self.history.now();
        let at = tree.position(id);
        at.map_or_else(String::new, |at| tree.items()[at].name().to_owned())
    }

    fn edit(&mut self, change: &GraphEdit<TreeChange>) {
        // Who goes has a name only before.
        let gone = match change {
            GraphEdit::Proposed(TreeChange::Remove(ids)) => ids.first().map(|id| self.name(id)),
            _ => None,
        };
        let said = edit(&mut self.history, change, |change| match change {
            TreeChange::Add(items) => format!("Added {}", some(items.len(), "person", "people")),
            TreeChange::Remove(_) => format!("Deleted {}", gone.as_deref().unwrap_or("")),
            TreeChange::Place { .. } => "Moved".into(),
            TreeChange::Rename { name, .. } => format!("Renamed to {name}"),
        });
        if let Some(said) = said {
            self.said = match change {
                GraphEdit::Proposed(TreeChange::Place { id, parent, .. }) if said == "Moved" => {
                    let name = self.name(id);
                    match parent {
                        Some(parent) => format!("Moved {name} below {}", self.name(parent)),
                        None => format!("Moved {name} to the top"),
                    }
                }
                _ => said,
            };
        }
        self.state.show(&self.history);
    }

    fn event(&mut self, event: &TreeDiagramEvent) {
        let name = |id: &Id| self.name(id);
        self.said = match event {
            TreeDiagramEvent::Activated(id) => format!("Went to: {}", name(id)),
            TreeDiagramEvent::FoldedAll(true) => "Everything closed".into(),
            TreeDiagramEvent::FoldedAll(false) => "Everything opened".into(),
            TreeDiagramEvent::Folded { id, folded: true } => format!("Closed: {}", name(id)),
            TreeDiagramEvent::Folded { id, folded: false } => format!("Opened: {}", name(id)),
            // The view shows what is selected. Also what a later version adds.
            _ => return,
        };
    }
}

fn own(g: &Gallery) -> &TreeDiagramState {
    &g.graphs
        .tree
        .as_ref()
        .unwrap_or_else(|| unreachable!())
        .state
}

fn own_mut(g: &mut Gallery) -> &mut TreeDiagramState {
    &mut g
        .graphs
        .tree
        .as_mut()
        .unwrap_or_else(|| unreachable!())
        .state
}

/// The page.
pub fn page(state: &Gallery, k: &Kit) -> Option<El> {
    let tree = state.graphs.tree.as_ref()?;
    // The view chooses the direction for its room, so it comes first.
    let view = TreeDiagramView::new("The people of the company", own, own_mut)
        .on_event(|g: &mut Gallery, event, _| {
            if let Some(tree) = &mut g.graphs.tree {
                tree.event(&event);
            }
        })
        .on_edit(|g: &mut Gallery, change, _| {
            if let Some(tree) = &mut g.graphs.tree {
                tree.edit(&change);
            }
        })
        .build_in(state, k, &mut state.layers.borrow_mut());
    let view = export::on(state, k, "tree", own, view);
    let right = tree.state.direction() == Direction::Right;
    let names = ["Downwards", "To the right"];
    let way = choice(
        k,
        "tree/way",
        ("Direction", 110.0),
        &names,
        usize::from(right),
        |g, at| {
            if let Some(tree) = &mut g.graphs.tree {
                tree.state
                    .set_direction([Direction::Down, Direction::Right][at.min(1)]);
            }
        },
    );
    let reset = reset(k, "tree/reset", &tree.history, |g| {
        if let Some(tree) = &mut g.graphs.tree {
            tree.reset();
        }
    });
    let said = layout::status(k, "tree/said", &tree.said);
    Some(layout::told(
        k,
        Some(layout::controls(k, [way, reset])),
        said,
        layout::panel(k, view),
        None,
    ))
}
