//! `tree-diagram@v2`: the arrangement of a hierarchy.

use super::{Direction, MOST_TREE_ITEMS, Tree, TreeItem, TreePlaces};
use crate::model::base::{Id, ModelError};

const CARD: [f32; 2] = [100.0, 40.0];
const GAP: [f32; 2] = [20.0, 30.0];

fn tree(parents: &[Option<usize>]) -> Tree {
    let items = parents.iter().enumerate().map(|(at, parent)| {
        let item = TreeItem::new(at.to_string(), format!("Entry {at}"));
        match parent {
            Some(parent) => item.below(parent.to_string()),
            None => item,
        }
    });
    Tree::new(items.collect()).expect("a tree")
}

fn next(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    (*seed >> 33) as usize
}

fn check(tree: &Tree, places: &TreePlaces, direction: Direction) {
    let along = direction.along();
    let mut of = vec![None; tree.items().len()];
    let mut levels: Vec<Vec<f32>> = Vec::new();
    for &(at, place) in places.cards() {
        assert!(place.iter().all(|v| v.is_finite() && *v >= 0.0));
        of[at] = Some(place);
        levels.resize(levels.len().max(tree.level(at) + 1), Vec::new());
        levels[tree.level(at)].push(place[1 - along]);
    }
    for (level, mut across) in levels.into_iter().enumerate() {
        // The entries of a level come in order, so that none stands before an earlier one.
        assert!(across.is_sorted(), "level {level}: {across:?}");
        across.dedup_by(|b, a| *b - *a >= CARD[1 - along] + GAP[1 - along] - 0.1);
        assert!(across.len() <= 1, "two cards touch in level {level}");
    }
    for &(at, place) in places.cards() {
        let below: Vec<f32> = tree
            .children(at)
            .iter()
            .filter_map(|c| of[*c].map(|p| p[1 - along]))
            .collect();
        if let (Some(first), Some(last)) = (below.first(), below.last()) {
            assert!((f32::midpoint(*first, *last) - place[1 - along]).abs() < 0.1);
        }
    }
}

#[test]
fn trd_010_cards_stand_over_the_middle_of_those_below_and_never_over_each_other() {
    let mut seed = 5;
    for count in 1..120 {
        let parents: Vec<_> = (0..count)
            .map(|at| (at > 0 && !next(&mut seed).is_multiple_of(9)).then(|| next(&mut seed) % at))
            .collect();
        let tree = tree(&parents);
        for direction in [Direction::Down, Direction::Right] {
            let all = tree.arranged(|_| false, direction, CARD, GAP);
            assert_eq!(all.cards().len(), count);
            check(&tree, &all, direction);
            assert_eq!(all, tree.arranged(|_| false, direction, CARD, GAP));
            let some = tree.arranged(|at| at % 3 == 1, direction, CARD, GAP);
            check(&tree, &some, direction);
        }
    }
}

#[test]
fn trd_011_folding_hides_all_below_and_makes_the_drawing_smaller() {
    let tree = tree(&[None, Some(0), Some(0), Some(1), Some(1), Some(3)]);
    let of = |folded: usize| {
        let places = tree.arranged(|at| at == folded, Direction::Down, CARD, GAP);
        let shown: Vec<usize> = places.cards().iter().map(|(at, _)| *at).collect();
        (shown, places.size())
    };
    assert_eq!(of(9), (vec![0, 1, 3, 5, 4, 2], [280.0, 250.0]));
    assert_eq!(of(1), (vec![0, 1, 2], [220.0, 110.0]));
    assert_eq!(of(0), (vec![0], CARD));
    assert_eq!((tree.below(0), tree.below(1), tree.below(5)), (5, 3, 0));
}

#[test]
fn trd_012_bad_hierarchies_are_refused() {
    let item = |id: &str| TreeItem::new(id, id);
    let twice = Tree::new(vec![item("a"), item("a")]);
    assert_eq!(twice, Err(ModelError::DuplicateId { id: Id::new("a") }));
    let unknown = Tree::new(vec![item("a").below("b")]);
    assert_eq!(unknown, Err(ModelError::UnknownId { id: Id::new("b") }));
    let itself = Tree::new(vec![item("a").below("a")]);
    let ids = vec![Id::new("a")];
    assert_eq!(itself, Err(ModelError::ParentCycle { ids }));
    let ring = vec![
        item("r"),
        item("a").below("c"),
        item("b").below("a"),
        item("c").below("b"),
    ];
    let ids = ["a", "b", "c"].map(Id::new).to_vec();
    assert_eq!(Tree::new(ring), Err(ModelError::ParentCycle { ids }));
    let many = (0..=MOST_TREE_ITEMS)
        .map(|i| item(&i.to_string()))
        .collect();
    let limit = "tree_items";
    assert_eq!(Tree::new(many), Err(ModelError::LimitExceeded { limit }));
}

/// The largest trees of the worst shapes: a chain, a comb, all below one, and a chain of fans.
#[test]
fn trd_013_the_largest_trees_are_arranged_without_a_stall() {
    let shapes: [fn(usize) -> usize; 4] = [
        |at| at - 1,
        |at| if at % 2 == 0 { at - 2 } else { at - 1 },
        |_| 0,
        |at| (at - 1) / 100 * 100,
    ];
    for shape in shapes {
        let parents: Vec<_> = (0..MOST_TREE_ITEMS)
            .map(|at| (at > 0).then(|| shape(at)))
            .collect();
        let tree = tree(&parents);
        let places = tree.arranged(|_| false, Direction::Down, CARD, GAP);
        assert_eq!(places.cards().len(), MOST_TREE_ITEMS);
        check(&tree, &places, Direction::Down);
    }
}
