//! Groups: elements that are chosen and moved together. Groups can stand in groups.

use std::collections::{HashMap, HashSet};

use super::drawing::Canvas;
use super::element::Element;
use super::frames::refit;
use crate::model::base::Id;

/// The groups that have all of their members among `chosen`.
pub(super) fn whole_groups(canvas: &Canvas, chosen: &HashSet<&Id>) -> HashSet<Id> {
    let mut whole: HashMap<&Id, bool> = HashMap::new();
    for element in canvas.elements() {
        let is = chosen.contains(&element.id);
        for group in &element.groups {
            *whole.entry(group).or_insert(true) &= is;
        }
    }
    let whole = whole.into_iter().filter(|(_, whole)| *whole);
    whole.map(|(id, _)| id.clone()).collect()
}

/// All that is chosen together with an element: its outermost group. For a user who has gone into the
/// group `inside`, it is the next group within that one, or the element alone.
pub fn whole(canvas: &Canvas, id: &Id, inside: Option<&Id>) -> Vec<Id> {
    let Some(element) = canvas.get(id) else {
        return Vec::new();
    };
    let within = inside.and_then(|inside| element.groups.iter().position(|g| g == inside));
    let deep = within.unwrap_or(element.groups.len());
    let Some(group) = deep.checked_sub(1).and_then(|at| element.groups.get(at)) else {
        return vec![element.id.clone()];
    };
    let members = canvas.elements().filter(|e| e.groups.contains(group));
    members.map(|e| e.id.clone()).collect()
}

/// Makes a group of elements and gives its identity. Groups that are chosen as a whole stay within it;
/// where the elements are a part of a group, the new one stands within that group. An element that is
/// chosen without the rest of its group leaves it. `None` for fewer than two elements; elements that
/// are a group already give that one.
pub fn group(canvas: &mut Canvas, ids: &[Id]) -> Option<Id> {
    let chosen: HashSet<&Id> = ids.iter().collect();
    let wholes = whole_groups(canvas, &chosen);
    let picked = canvas.elements().filter(|e| chosen.contains(&e.id));
    let picked: Vec<&Element> = picked.collect();
    let [first, _, ..] = picked.as_slice() else {
        return None;
    };
    // The groups around all of them, of which they are only a part.
    let at = |e: &Element, deep: usize| e.groups.iter().rev().nth(deep).cloned();
    let mut shared = 0;
    while let Some(group) = at(first, shared) {
        if picked
            .iter()
            .any(|e| at(e, shared).as_ref() != Some(&group))
        {
            break;
        }
        if wholes.contains(&group) {
            return Some(group);
        }
        shared += 1;
    }
    let apart = picked.iter().any(|e| e.frame != first.frame);
    let left: HashSet<Id> = picked
        .iter()
        .flat_map(|e| e.groups.iter().rev().skip(shared))
        .filter(|group| !wholes.contains(*group))
        .cloned()
        .collect();
    let new = canvas.free_id("group");
    canvas.change(ids, |element| {
        let outer = element.groups.len().saturating_sub(shared);
        let outer = element.groups.split_off(outer);
        element.groups.retain(|group| wholes.contains(group));
        element.groups.push(new.clone());
        element.groups.extend(outer);
    });
    drop_single(canvas, &left);
    if apart {
        refit(canvas, ids);
    }
    Some(new)
}

/// Ends those of these groups that have only one member left.
fn drop_single(canvas: &mut Canvas, groups: &HashSet<Id>) {
    let mut members: HashMap<&Id, Vec<&Id>> = HashMap::new();
    for element in canvas.elements() {
        for group in element.groups.iter().filter(|id| groups.contains(*id)) {
            members.entry(group).or_default().push(&element.id);
        }
    }
    let single = members.values().filter(|ids| ids.len() == 1);
    let single: Vec<Id> = single.flatten().map(|id| (*id).clone()).collect();
    let over: HashSet<Id> = members
        .into_iter()
        .filter(|(_, ids)| ids.len() == 1)
        .map(|(group, _)| group.clone())
        .collect();
    canvas.change(&single, |element| {
        element.groups.retain(|group| !over.contains(group));
    });
}

/// Takes the groups apart that are chosen as a whole: the outermost one of each element. Groups within
/// them stay.
pub fn ungroup(canvas: &mut Canvas, ids: &[Id]) {
    let chosen: HashSet<&Id> = ids.iter().collect();
    let wholes = whole_groups(canvas, &chosen);
    canvas.change(ids, |element| {
        if let Some(at) = element.groups.iter().rposition(|id| wholes.contains(id)) {
            element.groups.remove(at);
        }
    });
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::model::canvas::Form;

    fn ids(names: &str) -> Vec<Id> {
        names.chars().map(|c| Id::new(c.to_string())).collect()
    }

    fn board() -> Canvas {
        let mut canvas = Canvas::new();
        for id in ids("abcde") {
            let element = Element::new(id, Form::Ellipse, [0.0, 0.0, 9.0, 9.0]);
            canvas.add(element).unwrap();
        }
        canvas
    }

    fn groups(canvas: &Canvas, name: &str) -> Vec<Id> {
        canvas.get(&Id::new(name)).unwrap().groups.clone()
    }

    #[test]
    fn cnv165_groups_stand_in_groups_and_come_apart_from_outside() {
        let mut canvas = board();
        let inner = group(&mut canvas, &ids("ab")).unwrap();
        let outer = group(&mut canvas, &ids("abc")).unwrap();
        assert_eq!(groups(&canvas, "a"), [inner.clone(), outer.clone()]);
        assert_eq!(groups(&canvas, "c"), std::slice::from_ref(&outer));
        assert_eq!(whole(&canvas, &Id::new("a"), None), ids("abc"));
        assert_eq!(whole(&canvas, &Id::new("a"), Some(&outer)), ids("ab"));
        assert_eq!(whole(&canvas, &Id::new("a"), Some(&inner)), ids("a"));
        assert_eq!(whole(&canvas, &Id::new("z"), None), []);
        ungroup(&mut canvas, &ids("abc"));
        assert_eq!(groups(&canvas, "a"), std::slice::from_ref(&inner));
        assert_eq!(groups(&canvas, "c"), []);
    }

    #[test]
    fn cnv165_the_same_group_is_not_made_twice() {
        let mut canvas = board();
        let one = group(&mut canvas, &ids("ab"));
        let before = canvas.clone();
        assert_eq!(group(&mut canvas, &ids("ab")), one);
        assert_eq!(group(&mut canvas, &ids("c")), None);
        assert_eq!(canvas, before);
    }

    #[test]
    fn cnv166_a_part_of_a_group_becomes_a_group_within_it() {
        let mut canvas = board();
        let outer = group(&mut canvas, &ids("abc")).unwrap();
        let inner = group(&mut canvas, &ids("ab")).unwrap();
        assert_eq!(groups(&canvas, "a"), [inner.clone(), outer.clone()]);
        assert_eq!(groups(&canvas, "c"), std::slice::from_ref(&outer));
        // Only the inner one is chosen as a whole.
        ungroup(&mut canvas, &ids("ab"));
        assert_eq!(groups(&canvas, "a"), [outer]);
    }

    #[test]
    fn cnv166_an_element_leaves_its_group_for_another_one() {
        let mut canvas = board();
        group(&mut canvas, &ids("ab")).unwrap();
        let new = group(&mut canvas, &ids("bc")).unwrap();
        assert_eq!(groups(&canvas, "a"), [], "nothing is left to be a group");
        assert_eq!(groups(&canvas, "b"), std::slice::from_ref(&new));
        ungroup(&mut canvas, &ids("b"));
        assert_eq!(groups(&canvas, "b"), [new], "not chosen as a whole");
    }
}
