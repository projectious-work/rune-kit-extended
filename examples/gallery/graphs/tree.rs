//! The page `tree-diagram`: the people of a made-up company.

use rune::El;
use rune_kit_extended::model::base::Id;
use rune_kit_extended::model::graph::{Direction, Tree, TreeItem};
use rune_kit_extended::rune_kit::Kit;
use rune_kit_extended::view::graph::{TreeDiagramEvent, TreeDiagramState, TreeDiagramView};

use super::super::{Gallery, export, layout};
use super::choice;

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
    state: TreeDiagramState,
    said: String,
}

impl Organization {
    /// The company, open down to the third level.
    pub fn new() -> Option<Organization> {
        let items = PEOPLE.iter().map(|(id, name, role, above)| {
            let item = TreeItem::new(*id, *name).detail(*role);
            if above.is_empty() {
                item
            } else {
                item.below(*above)
            }
        });
        let mut state = TreeDiagramState::new("tree");
        state.set_tree(Tree::new(items.collect()).ok()?);
        state.fold_from(2);
        // To the right all three levels show at a size that can be read, on a phone downwards.
        state.set_directions(Direction::Right, Direction::Down);
        Some(Organization {
            state,
            said: "Space opens and closes the selected person.".into(),
        })
    }

    fn event(&mut self, event: &TreeDiagramEvent) {
        let name = |id: &Id| {
            let tree = self.state.tree();
            let at = tree.position(id);
            at.map_or_else(String::new, |at| tree.items()[at].name().to_owned())
        };
        self.said = match event {
            TreeDiagramEvent::Selected(Some(id)) => format!("Selected: {}", name(id)),
            TreeDiagramEvent::Selected(None) => "Nobody selected".into(),
            TreeDiagramEvent::Activated(id) => format!("Went to: {}", name(id)),
            TreeDiagramEvent::FoldedAll(true) => "Everything closed".into(),
            TreeDiagramEvent::FoldedAll(false) => "Everything opened".into(),
            TreeDiagramEvent::Folded { id, folded: true } => format!("Closed: {}", name(id)),
            TreeDiagramEvent::Folded { id, folded: false } => format!("Opened: {}", name(id)),
            // Also what a later version adds.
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
        .build_in(state, k, &mut state.standard.layers.borrow_mut());
    let view = export::on(state, k, "tree", own, view);
    let right = tree.state.direction() == Direction::Right;
    let names = ["Downwards", "To the right"];
    let controls = [choice(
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
    )];
    let said = layout::status(k, "tree/said", &tree.said);
    Some(layout::told(
        k,
        Some(layout::controls(k, controls)),
        said,
        layout::panel(k, view),
        None,
    ))
}
