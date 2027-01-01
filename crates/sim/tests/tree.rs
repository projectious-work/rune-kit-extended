//! The scene tree along the journeys of `scene-tree@v1`.
#![allow(clippy::unwrap_used)]
#![cfg(feature = "tree")]

use std::time::Duration;

#[cfg(feature = "serde")]
use rune_kit_extended_sim::tree;
use rune_kit_extended_sim::tree::{
    MAX_DEPTH, Matrix2, Matrix3, NO_PARENT, Node, NodeId, Place2, Place3, Placing, Tree, TreeFrame,
};
use rune_kit_extended_sim::{Digest, Model, Random, Settings, Simulation, Step};

/// A quarter turn about y: what looked along +z looks along +x.
const QUARTER: [f32; 4] = [0.0, 0.707_106_77, 0.0, 0.707_106_77];

fn near<const N: usize>(a: [f32; N], b: [f32; N]) {
    let far = a.iter().zip(b).any(|(a, b)| (a - b).abs() > 1e-4);
    assert!(!far, "{a:?} is not {b:?}");
}

fn names<'a>(nodes: impl Iterator<Item = (NodeId, &'a Node<u8>)>) -> Vec<&'a str> {
    nodes.map(|(_, node)| node.name.as_str()).collect()
}

/// crane ( arm ( hook ), cabin ), truck
fn yard() -> (Tree<u8>, [NodeId; 5]) {
    let mut tree = Tree::new();
    let node = |name: &str| Node::new(1).named(name);
    let crane = node("crane").at([10.0, 0.0, 0.0]).turned(QUARTER);
    let crane = tree.insert(None, crane).unwrap();
    let arm = node("arm").at([0.0, 5.0, 0.0]);
    let arm = tree.insert(Some(crane), arm).unwrap();
    let cabin = tree.insert(Some(crane), node("cabin")).unwrap();
    let hook = node("hook").at([0.0, 0.0, 4.0]);
    let hook = tree.insert(Some(arm), hook).unwrap();
    let truck = tree.insert(None, node("truck")).unwrap();
    (tree, [crane, arm, hook, cabin, truck])
}

#[test]
fn stg001_a_node_stands_in_relation_to_its_parent() {
    let (mut tree, [crane, _, hook, ..]) = yard();
    near(tree.matrix(hook).unwrap().origin(), [14.0, 5.0, 0.0]);
    let place = tree.place(crane).unwrap();
    tree.set_place(crane, place.at([0.0; 3]).scaled([2.0; 3]))
        .unwrap();
    let matrix = tree.matrix(hook).unwrap();
    near(matrix.origin(), [8.0, 10.0, 0.0]);
    near(matrix.direction([0.0, 0.0, 1.0]), [2.0, 0.0, 0.0]);
    near(matrix.point([0.0, 0.0, 1.0]), [10.0, 10.0, 0.0]);
}

#[test]
fn stg002_nodes_are_visited_parents_first_and_in_order() {
    let (mut tree, [crane, arm, hook, cabin, truck]) = yard();
    assert_eq!(
        names(tree.walk()),
        ["crane", "arm", "hook", "cabin", "truck"]
    );
    assert_eq!(names(tree.branch(arm)), ["arm", "hook"]);
    tree.set_order(cabin, 0).unwrap();
    tree.set_order(crane, 99).unwrap();
    assert_eq!(
        names(tree.walk()),
        ["truck", "crane", "cabin", "arm", "hook"]
    );
    assert_eq!(tree.roots().collect::<Vec<_>>(), [truck, crane]);
    assert_eq!(tree.children(crane).collect::<Vec<_>>(), [cabin, arm]);
    assert_eq!(tree.parent(hook), Some(arm));
    assert_eq!(tree.parent(crane), None);
}

#[test]
fn stg003_a_node_is_found_by_the_path_of_names() {
    let (mut tree, [crane, _, hook, ..]) = yard();
    assert_eq!(tree.find(None, "crane/arm/hook"), Some(hook));
    assert_eq!(tree.find(Some(crane), "arm/hook"), Some(hook));
    assert_eq!(tree.find(Some(crane), ""), Some(crane));
    assert_eq!(tree.find(None, "crane/hook"), None);
    assert_eq!(tree.find(None, ""), None);
    tree.rename(hook, "claw").unwrap();
    assert_eq!(tree.find(None, "crane/arm/hook"), None);
}

#[test]
fn stg004_an_identity_is_not_given_twice() {
    let (mut tree, [crane, arm, hook, cabin, truck]) = yard();
    let taken: Vec<_> = tree
        .remove(crane)
        .unwrap()
        .into_iter()
        .map(|t| t.0)
        .collect();
    assert_eq!(taken, [crane, arm, hook, cabin]);
    assert_eq!(tree.len(), 1);
    let new: Vec<_> = (0..4)
        .map(|n| tree.insert(None, Node::new(n)).unwrap())
        .collect();
    for old in taken {
        assert!(!new.contains(&old) && !tree.contains(old));
        assert_eq!(tree.remove(old).unwrap_err().code(), "unknown_id");
        assert!(tree.matrix(old).is_none() && tree.copy(old).is_none());
        assert!(!tree.is_shown(old) && tree.frame().position(old).is_none());
    }
    assert!(tree.contains(truck));
}

#[test]
fn stg005_hidden_nodes_hide_what_is_below() {
    let (mut tree, [_, arm, hook, cabin, _]) = yard();
    tree.set_hidden(arm, true).unwrap();
    assert!(!tree.is_shown(hook) && tree.is_shown(cabin));
    assert_eq!(tree.frame().shown(), [true, false, false, true, true]);
}

#[test]
fn stg010_a_node_moves_to_another_parent_and_never_below_itself() {
    let (mut tree, [crane, arm, hook, _, truck]) = yard();
    assert_eq!(
        tree.move_under(crane, Some(hook)).unwrap_err().code(),
        "cycle"
    );
    assert_eq!(
        tree.move_under(crane, Some(crane)).unwrap_err().code(),
        "cycle"
    );
    tree.move_under(arm, Some(truck)).unwrap();
    near(tree.matrix(hook).unwrap().origin(), [0.0, 5.0, 4.0]);
    assert_eq!(
        names(tree.walk()),
        ["crane", "cabin", "truck", "arm", "hook"]
    );
}

#[test]
fn stg011_what_is_handed_over_stays_where_it_is() {
    let (mut tree, [crane, _, hook, _, truck]) = yard();
    let tilt = Place3::default()
        .at([-3.0, 1.0, 2.0])
        .turned([0.3, -0.2, 0.5, 0.7]);
    tree.set_place(truck, tilt.scaled([0.5; 3])).unwrap();
    let before = tree.matrix(hook).unwrap();
    for parent in [Some(truck), None, Some(crane)] {
        tree.hand_to(hook, parent).unwrap();
        let after = tree.matrix(hook).unwrap();
        for (a, b) in before.0.into_iter().zip(after.0) {
            near(a, b);
        }
    }
    tree.set_place(truck, tilt.scaled([0.0; 3])).unwrap();
    let refused = tree.hand_to(hook, Some(truck)).unwrap_err();
    assert_eq!(refused.code(), "invalid_number");
    assert_eq!(tree.parent(hook), Some(crane), "nothing changed");
}

#[test]
fn stg012_nodes_follow_places_in_the_world() {
    let (mut tree, [crane, arm, hook, _, truck]) = yard();
    tree.set_place(arm, tree.place(arm).unwrap().scaled([2.0; 3]))
        .unwrap();
    // The crane moves too, and the hook still ends where it was asked to be.
    let places = [
        (hook, [1.0, 2.0, 3.0], QUARTER),
        (crane, [7.0, 0.0, 7.0], [0.0, 0.0, 0.0, 1.0]),
    ];
    tree.follow(places).unwrap();
    near(tree.matrix(crane).unwrap().origin(), [7.0, 0.0, 7.0]);
    near(tree.matrix(hook).unwrap().origin(), [1.0, 2.0, 3.0]);
    near(
        tree.matrix(hook).unwrap().direction([0.0, 0.0, 1.0]),
        [2.0, 0.0, 0.0],
    );
    let before = tree.frame();
    let bad = [(truck, [1.0; 3], QUARTER), (hook, [f32::NAN; 3], QUARTER)];
    assert_eq!(tree.follow(bad).unwrap_err().code(), "invalid_number");
    assert_eq!(tree.frame(), before, "all stay");
}

#[test]
fn stg013_two_dimensions_have_the_same_names() {
    let mut tree: Tree<(), Place2> = Tree::default();
    let arm = Node::new(())
        .at([1.0, 0.0])
        .turned(std::f32::consts::FRAC_PI_2);
    let arm = tree.insert(None, arm).unwrap();
    let hand = Node::new(()).at([2.0, 0.0]).scaled([1.0, -3.0]);
    let hand = tree.insert(Some(arm), hand).unwrap();
    let before = tree.matrix(hand).unwrap();
    near(before.origin(), [1.0, 2.0]);
    tree.hand_to(hand, None).unwrap();
    let Matrix2(after) = tree.matrix(hand).unwrap();
    for (a, b) in before.0.into_iter().zip(after) {
        near(a, b);
    }
    tree.follow([(hand, [5.0, 5.0], 1.0)]).unwrap();
    near(tree.matrix(hand).unwrap().point([0.0; 2]), [5.0, 5.0]);
    assert_eq!(tree.place(hand).unwrap().scale[1], -3.0);
}

#[test]
fn stg020_a_frame_agrees_with_the_tree_and_never_changes() {
    let (mut tree, [crane, _, hook, ..]) = yard();
    let frame = tree.frame();
    assert_eq!(frame.parents(), [NO_PARENT, 0, 1, 0, NO_PARENT]);
    for (at, id) in frame.ids().iter().enumerate() {
        assert_eq!(frame.position(*id), Some(at));
        assert_eq!(frame.matrices()[at], tree.matrix(*id).unwrap());
    }
    let kept = frame.clone();
    tree.set_place(crane, Place3::default()).unwrap();
    assert_eq!(frame, kept);
    assert_eq!(
        tree.frame().layout(),
        frame.layout(),
        "a move keeps the layout"
    );
    tree.remove(hook).unwrap();
    assert_ne!(tree.frame().layout(), frame.layout());
    // After going back, other nodes may have the same identities, but never the same layout.
    let mut again = tree.clone();
    assert_eq!(again.frame().layout(), tree.frame().layout());
    let a = tree.insert(None, Node::new(1)).unwrap();
    let b = again.insert(None, Node::new(2)).unwrap();
    assert_eq!(a, b);
    assert_ne!(again.frame().layout(), tree.frame().layout());
}

#[test]
fn stg021_between_two_frames_turns_keep_their_size() {
    let (mut tree, [crane, _, hook, ..]) = yard();
    tree.set_place(crane, Place3::default()).unwrap();
    let first = tree.frame();
    tree.set_place(crane, Place3::default().turned(QUARTER))
        .unwrap();
    let new = tree.insert(Some(hook), Node::new(3)).unwrap();
    let next = tree.frame();
    let half = first.blend(&next, 0.5);
    let Matrix3([x, _, z, _]) = half.matrices()[0];
    let diagonal = 0.5_f32.sqrt();
    near(z, [diagonal, 0.0, diagonal]);
    near(x, [diagonal, 0.0, -diagonal]);
    let at = next.position(new).unwrap();
    assert_eq!(half.matrices()[at], next.matrices()[at]);
    assert_eq!(first.blend(&next, 1.0), next);
    assert_eq!(first.blend(&next, f64::NAN), next);
}

#[test]
fn stg022_a_branch_is_set_up_again() {
    let (mut tree, [crane, _, _, _, truck]) = yard();
    let branch = tree.copy(crane).unwrap();
    let second = tree.paste(Some(truck), &branch).unwrap();
    assert_eq!(
        names(tree.branch(second)),
        ["crane", "arm", "hook", "cabin"]
    );
    let hook = tree.find(Some(second), "arm/hook").unwrap();
    near(tree.matrix(hook).unwrap().origin(), [14.0, 5.0, 0.0]);
    assert_eq!(tree.copy(second).unwrap(), branch);
    let parents: Vec<_> = branch.nodes().map(|(parent, _)| parent).collect();
    assert_eq!(parents, [None, Some(0), Some(1), Some(0)]);
}

#[cfg(feature = "serde")]
#[test]
fn stg030_a_stored_branch_is_checked() {
    let (mut tree, [crane, ..]) = yard();
    let text = serde_json::to_string(&tree.copy(crane).unwrap()).unwrap();
    let read: tree::Branch<u8> = serde_json::from_str(&text).unwrap();
    assert!(tree.paste(None, &read).is_ok());
    let count = tree.len();
    for (from, to, code) in [
        ("[1,{", "[7,{", "invalid_shape"),
        ("[1,{", "[4294967295,{", "invalid_shape"),
        ("[4294967295,{", "[0,{", "invalid_shape"),
        ("10.0", "1e30", "invalid_number"),
    ] {
        let wrong = text.replacen(from, to, 1);
        assert_ne!(wrong, text);
        let read: tree::Branch<u8> = serde_json::from_str(&wrong).unwrap();
        assert_eq!(tree.paste(None, &read).unwrap_err().code(), code);
    }
    let empty: tree::Branch<u8> = serde_json::from_str("{\"nodes\":[]}").unwrap();
    assert_eq!(
        tree.paste(None, &empty).unwrap_err().code(),
        "invalid_shape"
    );
    assert_eq!(tree.len(), count, "nothing was put");
}

#[test]
fn stg031_impossible_numbers_and_too_deep_trees_are_refused() {
    let (mut tree, [crane, ..]) = yard();
    for bad in [
        Place3::default().at([0.0, f32::NAN, 0.0]),
        Place3::default().at([0.0, 2.0e6, 0.0]),
        Place3::default().turned([0.0; 4]),
        Place3::default().scaled([1.0, f32::INFINITY, 1.0]),
    ] {
        assert_eq!(
            tree.set_place(crane, bad).unwrap_err().code(),
            "invalid_number"
        );
        let node = Node::new(0).placed(bad);
        assert_eq!(
            tree.insert(None, node).unwrap_err().code(),
            "invalid_number"
        );
    }
    let mut line = Tree::new();
    let mut above = None;
    let large = Node::new(0).scaled([1.0e6; 3]);
    for _ in 0..MAX_DEPTH {
        above = Some(line.insert(above, large.clone()).unwrap());
    }
    let more = line.insert(above, large.clone()).unwrap_err();
    assert_eq!(more.code(), "limit_exceeded");
    let top = line.insert(None, large.clone()).unwrap();
    let root = line.roots().next().unwrap();
    let more = line.move_under(root, Some(top)).unwrap_err();
    assert_eq!(more.code(), "limit_exceeded");
    let frame = line.frame();
    assert!(!frame.shown()[MAX_DEPTH - 1], "too large to draw");
    assert!(frame.matrices().iter().all(Place3::is_finite));
}

/// Random calls on a tree, as a model.
#[derive(Clone)]
struct Garden(Tree<u32>);

impl Model for Garden {
    type Command = ();
    type State = TreeFrame;

    fn step(&mut self, step: &mut Step<'_, ()>) {
        let random = step.random.stream("garden");
        let ids: Vec<NodeId> = self.0.walk().map(|(id, _)| id).collect();
        let some = |random: &mut Random| random.pick(&ids).copied();
        let point = |random: &mut Random| [(); 3].map(|()| random.range(-9.0, 9.0) as f32);
        let (a, b) = (some(random), some(random));
        let (at, [x, y, z]) = (point(random), point(random));
        match random.below(8) {
            0 if ids.len() > 30 => drop(self.0.remove(a.unwrap())),
            1 if a.is_some() => drop(self.0.move_under(a.unwrap(), b)),
            2 if a.is_some() => drop(self.0.hand_to(a.unwrap(), b)),
            3 if a.is_some() => drop(self.0.follow([(a.unwrap(), at, [x, y, z, 1.0])])),
            4 if a.is_some() => {
                let copy = self.0.copy(a.unwrap()).unwrap();
                if ids.len() < 200 {
                    drop(self.0.paste(b, &copy));
                }
            }
            _ => drop(self.0.insert(a, Node::new(1).at(at).turned([x, y, z, 1.0]))),
        }
    }

    fn state(&self) -> TreeFrame {
        self.0.frame()
    }

    fn digest(&self, digest: &mut Digest) {
        self.0.digest(digest, |data, d| d.u64(u64::from(*data)));
    }
}

#[test]
fn stg032_a_run_with_a_tree_repeats_exactly_and_stays_whole() {
    let settings = Settings::new(Duration::from_millis(10)).unwrap().seed(3);
    let mut run = Simulation::new(Garden(Tree::new()), settings);
    for _ in 0..3_000 {
        run.run(1);
        let (tree, frame) = (&run.model().0, &run.latest().state);
        assert_eq!(tree.len(), frame.len());
        for ((id, _), parent) in tree.walk().zip(frame.parents()) {
            let above = (*parent != NO_PARENT).then(|| frame.ids()[*parent as usize]);
            assert_eq!(tree.parent(id), above);
            assert!(above.is_none_or(|above| tree.children(above).any(|c| c == id)));
        }
    }
    let mut again = Simulation::replay(Garden(Tree::new()), run.recording().clone()).unwrap();
    again.run(u64::MAX);
    assert_eq!(again.diverged(), None);
    assert_eq!(again.latest(), run.latest());
}
